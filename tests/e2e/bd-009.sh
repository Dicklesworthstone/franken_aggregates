#!/usr/bin/env bash
# BD-009 (fq-or1) — Witness and replay E2E over actual `fquarry` ledger exports
# verified offline through `fquarry-verify journal`, logged with BD-017 `xtask e2e-log`.
#
# Producer self-check only (PassSelfVerified). Never mints GateVerdict::Pass.
# Drives prebuilt binaries ONLY (`xtask`, `fquarry`, `fquarry-verify`) via
# CARGO_TARGET_DIR or BD009_*_BIN overrides (zero `cargo` calls inside E2E).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

TARGET_DIR="${CARGO_TARGET_DIR:-$REPO_ROOT/target}"
XTASK_BIN="${BD009_XTASK_BIN:-$TARGET_DIR/debug/xtask}"
FQUARRY_BIN="${BD009_FQUARRY_BIN:-$TARGET_DIR/debug/fquarry}"
VERIFY_BIN="${BD009_VERIFY_BIN:-$TARGET_DIR/debug/fquarry-verify}"

for pair in \
  "xtask:$XTASK_BIN:xtask" \
  "fquarry-cli:$FQUARRY_BIN:fquarry" \
  "fquarry-verify:$VERIFY_BIN:fquarry-verify"; do
  IFS=':' read -r pkg bin bin_name <<< "$pair"
  if [[ ! -x "$bin" ]]; then
    echo "missing executable $bin (build $pkg --bin $bin_name first)" >&2
    exit 5
  fi
done

OUT_DIR="${BD009_OUT_DIR:-$(mktemp -d "${TMPDIR:-/tmp}/fquarry-bd009-e2e.XXXXXX")}"
CLEANUP_OUT="${BD009_KEEP_OUT:-0}"
mkdir -p "$OUT_DIR/trust_dir" "$OUT_DIR/work"
chmod 700 "$OUT_DIR/trust_dir"
if [[ "$CLEANUP_OUT" == "0" && -z "${BD009_OUT_DIR:-}" ]]; then
  trap 'rm -rf "$OUT_DIR"' EXIT
fi

RUN_ID="${BD009_RUN_ID:-bd009-$(date -u +%Y%m%dT%H%M%SZ)-$$}"
LOG_PATH="$OUT_DIR/steps.jsonl"
ROSTER_PATH="$OUT_DIR/roster.json"
HELPER="$OUT_DIR/bd009_helper.py"

cat > "$HELPER" <<'PY'
import hashlib, json, os, struct, subprocess, sys, time

def blake3_hex(data: bytes) -> str:
    try:
        return subprocess.run(
            ["b3sum", "--no-names"], input=data, capture_output=True, check=True
        ).stdout.decode().strip()
    except FileNotFoundError:
        pass
    IV = [
        0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
        0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
    ]
    MP = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]
    def rotr(x, n):
        return ((x >> n) | ((x << (32 - n)) & 0xFFFFFFFF)) & 0xFFFFFFFF
    def g(s, a, b, c, d, mx, my):
        s[a] = (s[a] + s[b] + mx) & 0xFFFFFFFF; s[d] = rotr(s[d] ^ s[a], 16)
        s[c] = (s[c] + s[d]) & 0xFFFFFFFF; s[b] = rotr(s[b] ^ s[c], 12)
        s[a] = (s[a] + s[b] + my) & 0xFFFFFFFF; s[d] = rotr(s[d] ^ s[a], 8)
        s[c] = (s[c] + s[d]) & 0xFFFFFFFF; s[b] = rotr(s[b] ^ s[c], 7)
    def comp(cv, bw, ctr, bl, fl):
        s = list(cv) + IV[:4] + [ctr & 0xFFFFFFFF, (ctr >> 32) & 0xFFFFFFFF, bl, fl]
        m = list(bw)
        for r in range(7):
            g(s, 0, 4, 8, 12, m[0], m[1]); g(s, 1, 5, 9, 13, m[2], m[3])
            g(s, 2, 6, 10, 14, m[4], m[5]); g(s, 3, 7, 11, 15, m[6], m[7])
            g(s, 0, 5, 10, 15, m[8], m[9]); g(s, 1, 6, 11, 12, m[10], m[11])
            g(s, 2, 7, 8, 13, m[12], m[13]); g(s, 3, 4, 9, 14, m[14], m[15])
            if r < 6:
                m = [m[i] for i in MP]
        for i in range(8):
            s[i] ^= s[i + 8]; s[i + 8] ^= cv[i]
        return s
    def words(b):
        return list(struct.unpack("<16I", b + b"\x00" * (64 - len(b))))
    def ch_out(ch, ctr):
        cv = list(IV)
        if not ch:
            return (cv, [0] * 16, ctr, 0, 3)
        off = 0
        while off < len(ch):
            blk = ch[off:off + 64]
            fl = (1 if off == 0 else 0) | (2 if off + 64 >= len(ch) else 0)
            bw = words(blk)
            if off + 64 >= len(ch):
                return (cv, bw, ctr, len(blk), fl)
            cv = comp(cv, bw, ctr, len(blk), fl)[:8]
            off += 64
    def par(l, r):
        return (list(IV), list(l) + list(r), 0, 64, 4)
    def ocv(o):
        return comp(*o)[:8]
    if len(data) <= 1024:
        o = ch_out(data, 0)
        rw = comp(o[0], o[1], o[2], o[3], o[4] | 8)[:8]
        return b"".join(struct.pack("<I", w) for w in rw).hex()
    st = []
    n = (len(data) + 1023) // 1024
    for idx in range(n):
        ch = data[idx * 1024:(idx + 1) * 1024]
        if idx == n - 1:
            o = ch_out(ch, idx)
            while st:
                o = par(st.pop(), ocv(o))
            rw = comp(o[0], o[1], o[2], o[3], o[4] | 8)[:8]
            return b"".join(struct.pack("<I", w) for w in rw).hex()
        cv = ocv(ch_out(ch, idx))
        c = idx + 1
        while (c & 1) == 0:
            cv = ocv(par(st.pop(), cv))
            c >>= 1
        st.append(cv)

