#!/usr/bin/env node
/**
 * FrankenAggregates GATE-SURF-02 JavaScript MCP codec consumer fixture
 * (BD-024.01, plan §12.4, §12.6, ADR-SURF-04; reused by BD-043.01, BD-045, BD-046).
 *
 * Zero external dependencies: uses only Node built-in `node:crypto` and `node:fs`.
 * - Strict JSON parser rejecting duplicate keys (including \uXXXX escaped duplicates),
 *   unpaired UTF-16 surrogates, numeric -0, unsafe JSON numbers (> 2^53 - 1), and trailing bytes.
 * - Exact RFC 8785 JCS UTF-8 canonicalizer (UTF-16 code-unit key sort, verbatim Unicode scalars).
 * - Exact BigInt decoder for i128, u128, PosixNanos, and reduced ExactRatio strings.
 * - Protocol-domain-tagged signing preimage (`be_u64(tag.len()) || tag || jcs_bytes`)
 *   and Ed25519 signature verification via `node:crypto`.
 */

import crypto from 'node:crypto';
import fs from 'node:fs';

const MAX_SAFE = 9007199254740991n;
const MIN_SAFE = -9007199254740991n;
const I128_MIN = -(1n << 127n);
const I128_MAX = (1n << 127n) - 1n;
const U128_MAX = (1n << 128n) - 1n;
const CANONICAL_INT_RE = /^(0|-?[1-9][0-9]*)$/;
const CANONICAL_UINT_RE = /^(0|[1-9][0-9]*)$/;
const HEX64_RE = /^[0-9a-f]{64}$/;
const HEX128_RE = /^[0-9a-f]{128}$/;
const MAX_INPUT_BYTES = 512 * 1024;
const MAX_JSON_NODES = 8192;
const ED25519_SPKI_PREFIX = Buffer.from('302a300506032b6570032100', 'hex');

class StrictJsonError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

/**
 * Strict JSON parser enforcing §12.4 / FQUARRY-REF-491 rules before object construction.
 */
