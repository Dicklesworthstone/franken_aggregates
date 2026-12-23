#!/usr/bin/env python3
"""BLAKE3-256 stand-in for `b3sum --no-names [FILE|-]...` on runners without the b3sum CLI.

Pure-Python BLAKE3 reference (same code as tests/e2e/bd-001.01.sh's fallback): one lowercase
64-hex digest per input, one per line. With no FILE, or FILE `-`, it hashes stdin.
"""
import struct
import sys

IV = [
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
    0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
]
MSG_PERM = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]
CHUNK_START = 1 << 0
CHUNK_END = 1 << 1
PARENT = 1 << 2
ROOT = 1 << 3
DERIVE_KEY_CONTEXT = 1 << 5
DERIVE_KEY_MATERIAL = 1 << 6

def rotr(x, n):
    return ((x >> n) | ((x << (32 - n)) & 0xFFFFFFFF)) & 0xFFFFFFFF

def g(s, a, b, c, d, mx, my):
    s[a] = (s[a] + s[b] + mx) & 0xFFFFFFFF
    s[d] = rotr(s[d] ^ s[a], 16)
    s[c] = (s[c] + s[d]) & 0xFFFFFFFF
    s[b] = rotr(s[b] ^ s[c], 12)
    s[a] = (s[a] + s[b] + my) & 0xFFFFFFFF
    s[d] = rotr(s[d] ^ s[a], 8)
    s[c] = (s[c] + s[d]) & 0xFFFFFFFF
    s[b] = rotr(s[b] ^ s[c], 7)

def round_fn(s, m):
    g(s, 0, 4, 8, 12, m[0], m[1])
    g(s, 1, 5, 9, 13, m[2], m[3])
    g(s, 2, 6, 10, 14, m[4], m[5])
    g(s, 3, 7, 11, 15, m[6], m[7])
    g(s, 0, 5, 10, 15, m[8], m[9])
    g(s, 1, 6, 11, 12, m[10], m[11])
    g(s, 2, 7, 8, 13, m[12], m[13])
    g(s, 3, 4, 9, 14, m[14], m[15])

def compress(cv, block_words, counter, block_len, flags):
    s = [
        cv[0], cv[1], cv[2], cv[3], cv[4], cv[5], cv[6], cv[7],
        IV[0], IV[1], IV[2], IV[3],
        counter & 0xFFFFFFFF, (counter >> 32) & 0xFFFFFFFF, block_len, flags,
    ]
    m = list(block_words)
    for r in range(7):
        round_fn(s, m)
        if r < 6:
            m = [m[i] for i in MSG_PERM]
    for i in range(8):
        s[i] ^= s[i + 8]
        s[i + 8] ^= cv[i]
    return s

def words_from_block(block):
    padded = block + b"\x00" * (64 - len(block))
    return list(struct.unpack("<16I", padded))

def chunk_output(chunk_bytes, chunk_counter, key=IV, mode=0):
    cv = list(key)
    if len(chunk_bytes) == 0:
        return (cv, [0] * 16, chunk_counter, 0, CHUNK_START | CHUNK_END | mode)
    offset = 0
    block_idx = 0
    total = len(chunk_bytes)
    while offset < total:
        end = min(offset + 64, total)
        block = chunk_bytes[offset:end]
        is_last = end == total
        flags = mode | (CHUNK_START if block_idx == 0 else 0) | (CHUNK_END if is_last else 0)
        bw = words_from_block(block)
        if is_last:
            return (cv, bw, chunk_counter, len(block), flags)
        cv = compress(cv, bw, chunk_counter, len(block), flags)[:8]
        offset = end
        block_idx += 1

def parent_output(left_cv, right_cv, key=IV, mode=0):
    return (list(key), left_cv + right_cv, 0, 64, PARENT | mode)

def output_cv(out):
    return compress(*out)[:8]

def output_root_hex(out):
    cv, bw, ctr, blen, flags = out
    words = compress(cv, bw, ctr, blen, flags | ROOT)[:8]
    return b"".join(struct.pack("<I", w) for w in words).hex()


def blake3_hex(data, key=IV, mode=0):
    if len(data) == 0:
        return output_root_hex(chunk_output(b"", 0, key, mode))
    cv_stack = []
    chunk_ctr = 0
    pos = 0
    while True:
        end = min(pos + 1024, len(data))
        out = chunk_output(data[pos:end], chunk_ctr, key, mode)
        pos = end
        if pos == len(data):
            while cv_stack:
                out = parent_output(cv_stack.pop(), output_cv(out), key, mode)
            return output_root_hex(out)
        cv = output_cv(out)
        chunk_ctr += 1
        total_chunks = chunk_ctr
        while (total_chunks & 1) == 0:
            cv = output_cv(parent_output(cv_stack.pop(), cv, key, mode))
            total_chunks >>= 1
        cv_stack.append(cv)


def derive_key_hex(context, data):
    """BLAKE3's key derivation, `b3sum --derive-key CONTEXT`: 32 bytes for `data` in the domain `context`."""
    key = struct.unpack("<8I", bytes.fromhex(blake3_hex(context.encode(), mode=DERIVE_KEY_CONTEXT)))
    return blake3_hex(data, key, DERIVE_KEY_MATERIAL)


def main(argv):
    paths = [a for a in argv if a != "--no-names"] or ["-"]
    for path in paths:
        if path == "-":
            data = sys.stdin.buffer.read()
        else:
            with open(path, "rb") as file:
                data = file.read()
        print(blake3_hex(data))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