Q = 2**255 - 19
L = 2**252 + 27742317777372353535851937790883648493
D = (-121665 * pow(121666, Q - 2, Q)) % Q
I = pow(2, (Q - 1) // 4, Q)
def inv(x): return pow(x, Q - 2, Q)
def xrec(y):
    xx = (y * y - 1) * inv(D * y * y + 1)
    x = pow(xx, (Q + 3) // 8, Q)
    if (x * x - xx) % Q != 0:
        x = (x * I) % Q
    if x % 2 != 0:
        x = Q - x
    return x
BY = 4 * inv(5) % Q
BX = xrec(BY)
BP = (BX, BY, 1, (BX * BY) % Q)
def eadd(P, R):
    X1, Y1, Z1, T1 = P; X2, Y2, Z2, T2 = R
    A = ((Y1 - X1) * (Y2 - X2)) % Q; B = ((Y1 + X1) * (Y2 + X2)) % Q
    C = (2 * T1 * T2 * D) % Q; D_ = (2 * Z1 * Z2) % Q
    E = (B - A) % Q; F = (D_ - C) % Q; G = (D_ + C) % Q; H_ = (B + A) % Q
    return ((E * F) % Q, (G * H_) % Q, (F * G) % Q, (E * H_) % Q)
def smul(P, e):
    R = (0, 1, 1, 0)
    while e:
        if e & 1:
            R = eadd(R, P)
        P = eadd(P, P)
        e >>= 1
    return R
def encpt(P):
    zi = inv(P[2]); x = (P[0] * zi) % Q; y = (P[1] * zi) % Q
    return (y | ((x & 1) << 255)).to_bytes(32, "little")
def ed25519_sign(seed32: bytes, msg: bytes):
    h = hashlib.sha512(seed32).digest()
    a = (int.from_bytes(h[:32], "little") & ((1 << 254) - 8)) | (1 << 254)
    pk = encpt(smul(BP, a))
    r = int.from_bytes(hashlib.sha512(h[32:] + msg).digest(), "little") % L
    R = encpt(smul(BP, r))
    k = int.from_bytes(hashlib.sha512(R + pk + msg).digest(), "little") % L
    S = (r + k * a) % L
    return pk.hex(), (R + S.to_bytes(32, "little")).hex()

def jcs(obj) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")

def write_jcs(path: str, obj) -> bytes:
    raw = jcs(obj)
    with open(path, "wb") as f:
        f.write(raw)
    return raw

def sign_checkpoint(cp: dict, seed32: bytes) -> dict:
    body = {
        "producer": cp["producer"],
        "witness": cp["witness"],
        "key_id": cp["signature"]["key_id"],
        "journal_digest": cp["journal_digest"],
        "roster_digest": cp["roster_digest"],
        "terminal": cp["terminal"],
        "intake_upper": cp["intake_upper"],
    }
    signed = jcs({
        "schema": cp["schema"],
        "purpose": "journal_terminal_witness",
        "codec": "rfc8785-jcs-v1",
        "body": body,
    })
    domain = b"fquarry.ledger.witness-checkpoint.sig.v1"
    preimage = struct.pack(">Q", len(domain)) + domain + signed
    _, sig_hex = ed25519_sign(seed32, preimage)
    out = json.loads(json.dumps(cp))
    out["signature"]["signature_hex"] = sig_hex
    return out

def compute_fingerprint(identity: dict, semantics_str: str) -> str:
    binding = jcs({
        "effect": identity["effect"],
        "transition": identity["transition"],
        "phase": identity["phase"],
        "predecessor": identity["predecessor"],
    })
    data = b"fquarry.effect-fingerprint.v1\x00" + struct.pack(">Q", len(binding)) + binding + semantics_str.encode("utf-8")
    return blake3_hex(data)

def decode_bundle_occurrences(bundle: dict) -> list:
    out = []
    for rec in bundle["records"]:
        raw_frame = bytes.fromhex(rec["frame_hex"])
        assert raw_frame[:4] == b"FQRY" and raw_frame[4:6] == b"\x00\x01"
        frame_len = struct.unpack(">Q", raw_frame[6:14])[0]
        frame = json.loads(raw_frame[14:14 + frame_len].decode("utf-8"))
        payload = json.loads(bytes.fromhex(rec["payload_hex"]).decode("utf-8"))
        ident = frame["identity"]
        fp = compute_fingerprint(ident, payload["semantics"])
        out.append({"occurrence": ident["occurrence"], "fingerprint": fp})
    return out

def check_envelope(env: dict, expected_exit: int, expect_unavailable_cut: bool = False):
    assert env["schema"] == "fquarry.envelope.v1", env
    assert env["exit"] == expected_exit, env
    assert env["synthetic"] is True, env
    flags = env["flags"]
    assert all(v is False for v in flags.values()) and len(flags) == 6, flags
    as_of = env["as_of"]
    if expect_unavailable_cut:
        assert as_of["completeness"] == "Unavailable", as_of
        for k in ("cut_id", "committed_head", "valid_at", "known_at", "freshness_lag_ms"):
            assert as_of[k] is None, as_of
    elif expected_exit == 0:
        assert as_of["completeness"] != "Unavailable", as_of
        assert as_of["cut_id"] is not None and as_of["committed_head"] is not None, as_of
    if expected_exit == 0:
        assert env["refusal"] is None, env
    else:
        assert env["refusal"] is not None, env

def dir_snapshot_hash(root: str) -> str:
    h = hashlib.sha256()
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames.sort()
        filenames.sort()
        rel_dir = os.path.relpath(dirpath, root)
        h.update(f"D:{rel_dir}\0".encode("utf-8"))
        for name in filenames:
            p = os.path.join(dirpath, name)
            rel = os.path.relpath(p, root)
            data = open(p, "rb").read()
            h.update(f"F:{rel}:{len(data)}\0".encode("utf-8"))
            h.update(data)
    return h.hexdigest()

cmd = sys.argv[1]
PROD_SEED = bytes([0x11] * 32)
WIT_SEED = bytes([0x22] * 32)
ATK_SEED = bytes([0x99] * 32)

if cmd == "now_ms":
    print(int(time.monotonic() * 1000))
elif cmd == "sha256":
    h = hashlib.sha256()
    for p in sys.argv[2:]:
        h.update(open(p, "rb").read())
    print(h.hexdigest())
elif cmd == "write_roster":
    out_path = sys.argv[2]
    steps = [{"step": s} for s in sys.argv[3:]]
    write_jcs(out_path, {
        "roster_id": "roster-bd-009-m0-v1",
        "schema": "fquarry.step_roster.v1",
        "steps": steps,
    })
elif cmd == "write_trust":
    trust_path = sys.argv[2]
    prod_pk, _ = ed25519_sign(PROD_SEED, b"")
    wit_pk, _ = ed25519_sign(WIT_SEED, b"")
    trust = {
        "schema": "fquarry.trust_root.v1",
        "trust_root_id": "bd009-e2e-trust-root",
        "verifier_principal": "bd009-e2e-verifier",
        "external_provenance": None,
        "trusted_principals": [{
            "principal": "bd009-e2e-producer",
            "key_id": "prod-k1",
            "algorithm": "ed25519",
            "public_key_hex": prod_pk,
        }],
        "trusted_witness_keys": [{
            "principal": "bd009-e2e-witness",
            "key_id": "wit-k1",
            "algorithm": "ed25519",
            "public_key_hex": wit_pk,
        }],
        "stages": [],
    }
    write_jcs(trust_path, trust)
    os.chmod(trust_path, 0o600)
elif cmd == "make_ledger_query":
    # args: scenario_json cell_store_dir tip_json_or_null cfg_digest out_query_path [class]
    scenario = json.load(open(sys.argv[2]))
    cell_store = sys.argv[3]
    tip = None if sys.argv[4] == "null" else json.loads(sys.argv[4])
    cfg_digest = sys.argv[5]
    out_path = sys.argv[6]
    det_class = sys.argv[7] if len(sys.argv) > 7 else "Exact"
    run_id, world_id = scenario["world"]["Sim"]
    resources = [
        {
            "id": r["id"],
            "unit": r["unit"],
            "quantum": r["quantum"],
            "opening": r["opening"],
        }
        for r in scenario["resources"]
    ]
    query = {
        "schema": "fquarry.ledger-query.v1",
        "synthetic": True,
        "store": cell_store,
        "cell": scenario["company"],
        "run": run_id,
        "world": world_id,
        "cut": scenario["evidence_cut"],
        "expected_tip": tip,
        "reservation": {
            "scope": scenario["scope"],
            "resources": resources,
            "expected_configuration": cfg_digest,
            "authorized": True,
        },
        "export": {
            "build": "a" * 64,
            "interpretation": "b" * 64,
            "class": det_class,
            "target": "x86_64-unknown-linux-gnu",
            "synthetic": True,
        },
    }
    write_jcs(out_path, query)
elif cmd == "compare_exports":
    local = json.load(open(sys.argv[2]))["data"]
    stored = json.load(open(sys.argv[3]))["data"]
    for key in ("replay_bundle", "replay_bundle_digest", "resource_configuration",
                "resource_configuration_digest", "reservation_projection"):
        assert local[key] == stored[key], f"stored export differs in {key}"
    assert stored["current_receipt_authority_checked"] is True, stored
    assert stored["input_resolution"] == "OwnerProvisionedSyntheticScenario", stored
    assert stored["appended_frames"] == "0", stored
elif cmd == "prepare_verify_inputs":
    # args: export_envelope_json out_dir expected_occurrences_csv original_cfg_digest [requested_class]
    env = json.load(open(sys.argv[2]))
    out_dir = sys.argv[3]
    expected_occs = [s for s in sys.argv[4].split(",") if s]
    original_cfg_pin = sys.argv[5]
    req_class = sys.argv[6] if len(sys.argv) > 6 else "Exact"
    data = env["data"]
    bundle = data["replay_bundle"]
    cfg = data["resource_configuration"]
    bundle_bytes = write_jcs(os.path.join(out_dir, "bundle.json"), bundle)
    assert blake3_hex(bundle_bytes) == data["replay_bundle_digest"], "bundle digest mismatch"
    cfg_bytes = write_jcs(os.path.join(out_dir, "resources.json"), cfg)
    cfg_pin = blake3_hex(b"fquarry.reservation-config.v1\x00" + cfg_bytes)
    assert cfg_pin == data["resource_configuration_digest"], "resource config digest mismatch"
    assert cfg_pin == original_cfg_pin, "export substituted the original opening configuration"
    occs = decode_bundle_occurrences(bundle)
    assert [o["occurrence"] for o in occs] == expected_occs, (
        f"occurrence mismatch: got {[o['occurrence'] for o in occs]}, expected {expected_occs}"
    )
    roster = {
        "schema": "fquarry.journal-roster.v1",
        "context": bundle["context"],
        "occurrences": occs,
    }
    expectation = {
        "schema": "fquarry.journal-replay-expectation.v1",
        "producer": "bd009-e2e-producer",
        "context": bundle["context"],
        "binding": bundle["binding"],
        "terminal": bundle["terminal"],
        "roster": roster,
        "requested_class": req_class,
        "replay_target": "x86_64-unknown-linux-gnu",
        "chronology": {
            "deadline": "1000",
            "first_disclosure_lower": "900",
            "publication_witness": "bd009-e2e-public-release:1",
        },
    }
    expect_bytes = write_jcs(os.path.join(out_dir, "expect.json"), expectation)
    expect_pin = blake3_hex(expect_bytes)
    cp = {
        "schema": "fquarry.witness-checkpoint.v1",
        "producer": "bd009-e2e-producer",
        "witness": "bd009-e2e-witness",
        "journal_digest": blake3_hex(bundle_bytes),
        "roster_digest": blake3_hex(jcs(roster)),
        "terminal": bundle["terminal"],
        "intake_upper": "800",
        "signature": {
            "algorithm": "ed25519",
            "key_id": "wit-k1",
            "signature_hex": "00" * 64,
        },
    }
    cp_signed = sign_checkpoint(cp, WIT_SEED)
    write_jcs(os.path.join(out_dir, "checkpoint.json"), cp_signed)
    print(f"{expect_pin}|{cfg_pin}|{blake3_hex(bundle_bytes)}|{blake3_hex(jcs(roster))}")
elif cmd == "make_negatives":
    # args: base_dir neg_dir
    base_dir, neg_dir = sys.argv[2], sys.argv[3]
    os.makedirs(neg_dir, exist_ok=True)
    expectation = json.load(open(os.path.join(base_dir, "expect.json")))
    cp = json.load(open(os.path.join(base_dir, "checkpoint.json")))
    bundle = json.load(open(os.path.join(base_dir, "bundle.json")))
    cfg = json.load(open(os.path.join(base_dir, "resources.json")))

    # 1. Defect 2: blank publication_witness on unwitnessed path
    bad_exp = json.loads(json.dumps(expectation))
    bad_exp["chronology"]["publication_witness"] = ""
    bad_exp_bytes = write_jcs(os.path.join(neg_dir, "expect_blank_pub.json"), bad_exp)
    bad_exp_pin = blake3_hex(bad_exp_bytes)

    # 2. Defect 4a: attacker-key signed checkpoint under trusted witness identity
    write_jcs(os.path.join(neg_dir, "cp_attacker.json"), sign_checkpoint(cp, ATK_SEED))

    # 3. Defect 4b: producer-key signed checkpoint under trusted witness identity
    write_jcs(os.path.join(neg_dir, "cp_producer.json"), sign_checkpoint(cp, PROD_SEED))

    # 4. Defect 4c: late intake_upper (equal to first_disclosure_lower) validly signed by witness
    cp_late = json.loads(json.dumps(cp))
    cp_late["intake_upper"] = "900"
    write_jcs(os.path.join(neg_dir, "cp_late.json"), sign_checkpoint(cp_late, WIT_SEED))

    # 5. Defect 4d: tampered journal_digest validly signed by witness
    cp_bad_j = json.loads(json.dumps(cp))
    cp_bad_j["journal_digest"] = blake3_hex(b"tampered-journal")
    write_jcs(os.path.join(neg_dir, "cp_bad_journal.json"), sign_checkpoint(cp_bad_j, WIT_SEED))

    # 6. Defect 4e: tampered roster_digest validly signed by witness
    cp_bad_r = json.loads(json.dumps(cp))
    cp_bad_r["roster_digest"] = blake3_hex(b"tampered-roster")
    write_jcs(os.path.join(neg_dir, "cp_bad_roster.json"), sign_checkpoint(cp_bad_r, WIT_SEED))

    # 7. Pre-capture omission / truncated 6-record bundle validly signed by witness
    trunc = json.loads(json.dumps(bundle))
    trunc["records"].pop()
    last_frame_bytes = bytes.fromhex(trunc["records"][-1]["frame_hex"])
    trunc["terminal"] = {
        "head": blake3_hex(last_frame_bytes),
        "sequence": str(len(trunc["records"]) - 1),
    }
    trunc_bytes = write_jcs(os.path.join(neg_dir, "bundle_truncated.json"), trunc)
    cp_trunc = json.loads(json.dumps(cp))
    cp_trunc["journal_digest"] = blake3_hex(trunc_bytes)
    cp_trunc["terminal"] = trunc["terminal"]
    write_jcs(os.path.join(neg_dir, "cp_truncated.json"), sign_checkpoint(cp_trunc, WIT_SEED))

    # 8. Bit-flipped frame_hex in exported bundle
    tampered_frame = json.loads(json.dumps(bundle))
    fh = list(tampered_frame["records"][0]["frame_hex"])
    mid = len(fh) // 2
    fh[mid] = "1" if fh[mid] == "0" else "0"
    tampered_frame["records"][0]["frame_hex"] = "".join(fh)
    write_jcs(os.path.join(neg_dir, "bundle_bad_frame.json"), tampered_frame)

    # 9. Altered resource opening (200 instead of 100)
    bad_cfg = json.loads(json.dumps(cfg))
    bad_cfg["resources"]["stock"]["opening"] = "200"
    write_jcs(os.path.join(neg_dir, "resources_altered.json"), bad_cfg)

    # 10. Over-strong determinism expectation (DeterministicPerIsa bundle vs BitwisePortable request)
    per_isa_bundle = json.loads(json.dumps(bundle))
    per_isa_bundle["binding"]["class"] = "DeterministicPerIsa"
    write_jcs(os.path.join(neg_dir, "bundle_per_isa.json"), per_isa_bundle)
    over_exp = json.loads(json.dumps(expectation))
    over_exp["binding"]["class"] = "DeterministicPerIsa"
    over_exp["requested_class"] = "BitwisePortable"
    over_exp_bytes = write_jcs(os.path.join(neg_dir, "expect_over_strong.json"), over_exp)
    over_exp_pin = blake3_hex(over_exp_bytes)

    print(f"{bad_exp_pin}|{over_exp_pin}")
elif cmd == "check_envelope":
    env = json.load(open(sys.argv[2]))
    expected_exit = int(sys.argv[3])
    expect_unavail = sys.argv[4] == "true"
    check_envelope(env, expected_exit, expect_unavail)
    expected_ref = sys.argv[5] if len(sys.argv) > 5 else ""
    if expected_ref:
        actual = env["refusal"]["code"]
        assert actual == expected_ref, f"expected {expected_ref}, got {actual}"
elif cmd == "snapshot":
    print(dir_snapshot_hash(sys.argv[2]))
else:
    raise SystemExit(f"unknown helper subcommand: {cmd}")
PY

STEPS=(
  "journal-help"
  "genesis-export-verify"
  "commit-real-journal"
  "export-real-bundle"
  "verify-unwitnessed"
  "verify-witnessed-resources-authority"
  "neg-unwitnessed-blank-pub-witness"
  "neg-attacker-key-checkpoint"
  "neg-producer-key-checkpoint"
  "neg-late-intake-chronology"
  "neg-tampered-checkpoint-digest"
  "neg-omission-tamper-and-determinism"
  "neg-trust-custody-and-symlink"
)

python3 -I "$HELPER" write_roster "$ROSTER_PATH" "${STEPS[@]}"
"$XTASK_BIN" e2e-log begin --log "$LOG_PATH" --roster "$ROSTER_PATH" --run-id "$RUN_ID" >"$OUT_DIR/begin.json"

TRUST_PATH="$OUT_DIR/trust_dir/trust.json"
python3 -I "$HELPER" write_trust "$TRUST_PATH"

record_step() {
  local step="$1" world="$2" cmd_str="$3" ec="$4" ref="$5" dur="$6" out_file="$7" in_dig="$8" outcome="$9"
  local out_dig out_dig_json detail_json
  out_dig="$(python3 -I "$HELPER" sha256 "$out_file")"
  out_dig_json="$(python3 -I -c 'import json,sys; print(json.dumps({"output":sys.argv[1]},sort_keys=True))' "$out_dig")"
  detail_json="$(python3 -I -c 'import json,sys; print(json.dumps({"inputs_digest":sys.argv[1],"outcome":sys.argv[2],"role":"bd-009-e2e-self-check"},sort_keys=True))' "$in_dig" "$outcome")"
  local args=(
    e2e-log step
    --log "$LOG_PATH"
    --roster "$ROSTER_PATH"
    --run-id "$RUN_ID"
    --step "$step"
    --world "$world"
    --command "$cmd_str"
    --exit-code "$ec"
    --duration-ms "$dur"
    --output-digests-json "$out_dig_json"
    --detail-json "$detail_json"
  )
  if [[ -n "$ref" ]]; then
    args+=(--refusal-code "$ref")
  fi
  "$XTASK_BIN" "${args[@]}" >"$OUT_DIR/log_${step}.json"
}

# Step 1: journal-help (Defect 3: --help, -h, --help --json, and planted malformed --help negative)
t0="$(python3 -I "$HELPER" now_ms)"
"$VERIFY_BIN" journal --help >"$OUT_DIR/help_text.txt"
grep -q "fquarry-verify journal --trust FILE --expect FILE" "$OUT_DIR/help_text.txt"
"$VERIFY_BIN" journal -h >"$OUT_DIR/help_short.txt"
grep -q "fquarry-verify journal --trust FILE --expect FILE" "$OUT_DIR/help_short.txt"
"$VERIFY_BIN" journal --help --json >"$OUT_DIR/help_json.json"
python3 -I "$HELPER" check_envelope "$OUT_DIR/help_json.json" 0 true
set +e
"$VERIFY_BIN" journal --help --unknown >"$OUT_DIR/help_bad.json"
rc_help_bad=$?
set -e
[[ "$rc_help_bad" -eq 2 ]] || { echo "expected exit 2 for --help --unknown, got $rc_help_bad" >&2; exit 8; }
python3 -I "$HELPER" check_envelope "$OUT_DIR/help_bad.json" 2 true FQUARRY-REF-492
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "journal-help" "Replay" "fquarry-verify journal --help [--json]" 0 "" "$dur" "$OUT_DIR/help_json.json" "$(python3 -I "$HELPER" sha256 "$TRUST_PATH")" "HelpAndEnvelopeVerified"

# Initialize a real synthetic Sim company cell via `fquarry intake --initialize`.
"$FQUARRY_BIN" robot-docs schemas --json >"$OUT_DIR/schemas.json"
python3 -I -c '
import json, sys
s = json.load(open(sys.argv[1]))["data"]["synthetic_intake"]["scenario_example"]
with open(sys.argv[2], "w") as f:
    json.dump(s, f, sort_keys=True, separators=(",", ":"))
' "$OUT_DIR/schemas.json" "$OUT_DIR/scenario.json"

CELL_PARENT="$OUT_DIR/company"
CELL_STORE="$CELL_PARENT/cell"
"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --initialize "$OUT_DIR/scenario.json" --json >"$OUT_DIR/init.json"
CFG_DIGEST="$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["data"]["scenario"]["configuration_digest"])' "$OUT_DIR/init.json")"
python3 -I -c 'import json,sys; json.dump(json.load(open(sys.argv[1]))["data"]["next_request"], open(sys.argv[2], "w"), sort_keys=True, separators=(",",":"))' "$OUT_DIR/init.json" "$OUT_DIR/req_base.json"

# Step 2: genesis-export-verify (Defect 1: real empty genesis export -> fquarry-verify journal valid FMT-ENV-1)
t0="$(python3 -I "$HELPER" now_ms)"
mkdir -p "$OUT_DIR/genesis"
python3 -I "$HELPER" make_ledger_query "$OUT_DIR/scenario.json" "$CELL_STORE" "null" "$CFG_DIGEST" "$OUT_DIR/genesis/query.json"
"$FQUARRY_BIN" ledger replay --input "$OUT_DIR/genesis/query.json" --json >"$OUT_DIR/genesis/local_export.json"
python3 -I -c 'import json,sys; json.dump(json.load(open(sys.argv[1]))["export"], open(sys.argv[2], "w"), sort_keys=True, separators=(",",":"))' "$OUT_DIR/genesis/query.json" "$OUT_DIR/binding.json"
"$FQUARRY_BIN" ledger replay --cell "$CELL_PARENT" --head genesis --export-binding "$OUT_DIR/binding.json" --json >"$OUT_DIR/genesis/export.json"
python3 -I "$HELPER" compare_exports "$OUT_DIR/genesis/local_export.json" "$OUT_DIR/genesis/export.json"
GEN_PINS="$(python3 -I "$HELPER" prepare_verify_inputs "$OUT_DIR/genesis/export.json" "$OUT_DIR/genesis" "" "$CFG_DIGEST")"
IFS='|' read -r GEN_EXP_PIN GEN_CFG_PIN GEN_BUNDLE_DIG _ <<< "$GEN_PINS"
"$VERIFY_BIN" journal --trust "$TRUST_PATH" --expect "$OUT_DIR/genesis/expect.json" --expect-digest "$GEN_EXP_PIN" \
  --checkpoint "$OUT_DIR/genesis/checkpoint.json" --resources "$OUT_DIR/genesis/resources.json" \
  --resources-digest "$GEN_CFG_PIN" --authority-history --json "$OUT_DIR/genesis/bundle.json" >"$OUT_DIR/genesis/verify.json"
python3 -I "$HELPER" check_envelope "$OUT_DIR/genesis/verify.json" 0 true
python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))["data"]
assert d["replay"]["disposition"] == "VerifiedWithinScope", d
assert d["replay"]["occurrences"] == "0" and d["replay"]["terminal"] is None, d
assert d["resources"]["balances"]["stock"]["free"] == "100", d
assert d["authority"]["reservations"] == "0", d
' "$OUT_DIR/genesis/verify.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "genesis-export-verify" "Sim" "fquarry ledger replay (genesis) | fquarry-verify journal --resources --authority-history" 0 "" "$dur" "$OUT_DIR/genesis/verify.json" "$GEN_BUNDLE_DIG" "VerifiedWithinScope"