export function parseStrictJson(text) {
  if (typeof text !== 'string') {
    throw new StrictJsonError('FQUARRY-REF-491', 'JSON input must be a UTF-8 string');
  }
  if (Buffer.byteLength(text, 'utf8') > MAX_INPUT_BYTES) {
    throw new StrictJsonError('FQUARRY-REF-491', 'JSON input exceeds 512 KiB budget');
  }
  let pos = 0;
  let nodes = 0;
  const len = text.length;

  function skipWs() {
    while (pos < len) {
      const ch = text.charCodeAt(pos);
      if (ch === 0x20 || ch === 0x09 || ch === 0x0a || ch === 0x0d) {
        pos += 1;
      } else {
        break;
      }
    }
  }

  function readHex4() {
    if (pos + 4 > len) {
      throw new StrictJsonError('FQUARRY-REF-491', 'truncated \\uXXXX escape');
    }
    const slice = text.slice(pos, pos + 4);
    if (!/^[0-9a-fA-F]{4}$/.test(slice)) {
      throw new StrictJsonError('FQUARRY-REF-491', `invalid \\uXXXX escape: ${slice}`);
    }
    pos += 4;
    return parseInt(slice, 16);
  }

  function parseString() {
    if (text.charCodeAt(pos) !== 0x22) {
      throw new StrictJsonError('FQUARRY-REF-491', 'expected string opening quote');
    }
    pos += 1;
    let out = '';
    while (pos < len) {
      const cu = text.charCodeAt(pos);
      if (cu === 0x22) {
        pos += 1;
        return out;
      }
      if (cu < 0x20) {
        throw new StrictJsonError('FQUARRY-REF-491', 'unescaped control character in string');
      }
      if (cu === 0x5c) {
        pos += 1;
        if (pos >= len) {
          throw new StrictJsonError('FQUARRY-REF-491', 'truncated escape sequence');
        }
        const esc = text[pos];
        pos += 1;
        switch (esc) {
          case '"': out += '"'; break;
          case '\\': out += '\\'; break;
          case '/': out += '/'; break;
          case 'b': out += '\b'; break;
          case 'f': out += '\f'; break;
          case 'n': out += '\n'; break;
          case 'r': out += '\r'; break;
          case 't': out += '\t'; break;
          case 'u': {
            const hi = readHex4();
            if (hi >= 0xd800 && hi <= 0xdbff) {
              if (text.slice(pos, pos + 2) !== '\\u') {
                throw new StrictJsonError('FQUARRY-REF-491', 'unpaired high UTF-16 surrogate');
              }
              pos += 2;
              const lo = readHex4();
              if (lo < 0xdc00 || lo > 0xdfff) {
                throw new StrictJsonError('FQUARRY-REF-491', 'invalid low UTF-16 surrogate');
              }
              out += String.fromCharCode(hi, lo);
            } else if (hi >= 0xdc00 && hi <= 0xdfff) {
              throw new StrictJsonError('FQUARRY-REF-491', 'unpaired low UTF-16 surrogate');
            } else {
              out += String.fromCharCode(hi);
            }
            break;
          }
          default:
            throw new StrictJsonError('FQUARRY-REF-491', `invalid escape \\${esc}`);
        }
      } else if (cu >= 0xd800 && cu <= 0xdbff) {
        const next = text.charCodeAt(pos + 1);
        if (!(next >= 0xdc00 && next <= 0xdfff)) {
          throw new StrictJsonError('FQUARRY-REF-491', 'unpaired raw high surrogate');
        }
        out += text.slice(pos, pos + 2);
        pos += 2;
      } else if (cu >= 0xdc00 && cu <= 0xdfff) {
        throw new StrictJsonError('FQUARRY-REF-491', 'unpaired raw low surrogate');
      } else {
        out += text[pos];
        pos += 1;
      }
    }
    throw new StrictJsonError('FQUARRY-REF-491', 'unterminated JSON string');
  }

  function parseNumber() {
    const start = pos;
    let neg = false;
    if (text[pos] === '-') {
      neg = true;
      pos += 1;
    }
    if (pos >= len) {
      throw new StrictJsonError('FQUARRY-REF-491', 'invalid number');
    }
    if (text[pos] === '0') {
      pos += 1;
      if (pos < len && text[pos] >= '0' && text[pos] <= '9') {
        throw new StrictJsonError('FQUARRY-REF-491', 'leading zero in JSON number');
      }
    } else if (text[pos] >= '1' && text[pos] <= '9') {
      while (pos < len && text[pos] >= '0' && text[pos] <= '9') {
        pos += 1;
      }
    } else {
      throw new StrictJsonError('FQUARRY-REF-491', 'invalid number start');
    }
    if (pos < len && (text[pos] === '.' || text[pos] === 'e' || text[pos] === 'E')) {
      throw new StrictJsonError(
        'FQUARRY-REF-491',
        'fractional or exponential JSON numbers are forbidden on the wire',
      );
    }
    const raw = text.slice(start, pos);
    if (neg && raw === '-0') {
      throw new StrictJsonError('FQUARRY-REF-491', 'numeric negative zero is forbidden');
    }
    const bi = BigInt(raw);
    if (bi < MIN_SAFE || bi > MAX_SAFE) {
      throw new StrictJsonError(
        'FQUARRY-REF-491',
        `JSON number outside safe integer range ±(2^53 - 1): ${raw}`,
      );
    }
    return Number(bi);
  }

  function parseValue(depth) {
    nodes += 1;
    if (nodes > MAX_JSON_NODES) {
      throw new StrictJsonError('FQUARRY-REF-491', 'JSON node count exceeds budget');
    }
    if (depth > 48) {
      throw new StrictJsonError('FQUARRY-REF-491', 'JSON nesting depth exceeds budget');
    }
    skipWs();
    if (pos >= len) {
      throw new StrictJsonError('FQUARRY-REF-491', 'unexpected end of JSON');
    }
    const ch = text[pos];
    if (ch === '{') {
      pos += 1;
      skipWs();
      const obj = Object.create(null);
      const seen = new Set();
      if (text[pos] === '}') {
        pos += 1;
        return obj;
      }
      while (true) {
        skipWs();
        const key = parseString();
        if (seen.has(key)) {
          throw new StrictJsonError('FQUARRY-REF-491', `duplicate JSON object key: ${key}`);
        }
        seen.add(key);
        skipWs();
        if (text[pos] !== ':') {
          throw new StrictJsonError('FQUARRY-REF-491', 'expected : after object key');
        }
        pos += 1;
        obj[key] = parseValue(depth + 1);
        skipWs();
        if (text[pos] === ',') {
          pos += 1;
          continue;
        }
        if (text[pos] === '}') {
          pos += 1;
          return obj;
        }
        throw new StrictJsonError('FQUARRY-REF-491', 'expected , or } in object');
      }
    }
    if (ch === '[') {
      pos += 1;
      skipWs();
      const arr = [];
      if (text[pos] === ']') {
        pos += 1;
        return arr;
      }
      while (true) {
        arr.push(parseValue(depth + 1));
        skipWs();
        if (text[pos] === ',') {
          pos += 1;
          continue;
        }
        if (text[pos] === ']') {
          pos += 1;
          return arr;
        }
        throw new StrictJsonError('FQUARRY-REF-491', 'expected , or ] in array');
      }
    }
    if (ch === '"') return parseString();
    if (ch === 't' && text.startsWith('true', pos)) { pos += 4; return true; }
    if (ch === 'f' && text.startsWith('false', pos)) { pos += 5; return false; }
    if (ch === 'n' && text.startsWith('null', pos)) { pos += 4; return null; }
    if (ch === '-' || (ch >= '0' && ch <= '9')) return parseNumber();
    throw new StrictJsonError('FQUARRY-REF-491', `unexpected JSON token at offset ${pos}`);
  }

  const value = parseValue(0);
  skipWs();
  if (pos !== len) {
    throw new StrictJsonError('FQUARRY-REF-491', 'trailing bytes after JSON value');
  }
  return value;
}

function escapeJcsString(s) {
  let out = '"';
  for (let i = 0; i < s.length; i += 1) {
    const cu = s.charCodeAt(i);
    if (cu >= 0xd800 && cu <= 0xdbff) {
      const next = s.charCodeAt(i + 1);
      if (!(next >= 0xdc00 && next <= 0xdfff)) {
        throw new StrictJsonError('FQUARRY-REF-491', 'unpaired high surrogate in JCS string');
      }
      out += s.slice(i, i + 2);
      i += 1;
      continue;
    }
    if (cu >= 0xdc00 && cu <= 0xdfff) {
      throw new StrictJsonError('FQUARRY-REF-491', 'unpaired low surrogate in JCS string');
    }
    if (cu === 0x22) out += '\\"';
    else if (cu === 0x5c) out += '\\\\';
    else if (cu === 0x08) out += '\\b';
    else if (cu === 0x0c) out += '\\f';
    else if (cu === 0x0a) out += '\\n';
    else if (cu === 0x0d) out += '\\r';
    else if (cu === 0x09) out += '\\t';
    else if (cu < 0x20) out += `\\u00${cu.toString(16).padStart(2, '0')}`;
    else out += s[i];
  }
  out += '"';
  return out;
}

/**
 * Emit compact RFC 8785 JCS UTF-8 Buffer matching `fquarry_wire::canonical::to_jcs_bytes`.
 */