# Step 3: commit-real-journal (7-record real lifecycle: original, alias, durable refusal, 2 fulfils, correction, release)
t0="$(python3 -I "$HELPER" now_ms)"
python3 -I -c '
import json, os, sys
base = json.load(open(sys.argv[1]))
out_dir = sys.argv[2]
def write(name, obj):
    with open(os.path.join(out_dir, name), "w") as f:
        json.dump(obj, f, sort_keys=True, separators=(",", ":"))
write("r1_reserve.json", base)
r2 = json.loads(json.dumps(base))
r2["identity"]["occurrence"] = "reserve-alias"
write("r2_alias.json", r2)
r3 = json.loads(json.dumps(base))
r3["identity"]["occurrence"] = "reserve-overbook"
r3["identity"]["effect"] = "shipment-overbook"
r3["identity"]["transition"] = "reserve-overbook"
r3["operation"] = {"Reserve": {"amounts": {"stock": "101", "slots": "0", "headroom": "0"}}}
write("r3_refused.json", r3)
ops = [
    ("r4_ticket1.json", "ticket-1", "Fulfilled", "reserve-1", {"Fulfil": {"amounts": {"stock": "20", "slots": "15", "headroom": "3"}}}),
    ("r5_ticket2.json", "ticket-2", "Fulfilled", "reserve-1", {"Fulfil": {"amounts": {"stock": "40", "slots": "30", "headroom": "5"}}}),
    ("r6_correct2.json", "ticket-2-r2", "Corrected", "ticket-2", {"Correct": {"ticket": "ticket-2", "amounts": {"stock": "35", "slots": "28", "headroom": "4"}}}),
    ("r7_release.json", "release-1", "Released", "reserve-1", {"Release": {"amounts": {"stock": "5", "slots": "2", "headroom": "1"}}}),
]
for fname, ev, phase, pred, op in ops:
    req = json.loads(json.dumps(base))
    req["identity"]["occurrence"] = ev
    req["identity"]["transition"] = ev
    req["identity"]["phase"] = phase
    req["identity"]["predecessor"] = pred
    req["operation"] = op
    write(fname, req)