export function toJcsBytes(value) {
  function serialize(v) {
    if (v === null) return 'null';
    if (typeof v === 'boolean') return v ? 'true' : 'false';
    if (typeof v === 'number') {
      if (!Number.isSafeInteger(v) || Object.is(v, -0)) {
        throw new StrictJsonError('FQUARRY-REF-491', `non-canonical number: ${v}`);
      }
      return String(v);
    }
    if (typeof v === 'string') return escapeJcsString(v);
    if (Array.isArray(v)) return `[${v.map(serialize).join(',')}]`;
    if (typeof v === 'object') {
      // RFC 8785 §3.2.3: UTF-16 code-unit ordering matches JS `<` / `>` on strings.
      const keys = Object.keys(v).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
      return `{${keys.map((k) => `${escapeJcsString(k)}:${serialize(v[k])}`).join(',')}}`;
    }
    throw new StrictJsonError('FQUARRY-REF-491', `unsupported JS type: ${typeof v}`);
  }
  return Buffer.from(serialize(value), 'utf8');
}

export function buildSigningPreimage(domainTag, jcsBytes) {
  const tagBytes = Buffer.from(domainTag, 'utf8');
  const lenBuf = Buffer.alloc(8);
  lenBuf.writeBigUInt64BE(BigInt(tagBytes.length), 0);
  return Buffer.concat([lenBuf, tagBytes, jcsBytes]);
}

function gcdBigInt(a, b) {
  let x = a < 0n ? -a : a;
  let y = b < 0n ? -b : b;
  while (y !== 0n) {
    const t = x % y;
    x = y;
    y = t;
  }
  return x;
}

export function parseExactI128(v) {
  if (typeof v !== 'string' || !CANONICAL_INT_RE.test(v)) {
    throw new StrictJsonError('FQUARRY-REF-491', `invalid ExactI128 string: ${JSON.stringify(v)}`);
  }
  const n = BigInt(v);
  if (n < I128_MIN || n > I128_MAX) {
    throw new StrictJsonError('FQUARRY-REF-491', `ExactI128 overflow: ${v}`);
  }
  return n;
}

export function parseExactU128(v) {
  if (typeof v !== 'string' || !CANONICAL_UINT_RE.test(v)) {
    throw new StrictJsonError('FQUARRY-REF-491', `invalid ExactU128 string: ${JSON.stringify(v)}`);
  }
  const n = BigInt(v);
  if (n < 0n || n > U128_MAX) {
    throw new StrictJsonError('FQUARRY-REF-491', `ExactU128 overflow: ${v}`);
  }
  return n;
}

export function parseExactRatio(obj) {
  if (obj === null || typeof obj !== 'object' || Array.isArray(obj)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'ExactRatio must be an object');
  }
  const keys = Object.keys(obj);
  if (keys.length !== 2 || !('num' in obj) || !('den' in obj)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'ExactRatio must contain only num and den');
  }
  const num = parseExactI128(obj.num);
  const den = parseExactU128(obj.den);
  if (den === 0n) {
    throw new StrictJsonError('FQUARRY-REF-491', 'ExactRatio denominator cannot be zero');
  }
  if (num === 0n && den !== 1n) {
    throw new StrictJsonError('FQUARRY-REF-491', 'non-canonical zero ExactRatio');
  }
  if (gcdBigInt(num, den) !== 1n) {
    throw new StrictJsonError('FQUARRY-REF-491', 'unreduced ExactRatio');
  }
  return { num, den };
}

function verifyEd25519(preimage, pubHex, sigHex) {
  if (typeof pubHex !== 'string' || !HEX64_RE.test(pubHex)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'invalid canonical lowercase 64-hex Ed25519 public key');
  }
  if (typeof sigHex !== 'string' || !HEX128_RE.test(sigHex)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'invalid canonical lowercase 128-hex Ed25519 signature');
  }
  const pubRaw = Buffer.from(pubHex, 'hex');
  const sigRaw = Buffer.from(sigHex, 'hex');
  const spki = Buffer.concat([ED25519_SPKI_PREFIX, pubRaw]);
  const keyObj = crypto.createPublicKey({ key: spki, format: 'der', type: 'spki' });
  return crypto.verify(null, preimage, keyObj, sigRaw);
}

function requireStringField(obj, name) {
  if (typeof obj[name] !== 'string') {
    throw new StrictJsonError('FQUARRY-REF-491', `missing or non-string field: ${name}`);
  }
  return obj[name];
}

function runParityCheck(fixturePath, plantFloatDecode) {
  const raw = fs.readFileSync(fixturePath, 'utf8');
  const envelope = parseStrictJson(raw);
  if (envelope === null || typeof envelope !== 'object' || Array.isArray(envelope)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'parity fixture root must be an object');
  }
  const transportJson = requireStringField(envelope, 'transport_json');
  const domainTag = requireStringField(envelope, 'domain_tag');
  const expectedJcsHex = requireStringField(envelope, 'expected_jcs_hex');
  const expectedPreimageHex = requireStringField(envelope, 'expected_preimage_hex');
  const publicKeyHex = requireStringField(envelope, 'public_key_hex');
  const signatureHex = requireStringField(envelope, 'signature_hex');

  const payload = parseStrictJson(transportJson);
  if (payload === null || typeof payload !== 'object' || Array.isArray(payload)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'transport_json must decode to an object');
  }
  if (payload.codec !== 'rfc8785-jcs-v1') {
    throw new StrictJsonError('FQUARRY-REF-491', `unexpected codec: ${payload.codec}`);
  }
  if (payload.schema !== 'fquarry.surf02.parity-body.v1') {
    throw new StrictJsonError('FQUARRY-REF-491', `unexpected schema: ${payload.schema}`);
  }
  if (payload.purpose !== 'gate-surf-02-signed-byte-parity') {
    throw new StrictJsonError('FQUARRY-REF-491', `unexpected purpose: ${payload.purpose}`);
  }

  const body = payload.body;
  if (body === null || typeof body !== 'object' || Array.isArray(body)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'payload.body must be an object');
  }
  const maxSafe = parseExactU128(body.max_safe_int);
  let unsafeJsInt;
  if (plantFloatDecode) {
    // Negative control (BD-024.01): decode 2^53+1 through IEEE-754 float Number,
    // which rounds 9007199254740993 down to 9007199254740992 and MUST fail parity!
    const floatLossy = Number(body.unsafe_js_int);
    unsafeJsInt = BigInt(Math.trunc(floatLossy));
    body.unsafe_js_int = unsafeJsInt.toString();
  } else {
    unsafeJsInt = parseExactU128(body.unsafe_js_int);
  }
  const i128Min = parseExactI128(body.i128_min);
  const i128Max = parseExactI128(body.i128_max);
  const u128Max = parseExactU128(body.u128_max);
  const tsNs = parseExactI128(body.synthetic_timestamp_ns);
  const ratio = parseExactRatio(body.unit_ratio_u128_max);

  if (typeof body.unicode_nfc !== 'string' || typeof body.unicode_nfd !== 'string') {
    throw new StrictJsonError('FQUARRY-REF-491', 'unicode fields must be strings');
  }
  if (body.unicode_nfc === body.unicode_nfd) {
    throw new StrictJsonError('FQUARRY-REF-491', 'distinct Unicode scalar sequences collapsed');
  }

  const jcsBytes = toJcsBytes(payload);
  const preimage = buildSigningPreimage(domainTag, jcsBytes);
  const jcsSha256 = crypto.createHash('sha256').update(jcsBytes).digest('hex');
  const preimageSha256 = crypto.createHash('sha256').update(preimage).digest('hex');
  const sigValid = verifyEd25519(preimage, publicKeyHex, signatureHex);

  const expectedJcsMatch = jcsBytes.toString('hex') === expectedJcsHex;
  const expectedPreimageMatch = preimage.toString('hex') === expectedPreimageHex;
  const exactValuesMatch =
    maxSafe === 9007199254740991n &&
    unsafeJsInt === 9007199254740993n &&
    i128Min === I128_MIN &&
    i128Max === I128_MAX &&
    u128Max === U128_MAX &&
    tsNs === 9007199254740993n &&
    ratio.num === 1n &&
    ratio.den === U128_MAX;

  const passed = sigValid && expectedJcsMatch && expectedPreimageMatch && exactValuesMatch;
  const result = {
    node_version: process.version,
    passed,
    plant_float_decode: plantFloatDecode,
    sig_valid: sigValid,
    jcs_bytes_match: expectedJcsMatch,
    preimage_bytes_match: expectedPreimageMatch,
    exact_values_match: exactValuesMatch,
    jcs_sha256: jcsSha256,
    preimage_sha256: preimageSha256,
    decoded_values: {
      max_safe_int: maxSafe.toString(),
      unsafe_js_int: unsafeJsInt.toString(),
      i128_min: i128Min.toString(),
      i128_max: i128Max.toString(),
      u128_max: u128Max.toString(),
      synthetic_timestamp_ns: tsNs.toString(),
      unit_ratio_u128_max: { num: ratio.num.toString(), den: ratio.den.toString() },
    },
    unicode_distinct: body.unicode_nfc !== body.unicode_nfd,
  };
  process.stdout.write(`${JSON.stringify(result)}\n`);
  process.exit(passed ? 0 : 8);
}