' "$OUT_DIR/req_base.json" "$OUT_DIR/work"

"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --input "$OUT_DIR/work/r1_reserve.json" --json >"$OUT_DIR/work/o1.json"
"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --input "$OUT_DIR/work/r2_alias.json" --json >"$OUT_DIR/work/o2.json"
set +e
"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --input "$OUT_DIR/work/r3_refused.json" --json >"$OUT_DIR/work/o3.json"
rc_ref=$?
set -e
[[ "$rc_ref" -eq 6 ]] || { echo "expected exit 6 for durable overbook refusal, got $rc_ref" >&2; exit 8; }
"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --input "$OUT_DIR/work/r4_ticket1.json" --json >"$OUT_DIR/work/o4.json"
"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --input "$OUT_DIR/work/r5_ticket2.json" --json >"$OUT_DIR/work/o5.json"
"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --input "$OUT_DIR/work/r6_correct2.json" --json >"$OUT_DIR/work/o6.json"
"$FQUARRY_BIN" intake --cell "$CELL_PARENT" --input "$OUT_DIR/work/r7_release.json" --json >"$OUT_DIR/work/o7.json"

FINAL_TIP_JSON="$(python3 -I -c 'import json,sys; print(json.dumps(json.load(open(sys.argv[1]))["data"]["head"], sort_keys=True, separators=(",",":")))' "$OUT_DIR/work/o7.json")"
SNAP_BEFORE="$(python3 -I "$HELPER" snapshot "$CELL_STORE")"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "commit-real-journal" "Sim" "fquarry intake (7-frame reserve/alias/refusal/fulfil/correct/release lifecycle)" 0 "" "$dur" "$OUT_DIR/work/o7.json" "$SNAP_BEFORE" "Committed7Frames"

# Step 4: export-real-bundle (real `fquarry ledger replay` export at final tip)
t0="$(python3 -I "$HELPER" now_ms)"
mkdir -p "$OUT_DIR/full"
python3 -I "$HELPER" make_ledger_query "$OUT_DIR/scenario.json" "$CELL_STORE" "$FINAL_TIP_JSON" "$CFG_DIGEST" "$OUT_DIR/full/query.json"
"$FQUARRY_BIN" ledger replay --input "$OUT_DIR/full/query.json" --json >"$OUT_DIR/full/local_export.json"
"$FQUARRY_BIN" ledger replay --cell "$CELL_PARENT" --export-binding "$OUT_DIR/binding.json" --json >"$OUT_DIR/full/export.json"
python3 -I "$HELPER" compare_exports "$OUT_DIR/full/local_export.json" "$OUT_DIR/full/export.json"
EXPECTED_OCCS="reserve-1,reserve-alias,reserve-overbook,ticket-1,ticket-2,ticket-2-r2,release-1"
FULL_PINS="$(python3 -I "$HELPER" prepare_verify_inputs "$OUT_DIR/full/export.json" "$OUT_DIR/full" "$EXPECTED_OCCS" "$CFG_DIGEST")"
IFS='|' read -r FULL_EXP_PIN FULL_CFG_PIN FULL_BUNDLE_DIG _ <<< "$FULL_PINS"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "export-real-bundle" "Sim" "fquarry ledger replay --cell company --export-binding binding.json --json" 0 "" "$dur" "$OUT_DIR/full/export.json" "$FULL_BUNDLE_DIG" "Exported7Frames"