function runBigIntBatch(batchPath) {
  const raw = fs.readFileSync(batchPath, 'utf8');
  const items = parseStrictJson(raw);
  if (!Array.isArray(items)) {
    throw new StrictJsonError('FQUARRY-REF-491', 'bigint batch root must be an array');
  }
  const out = items.map((item) => {
    if (item.kind === 'i128') {
      return parseExactI128(item.value).toString();
    }
    if (item.kind === 'u128') {
      return parseExactU128(item.value).toString();
    }
    throw new StrictJsonError('FQUARRY-REF-491', `unknown batch kind: ${item.kind}`);
  });
  process.stdout.write(`${JSON.stringify({ node_version: process.version, decoded: out })}\n`);
}

function runStrictRejectCheck(jsonPath) {
  const raw = fs.readFileSync(jsonPath, 'utf8');
  try {
    parseStrictJson(raw);
    process.stdout.write(`${JSON.stringify({ accepted: true, node_version: process.version })}\n`);
    process.exit(0);
  } catch (err) {
    process.stdout.write(
      `${JSON.stringify({
        accepted: false,
        code: err.code ?? 'FQUARRY-REF-491',
        error: err.message,
        node_version: process.version,
      })}\n`,
    );
    process.exit(8);
  }
}

const args = process.argv.slice(2);
try {
  if (args[0] === '--verify-parity' && args[1]) {
    runParityCheck(args[1], args.includes('--plant-float-decode'));
  } else if (args[0] === '--bigint-batch' && args[1]) {
    runBigIntBatch(args[1]);
  } else if (args[0] === '--strict-parse' && args[1]) {
    runStrictRejectCheck(args[1]);
  } else if (args[0] === '--version') {
    process.stdout.write(`${JSON.stringify({ node_version: process.version })}\n`);
  } else {
    process.stderr.write(
      'usage: verify_parity.mjs (--verify-parity FILE [--plant-float-decode] | --bigint-batch FILE | --strict-parse FILE | --version)\n',
    );
    process.exit(2);
  }
} catch (err) {
  process.stdout.write(
    `${JSON.stringify({
      passed: false,
      code: err.code ?? 'FQUARRY-REF-491',
      error: err.message,
      node_version: process.version,
    })}\n`,
  );
  process.exit(8);
}