# Step 5: verify-unwitnessed (LocalHistorical / UnwitnessedTime)
t0="$(python3 -I "$HELPER" now_ms)"
"$VERIFY_BIN" journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --json "$OUT_DIR/full/bundle.json" >"$OUT_DIR/full/verify_unwitnessed.json"
python3 -I "$HELPER" check_envelope "$OUT_DIR/full/verify_unwitnessed.json" 0 false
python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))["data"]
r = d["replay"]
assert r["disposition"] == "LocalHistorical" and r["chronology"] == "UnwitnessedTime", r
assert r["occurrences"] == "7" and r["original_effects"] == "5" and r["aliases"] == "1" and r["appended_frames"] == "0", r
assert d["gate_status"] == "Pending", d
' "$OUT_DIR/full/verify_unwitnessed.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "verify-unwitnessed" "Sim" "fquarry-verify journal --trust --expect --expect-digest bundle.json" 0 "" "$dur" "$OUT_DIR/full/verify_unwitnessed.json" "$FULL_BUNDLE_DIG" "LocalHistorical"

# Step 6: verify-witnessed-resources-authority (VerifiedWithinScope + resources + authority + INV-LEDGER-4 read-only)
t0="$(python3 -I "$HELPER" now_ms)"
"$VERIFY_BIN" journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --checkpoint "$OUT_DIR/full/checkpoint.json" --resources "$OUT_DIR/full/resources.json" \
  --resources-digest "$FULL_CFG_PIN" --authority-history --json "$OUT_DIR/full/bundle.json" >"$OUT_DIR/full/verify_full.json"
python3 -I "$HELPER" check_envelope "$OUT_DIR/full/verify_full.json" 0 false
python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))["data"]
r = d["replay"]
assert r["disposition"] == "VerifiedWithinScope" and r["chronology"] == "WitnessedBeforeBothBounds", r
b = d["resources"]["balances"]
assert (b["stock"]["physical"], b["stock"]["reserved"], b["stock"]["free"]) == ("45", "0", "45"), b
assert (b["slots"]["physical"], b["slots"]["reserved"], b["slots"]["free"]) == ("37", "0", "37"), b
assert (b["headroom"]["physical"], b["headroom"]["reserved"], b["headroom"]["free"]) == ("5", "0", "5"), b
assert d["resources"]["reservations"] == "1" and d["resources"]["open_reservations"] == "0" and d["resources"]["tickets"] == "2", d["resources"]
a = d["authority"]
assert a["verification_scope"] == "RecordedGrantStructureAndExposure", a
assert a["reservations"] == "1" and len(a["accounts"]) >= 2, a
for acct in a["accounts"]:
    assert acct["balances"]["stock"]["used"] == "55", acct
assert a["current_authority_checked"] is False and a["grant_authenticity_checked"] is False, a
' "$OUT_DIR/full/verify_full.json"

# A retry alias selects its original receipt cut, not the final or alias head.
mkdir -p "$OUT_DIR/historical"
"$FQUARRY_BIN" ledger replay --cell "$CELL_PARENT" --receipt reserve-alias --export-binding "$OUT_DIR/binding.json" --json >"$OUT_DIR/historical/export.json"
HIST_PINS="$(python3 -I "$HELPER" prepare_verify_inputs "$OUT_DIR/historical/export.json" "$OUT_DIR/historical" "reserve-1" "$CFG_DIGEST")"
IFS='|' read -r HIST_EXP_PIN HIST_CFG_PIN _ _ <<< "$HIST_PINS"
"$VERIFY_BIN" journal --trust "$TRUST_PATH" --expect "$OUT_DIR/historical/expect.json" --expect-digest "$HIST_EXP_PIN" \
  --resources "$OUT_DIR/historical/resources.json" --resources-digest "$HIST_CFG_PIN" \
  --authority-history --json "$OUT_DIR/historical/bundle.json" >"$OUT_DIR/historical/verify.json"
python3 -I "$HELPER" check_envelope "$OUT_DIR/historical/verify.json" 0 false
python3 -I -c '
import json, sys
d = json.load(open(sys.argv[1]))["data"]
first = json.load(open(sys.argv[2]))["data"]["head"]
assert d["replay"]["disposition"] == "LocalHistorical", d
assert d["replay"]["occurrences"] == "1" and d["replay"]["aliases"] == "0", d
assert d["replay"]["terminal"]["head"] == first["digest"], d
b = d["resources"]["balances"]["stock"]
assert (b["physical"], b["reserved"], b["free"]) == ("100", "60", "40"), b
assert d["resources"]["open_reservations"] == "1", d
assert d["gate_status"] == "Pending", d
' "$OUT_DIR/historical/verify.json" "$OUT_DIR/work/o1.json"
SNAP_AFTER="$(python3 -I "$HELPER" snapshot "$CELL_STORE")"
[[ "$SNAP_BEFORE" == "$SNAP_AFTER" ]] || { echo "INV-LEDGER-4 breach: cell store mutated during replay!" >&2; exit 8; }
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "verify-witnessed-resources-authority" "Sim" "fquarry-verify journal --checkpoint --resources --authority-history" 0 "" "$dur" "$OUT_DIR/full/verify_full.json" "$FULL_BUNDLE_DIG" "VerifiedWithinScope"

# Generate planted negative artifacts from the real exported bundle.
NEG_DIR="$OUT_DIR/negatives"
NEG_PINS="$(python3 -I "$HELPER" make_negatives "$OUT_DIR/full" "$NEG_DIR")"
IFS='|' read -r BAD_PUB_PIN OVER_STRONG_PIN <<< "$NEG_PINS"

run_neg() {
  local out_file="$1" exp_rc="$2" exp_ref="$3"
  shift 3
  set +e
  "$VERIFY_BIN" "$@" >"$out_file"
  local rc=$?
  set -e
  if [[ "$rc" -ne "$exp_rc" ]]; then
    echo "expected exit $exp_rc ($exp_ref), got $rc for: $*" >&2
    cat "$out_file" >&2
    exit 8
  fi
  python3 -I "$HELPER" check_envelope "$out_file" "$exp_rc" true "$exp_ref"
}

# Step 7: neg-unwitnessed-blank-pub-witness (Defect 2 planted negative)
t0="$(python3 -I "$HELPER" now_ms)"
run_neg "$NEG_DIR/out_blank_pub.json" 8 FQUARRY-REF-308 \
  journal --trust "$TRUST_PATH" --expect "$NEG_DIR/expect_blank_pub.json" --expect-digest "$BAD_PUB_PIN" \
  --json "$OUT_DIR/full/bundle.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "neg-unwitnessed-blank-pub-witness" "Sim" "fquarry-verify journal (unwitnessed blank publication_witness)" 8 "FQUARRY-REF-308" "$dur" "$NEG_DIR/out_blank_pub.json" "$BAD_PUB_PIN" "RejectedUnwitnessedBlankPubWitness"

# Step 8: neg-attacker-key-checkpoint (Defect 4 planted negative)
t0="$(python3 -I "$HELPER" now_ms)"
run_neg "$NEG_DIR/out_attacker_cp.json" 8 FQUARRY-REF-232 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --checkpoint "$NEG_DIR/cp_attacker.json" --json "$OUT_DIR/full/bundle.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "neg-attacker-key-checkpoint" "Sim" "fquarry-verify journal --checkpoint attacker-signed.json" 8 "FQUARRY-REF-232" "$dur" "$NEG_DIR/out_attacker_cp.json" "$FULL_EXP_PIN" "RejectedAttackerKeyCheckpoint"

# Step 9: neg-producer-key-checkpoint (Defect 4 planted negative)
t0="$(python3 -I "$HELPER" now_ms)"
run_neg "$NEG_DIR/out_producer_cp.json" 8 FQUARRY-REF-232 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --checkpoint "$NEG_DIR/cp_producer.json" --json "$OUT_DIR/full/bundle.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "neg-producer-key-checkpoint" "Sim" "fquarry-verify journal --checkpoint producer-signed.json" 8 "FQUARRY-REF-232" "$dur" "$NEG_DIR/out_producer_cp.json" "$FULL_EXP_PIN" "RejectedProducerKeyCheckpoint"

# Step 10: neg-late-intake-chronology (Defect 4 planted negative)
t0="$(python3 -I "$HELPER" now_ms)"
run_neg "$NEG_DIR/out_late_cp.json" 8 FQUARRY-REF-308 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --checkpoint "$NEG_DIR/cp_late.json" --json "$OUT_DIR/full/bundle.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "neg-late-intake-chronology" "Sim" "fquarry-verify journal --checkpoint late-intake.json" 8 "FQUARRY-REF-308" "$dur" "$NEG_DIR/out_late_cp.json" "$FULL_EXP_PIN" "RejectedLateIntake"

# Step 11: neg-tampered-checkpoint-digest (Defect 4 planted negatives: journal_digest + roster_digest)
t0="$(python3 -I "$HELPER" now_ms)"
run_neg "$NEG_DIR/out_bad_j.json" 8 FQUARRY-REF-233 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --checkpoint "$NEG_DIR/cp_bad_journal.json" --json "$OUT_DIR/full/bundle.json"
run_neg "$NEG_DIR/out_bad_r.json" 8 FQUARRY-REF-233 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --checkpoint "$NEG_DIR/cp_bad_roster.json" --json "$OUT_DIR/full/bundle.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "neg-tampered-checkpoint-digest" "Sim" "fquarry-verify journal --checkpoint tampered-journal-and-roster-digest" 8 "FQUARRY-REF-233" "$dur" "$NEG_DIR/out_bad_r.json" "$FULL_EXP_PIN" "RejectedTamperedCheckpointDigests"

# Step 12: neg-omission-tamper-and-determinism (truncated prefix, bit-flipped frame, altered opening, over-strong class)
t0="$(python3 -I "$HELPER" now_ms)"
run_neg "$OUT_DIR/historical/wrong_terminal.json" 8 FQUARRY-REF-233 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --resources "$OUT_DIR/historical/resources.json" --resources-digest "$HIST_CFG_PIN" \
  --json "$OUT_DIR/historical/bundle.json"
run_neg "$NEG_DIR/out_trunc.json" 8 FQUARRY-REF-233 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --checkpoint "$NEG_DIR/cp_truncated.json" --json "$NEG_DIR/bundle_truncated.json"
run_neg "$NEG_DIR/out_bad_frame.json" 8 FQUARRY-REF-232 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --json "$NEG_DIR/bundle_bad_frame.json"
run_neg "$NEG_DIR/out_bad_cfg.json" 8 FQUARRY-REF-233 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" --expect-digest "$FULL_EXP_PIN" \
  --resources "$NEG_DIR/resources_altered.json" --resources-digest "$FULL_CFG_PIN" \
  --json "$OUT_DIR/full/bundle.json"
run_neg "$NEG_DIR/out_over_strong.json" 8 FQUARRY-REF-233 \
  journal --trust "$TRUST_PATH" --expect "$NEG_DIR/expect_over_strong.json" --expect-digest "$OVER_STRONG_PIN" \
  --json "$NEG_DIR/bundle_per_isa.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "neg-omission-tamper-and-determinism" "Sim" "fquarry-verify journal (truncation, frame tamper, opening tamper, over-strong class)" 8 "FQUARRY-REF-233" "$dur" "$NEG_DIR/out_over_strong.json" "$OVER_STRONG_PIN" "RejectedAll4TamperAndClassControls"

# Step 13: neg-trust-custody-and-symlink (unsafe 0666 trust root -> exit 7 REF-301; symlink bundle -> exit 8 REF-236)
t0="$(python3 -I "$HELPER" now_ms)"
mkdir -p "$NEG_DIR/unsafe_trust_dir"
chmod 700 "$NEG_DIR/unsafe_trust_dir"
cp "$TRUST_PATH" "$NEG_DIR/unsafe_trust_dir/trust.json"
chmod 666 "$NEG_DIR/unsafe_trust_dir/trust.json"
run_neg "$NEG_DIR/out_custody.json" 7 FQUARRY-REF-301 \
  journal --trust "$NEG_DIR/unsafe_trust_dir/trust.json" --expect "$OUT_DIR/full/expect.json" \
  --expect-digest "$FULL_EXP_PIN" --json "$OUT_DIR/full/bundle.json"
ln -s "$OUT_DIR/full/bundle.json" "$NEG_DIR/bundle_link.json"
run_neg "$NEG_DIR/out_symlink.json" 8 FQUARRY-REF-236 \
  journal --trust "$TRUST_PATH" --expect "$OUT_DIR/full/expect.json" \
  --expect-digest "$FULL_EXP_PIN" --json "$NEG_DIR/bundle_link.json"
t1="$(python3 -I "$HELPER" now_ms)"
dur=$((t1 - t0)); (( dur < 1 )) && dur=1
record_step "neg-trust-custody-and-symlink" "Sim" "fquarry-verify journal (0666 trust custody + symlink bundle)" 7 "FQUARRY-REF-301" "$dur" "$NEG_DIR/out_custody.json" "$FULL_EXP_PIN" "RejectedUnsafeCustodyAndSymlink"

# Verify complete BD-017 hash-linked log + 3 tamper controls (missing, reordered, duplicate -> exit 8).
"$XTASK_BIN" e2e-log check --log "$LOG_PATH" --roster "$ROSTER_PATH" >"$OUT_DIR/check_ok.json"

head -n "$(( ${#STEPS[@]} - 1 ))" "$LOG_PATH" >"$OUT_DIR/tamper_missing.jsonl"
set +e
"$XTASK_BIN" e2e-log check --log "$OUT_DIR/tamper_missing.jsonl" --roster "$ROSTER_PATH" >/dev/null 2>&1
rc_missing=$?
set -e
[[ "$rc_missing" -eq 8 ]] || { echo "missing-step tamper expected exit 8, got $rc_missing" >&2; exit 8; }

{ head -n 1 "$LOG_PATH"; sed -n '3p' "$LOG_PATH"; sed -n '2p' "$LOG_PATH"; tail -n +4 "$LOG_PATH"; } >"$OUT_DIR/tamper_reordered.jsonl"
set +e
"$XTASK_BIN" e2e-log check --log "$OUT_DIR/tamper_reordered.jsonl" --roster "$ROSTER_PATH" >/dev/null 2>&1
rc_reorder=$?
set -e
[[ "$rc_reorder" -eq 8 ]] || { echo "reordered-step tamper expected exit 8, got $rc_reorder" >&2; exit 8; }

{ cat "$LOG_PATH"; tail -n 1 "$LOG_PATH"; } >"$OUT_DIR/tamper_duplicate.jsonl"
set +e
"$XTASK_BIN" e2e-log check --log "$OUT_DIR/tamper_duplicate.jsonl" --roster "$ROSTER_PATH" >/dev/null 2>&1
rc_dup=$?
set -e
[[ "$rc_dup" -eq 8 ]] || { echo "duplicate-step tamper expected exit 8, got $rc_dup" >&2; exit 8; }

printf '{"status":"PassSelfVerified","bead":"BD-009","steps_logged":%d,"tamper_controls":"all_3_rejected_exit_8","store_readonly_verified":true}\n' "${#STEPS[@]}"
