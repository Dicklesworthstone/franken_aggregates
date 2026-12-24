#!/usr/bin/env python3
"""GATE-VERIFY-02 plan lint, §45.3 stage-key registry checker, and pure-Python BLAKE3 (BD-014).

Run strictly in isolated mode:
  python3 -I tools/oc/plan_lint.py --plan <plan.md> --designs <stage_designs.toml> \
      --power <power_register.toml> --mor-case <MOR_CASE.md> [--trust-root <trust.json>] \
      [--milestone M0] [--check-facts]

Exits 0 on a clean plan cut; exits 8 with machine-readable JSON naming every uncovered stage key,
missing producer registration, power-register defect, script digest mismatch, or unanchored FACT.
Zero third-party dependencies (stdlib only).
"""
import argparse
import json
import pathlib
import re
import struct
import sys
import tomllib


# --- Pure-Python canonical BLAKE3-256 (matches Rust `blake3::hash` byte-for-byte) ---
_IV = (
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
    0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
)
_MSG_PERM = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
_CHUNK_START = 1 << 0
_CHUNK_END = 1 << 1
_PARENT = 1 << 2
_ROOT = 1 << 3
_MASK32 = 0xFFFFFFFF


def _rotr32(x: int, n: int) -> int:
    return ((x >> n) | ((x << (32 - n)) & _MASK32)) & _MASK32


def _g(state: list[int], a: int, b: int, c: int, d: int, mx: int, my: int) -> None:
    state[a] = (state[a] + state[b] + mx) & _MASK32
    state[d] = _rotr32(state[d] ^ state[a], 16)
    state[c] = (state[c] + state[d]) & _MASK32
    state[b] = _rotr32(state[b] ^ state[c], 12)
    state[a] = (state[a] + state[b] + my) & _MASK32
    state[d] = _rotr32(state[d] ^ state[a], 8)
    state[c] = (state[c] + state[d]) & _MASK32
    state[b] = _rotr32(state[b] ^ state[c], 7)


def _compress(cv: tuple[int, ...], block_words: list[int], counter: int, block_len: int, flags: int) -> list[int]:
    state = [
        cv[0], cv[1], cv[2], cv[3], cv[4], cv[5], cv[6], cv[7],
        _IV[0], _IV[1], _IV[2], _IV[3],
        counter & _MASK32, (counter >> 32) & _MASK32,
        block_len & _MASK32, flags & _MASK32,
    ]
    m = list(block_words)
    for r in range(7):
        _g(state, 0, 4, 8, 12, m[0], m[1])
        _g(state, 1, 5, 9, 13, m[2], m[3])
        _g(state, 2, 6, 10, 14, m[4], m[5])
        _g(state, 3, 7, 11, 15, m[6], m[7])
        _g(state, 0, 5, 10, 15, m[8], m[9])
        _g(state, 1, 6, 11, 12, m[10], m[11])
        _g(state, 2, 7, 8, 13, m[12], m[13])
        _g(state, 3, 4, 9, 14, m[14], m[15])
        if r < 6:
            m = [m[i] for i in _MSG_PERM]
    for i in range(8):
        state[i] ^= state[i + 8]
        state[i + 8] ^= cv[i]
    return state


def _words_from_le_bytes(b: bytes) -> list[int]:
    padded = b + b"\x00" * (64 - len(b))
    return list(struct.unpack("<16I", padded))


def _chunk_output(chunk_bytes: bytes, chunk_counter: int) -> tuple[tuple[int, ...], list[int], int, int, int]:
    cv = _IV
    if len(chunk_bytes) == 0:
        return (cv, [0] * 16, chunk_counter, 0, _CHUNK_START | _CHUNK_END)
    offset = 0
    block_idx = 0
    while True:
        block = chunk_bytes[offset:offset + 64]
        is_first = block_idx == 0
        is_last = (offset + 64) >= len(chunk_bytes)
        flags = (_CHUNK_START if is_first else 0) | (_CHUNK_END if is_last else 0)
        words = _words_from_le_bytes(block)
        if is_last:
            return (cv, words, chunk_counter, len(block), flags)
        out = _compress(cv, words, chunk_counter, len(block), flags)
        cv = tuple(out[:8])
        offset += 64
        block_idx += 1


def _parent_output(left_cv: tuple[int, ...], right_cv: tuple[int, ...]) -> tuple[tuple[int, ...], list[int], int, int, int]:
    words = list(left_cv) + list(right_cv)
    return (_IV, words, 0, 64, _PARENT)


def _chaining_value(out_tuple: tuple[tuple[int, ...], list[int], int, int, int]) -> tuple[int, ...]:
    cv, words, counter, blen, flags = out_tuple
    return tuple(_compress(cv, words, counter, blen, flags)[:8])


def blake3_hex(data: bytes) -> str:
    """Compute canonical 64-lowercase-hex BLAKE3-256 digest matching `blake3::hash`."""
    if len(data) <= 1024:
        cv, words, counter, blen, flags = _chunk_output(data, 0)
        out = _compress(cv, words, counter, blen, flags | _ROOT)
        return struct.pack("<8I", *out[:8]).hex()

    cv_stack: list[tuple[int, ...]] = []
    chunk_counter = 0
    offset = 0
    total = len(data)
    while offset < total:
        chunk = data[offset:offset + 1024]
        offset += 1024
        is_last_chunk = offset >= total
        out_t = _chunk_output(chunk, chunk_counter)
        if is_last_chunk:
            while cv_stack:
                left = cv_stack.pop()
                right = _chaining_value(out_t)
                out_t = _parent_output(left, right)
            cv, words, counter, blen, flags = out_t
            root = _compress(cv, words, counter, blen, flags | _ROOT)
            return struct.pack("<8I", *root[:8]).hex()
        new_cv = _chaining_value(out_t)
        total_chunks = chunk_counter + 1
        while (total_chunks & 1) == 0:
            left = cv_stack.pop()
            new_cv = _chaining_value(_parent_output(left, new_cv))
            total_chunks >>= 1
        cv_stack.append(new_cv)
        chunk_counter += 1
    raise AssertionError("unreachable")


def compute_stage_key(milestone: str, gate: str, scope: str, treatment: str, bead: str) -> str:
    """Canonical BLAKE3-256 stage key shared identically with `fquarry-verify::gates::stage_design`."""
    payload = f"fquarry.stage_key.v1\n{milestone}\n{gate}\n{scope}\n{treatment}\n{bead}".encode("utf-8")
    return blake3_hex(payload)


def _cells(line: str) -> list[str]:
    return [c.strip() for c in line.strip().strip("|").split("|")]


def parse_stage_rows(plan_text: str) -> list[dict]:
    """Parse all 7-column §45.3 stage rows from plan Markdown."""
    m = re.search(r"^### 45\.3.*?(?=^### 45\.4|\Z)", plan_text, re.M | re.S)
    section_text = m.group(0) if m else plan_text
    rows = []
    for line in section_text.splitlines():
        if re.match(r"^\| M[0-4](?:[–-]M[0-4])? \|", line):
            c = _cells(line)
            if len(c) != 7:
                continue
            ms, gate, scope, treatment, wp, bead, fallback = c
            if treatment not in ("exit", "capability", "monitor"):
                continue
            key = compute_stage_key(ms, gate, scope, treatment, bead)
            rows.append({
                "stage_key": key,
                "milestone": ms,
                "gate": gate,
                "scope": scope,
                "treatment": treatment,
                "wp": wp,
                "bead": bead,
                "fallback": fallback,
            })
    return rows


def load_mor_case_ids(mor_text: str) -> set[str]:
    """Extract every indexed `E###` row id from `MOR_CASE.md`."""
    return set(re.findall(r"^\|\s*(E\d{3})\s*\|", mor_text, re.M))


_FACT_PARA_RX = re.compile(r"(?:^|\*\*|-\s+)FACT(?:\*\*|\.|[:\s·(])")
_E_ID_RX = re.compile(r"\bE\d{3}\b")
_PATH_LINE_COMMIT_RX = re.compile(r"[A-Za-z0-9_./-]+\.[A-Za-z0-9_]+:\d+@[0-9a-fA-F]{7,40}\b")
_URL_RX = re.compile(r"https?://[^\s)>`\"']+")
_DATE_RX = re.compile(
    r"\b(?:20\d{2}-\d{2}-\d{2}|(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*\s+\d{1,2},\s*20\d{2})\b"
)
_CMD_RX = re.compile(
    r"`(?:cargo|fquarry|xtask|python3|git|br|sysctl|rg|rustc|fa|bash|sh|tests/e2e/|tools/oc/)[^`]*`|\bcommand:\s*\S+"
)


def lint_fact_anchors(markdown_text: str, mor_ids: set[str]) -> list[dict]:
    """Validate every FACT-labelled paragraph has a valid anchor of one of the 4 §S2 forms."""
    failures = []
    # Split into blank-line-separated paragraphs while tracking start line number.
    lines = markdown_text.splitlines()
    paragraphs: list[tuple[int, str]] = []
    cur_start = None
    cur_lines: list[str] = []
    in_fence = False
    for idx, line in enumerate(lines, 1):
        if line.strip().startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        if not line.strip():
            if cur_lines and cur_start is not None:
                paragraphs.append((cur_start, " ".join(cur_lines)))
                cur_lines = []
                cur_start = None
        else:
            if cur_start is None:
                cur_start = idx
            cur_lines.append(line.strip())
    if cur_lines and cur_start is not None:
        paragraphs.append((cur_start, " ".join(cur_lines)))

    for start_line, para in paragraphs:
        if not _FACT_PARA_RX.search(para):
            continue
        # Check for invalid E### references first (never allowed).
        e_refs = _E_ID_RX.findall(para)
        bad_e_refs = [e for e in e_refs if e not in mor_ids]
        if bad_e_refs:
            failures.append({
                "line": start_line,
                "reason": f"FACT cites nonexistent MOR_CASE anchor(s): {', '.join(bad_e_refs)}",
                "excerpt": para[:120],
            })
            continue

        has_valid_e = len(e_refs) > 0
        has_path_commit = bool(_PATH_LINE_COMMIT_RX.search(para))
        has_cmd = bool(_CMD_RX.search(para))
        urls = _URL_RX.findall(para)
        has_date = bool(_DATE_RX.search(para))
        has_dated_url = bool(urls) and has_date

        if urls and not has_date:
            failures.append({
                "line": start_line,
                "reason": "FACT contains URL anchor without an access date",
                "excerpt": para[:120],
            })
            continue

        if not (has_valid_e or has_path_commit or has_cmd or has_dated_url):
            failures.append({
                "line": start_line,
                "reason": "FACT paragraph lacks any valid anchor (E###, path:line@commit, command, or dated URL)",
                "excerpt": para[:120],
            })
    return failures


def _target_milestone_matches(row_milestone: str, target_milestone: str) -> bool:
    if row_milestone == target_milestone:
        return True
    for sep in ("–", "-"):
        if sep in row_milestone:
            end = row_milestone.split(sep, 1)[1]
            return end == target_milestone
    return False


def read_roster(entry: dict, gate: str, repo_root: pathlib.Path) -> tuple[str, list[dict]]:
    """Why the roster of a design does not hold ("" if it does), and the stage registrations that it names.

    `expected_roster` names committed step-roster files, separated by commas. Any of them may be a `stage.json`; a row
    that several beads share has one for each. `mutated_controls` then repeats, in the same order, the digest that each
    registration gives its controls, and otherwise names steps.
    """
    steps: set[str] = set()
    registrations: list[dict] = []
    for rel in (part.strip() for part in entry.get("expected_roster", "").split(",")):
        try:
            roster = json.loads((repo_root / rel).read_text(encoding="utf-8"))
        except (OSError, ValueError) as err:
            return f"cannot read roster `{rel}`: {type(err).__name__}", []
        if "registration" in roster:
            registration = roster["registration"]
            if registration["gate"] != gate:
                return f"`{rel}` registers {registration['gate']}", []
            registrations.append(registration)
            roster = registration["expected_roster"]
        listed = {step["step"] for step in roster.get("steps", [])}
        if not listed - steps:
            return f"`{rel}` adds no step", []
        steps |= listed
    controls = [part.strip() for part in entry.get("mutated_controls", "").split(",")]
    if registrations:
        if controls != [each["operating_characteristic"]["Deterministic"]["mutated_controls"] for each in registrations]:
            return "mutated_controls is not the digest in each registration", []
        return "", registrations
    missing = [name for name in controls if name not in steps]
    return (f"mutated controls that are no step of the roster: {', '.join(missing)}" if missing else ""), []


def lint_stages(
    rows: list[dict],
    designs_data: dict,
    power_data: dict,
    repo_root: pathlib.Path,
    milestone: str = "M0",
    trust_root_stages: list[dict] | None = None,
) -> dict:
    designs_by_key: dict[str, dict] = {}
    duplicate_design_keys: list[str] = []
    for entry in designs_data.get("stages", []):
        k = entry.get("stage_key", "")
        if k in designs_by_key:
            duplicate_design_keys.append(k)
        designs_by_key[k] = entry

    power_by_key: dict[str, dict] = {}
    power_errors: list[str] = []
    for row in power_data.get("rows", []):
        k = row.get("stage_key", "")
        for req_field in ("n_req", "mde", "rho", "tail", "projected_date", "script_path", "script_digest"):
            val = row.get(req_field)
            if val is None or (isinstance(val, str) and not val.strip()):
                power_errors.append(f"power_register row `{k}` missing required field `{req_field}`")
        power_by_key[k] = row

    uncovered_keys: list[str] = []
    invalid_designs: list[str] = []
    script_digest_mismatches: list[str] = []
    missing_producer_registrations: list[str] = []
    counts_by_milestone: dict[str, dict[str, int]] = {}

    for r in rows:
        ms = r["milestone"]
        k = r["stage_key"]
        counts_by_milestone.setdefault(ms, {"full_design": 0, "producer_registered": 0, "producer_slot": 0})
        entry = designs_by_key.get(k)
        if entry is None:
            uncovered_keys.append(f"{ms}:{r['gate']}:{k}")
            continue

        kind = entry.get("kind", "")
        is_target = _target_milestone_matches(ms, milestone)
        registrations: list[dict] = []
        if is_target and kind in ("deterministic", "producer_registered"):
            problem, registrations = read_roster(entry, r["gate"], repo_root)
            if problem:
                invalid_designs.append(f"{r['gate']} ({k}): {problem}")
        elif kind == "deterministic" and not (entry.get("expected_roster") and entry.get("mutated_controls")):
            invalid_designs.append(f"{r['gate']} ({k}): deterministic design missing expected_roster or mutated_controls")

        if is_target:
            if kind == "deterministic":
                counts_by_milestone[ms]["full_design"] += 1
            elif kind == "statistical":
                req_stat = (
                    "sampling_unit", "dependence", "hypotheses", "tail",
                    "threshold", "allocated_error", "p_pass_at_good",
                    "p_pass_at_bad", "script_path", "script_digest",
                )
                missing_f = [f for f in req_stat if not str(entry.get(f, "")).strip()]
                if missing_f:
                    invalid_designs.append(f"{r['gate']} ({k}): statistical design missing {', '.join(missing_f)}")
                script_rel = entry.get("script_path", "")
                expected_dig = entry.get("script_digest", "")
                script_path = repo_root / script_rel
                if not script_path.is_file():
                    script_digest_mismatches.append(f"{r['gate']} ({k}): missing OC script `{script_rel}`")
                else:
                    actual_dig = blake3_hex(script_path.read_bytes())
                    if actual_dig != expected_dig:
                        script_digest_mismatches.append(
                            f"{r['gate']} ({k}): script digest mismatch for `{script_rel}`: expected {expected_dig}, actual {actual_dig}"
                        )
                if k not in power_by_key:
                    power_errors.append(f"statistical stage `{r['gate']}` ({k}) missing row in power_register.toml")
                counts_by_milestone[ms]["full_design"] += 1
            elif kind == "producer_registered":
                prod = str(entry.get("producer", "")).strip()
                if not prod:
                    invalid_designs.append(f"{r['gate']} ({k}): producer_registered slot missing producer")
                if trust_root_stages is not None and not (registrations and all(
                    any(all(stage.get(name) == value for name, value in each.items()) for stage in trust_root_stages)
                    for each in registrations
                )):
                    missing_producer_registrations.append(f"{r['gate']} ({k}, producer={prod})")
                counts_by_milestone[ms]["producer_registered"] += 1
            else:
                invalid_designs.append(f"{r['gate']} ({k}): target milestone {milestone} requires deterministic, statistical, or producer_registered, got `{kind}`")
        else:
            # Later milestone stage key: must have producer and design_milestone (or full design).
            if kind in ("deterministic", "statistical"):
                counts_by_milestone[ms]["full_design"] += 1
            elif kind == "producer_slot":
                prod = str(entry.get("producer", "")).strip()
                dms = str(entry.get("design_milestone", "")).strip()
                if not prod or not dms:
                    invalid_designs.append(f"{ms}:{r['gate']} ({k}): producer_slot requires both producer and design_milestone")
                counts_by_milestone[ms]["producer_slot"] += 1
            else:
                invalid_designs.append(f"{ms}:{r['gate']} ({k}): later stage requires producer_slot or full design, got `{kind}`")

    # Also verify script digests for every power_register row.
    for k, prow in power_by_key.items():
        script_rel = prow.get("script_path", "")
        expected_dig = prow.get("script_digest", "")
        if script_rel:
            sp = repo_root / script_rel
            if not sp.is_file():
                script_digest_mismatches.append(f"power_register ({k}): missing script `{script_rel}`")
            else:
                actual = blake3_hex(sp.read_bytes())
                if actual != expected_dig:
                    script_digest_mismatches.append(
                        f"power_register ({k}): script digest mismatch for `{script_rel}`: expected {expected_dig}, actual {actual}"
                    )

    passed = (
        len(duplicate_design_keys) == 0
        and len(uncovered_keys) == 0
        and len(invalid_designs) == 0
        and len(script_digest_mismatches) == 0
        and len(power_errors) == 0
        and len(missing_producer_registrations) == 0
    )
    return {
        "passed": passed,
        "milestone": milestone,
        "stage_row_count": len(rows),
        "counts_by_milestone": counts_by_milestone,
        "duplicate_design_keys": duplicate_design_keys,
        "uncovered_keys": uncovered_keys,
        "invalid_designs": invalid_designs,
        "script_digest_mismatches": script_digest_mismatches,
        "power_errors": power_errors,
        "missing_producer_registrations": missing_producer_registrations,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="GATE-VERIFY-02 plan lint (BD-014)")
    parser.add_argument("--plan", default=None, help="Path to plan Markdown")
    parser.add_argument("--designs", default=None, help="Path to stage_designs.toml")
    parser.add_argument("--power", default=None, help="Path to power_register.toml")
    parser.add_argument("--mor-case", default=None, help="Path to MOR_CASE.md")
    parser.add_argument("--repo-root", default=".", help="Repository root for resolving OC script paths")
    parser.add_argument("--milestone", default="M0", help="Active milestone to lint (default M0)")
    parser.add_argument("--trust-root", default=None, help="Optional verifier TrustRoot JSON to verify producer registrations")
    parser.add_argument("--check-facts", action="store_true", help="Also lint FACT anchors in --plan")
    parser.add_argument("--blake3-file", default=None, help="Utility: print canonical BLAKE3-256 hex digest of a file")
    args = parser.parse_args()

    if args.blake3_file:
        p = pathlib.Path(args.blake3_file)
        print(blake3_hex(p.read_bytes()))
        return 0

    for flag, val in (("--plan", args.plan), ("--designs", args.designs), ("--power", args.power), ("--mor-case", args.mor_case)):
        if not val:
            parser.error(f"{flag} is required unless --blake3-file is given")

    plan_path = pathlib.Path(args.plan)
    designs_path = pathlib.Path(args.designs)
    power_path = pathlib.Path(args.power)
    mor_path = pathlib.Path(args.mor_case)
    repo_root = pathlib.Path(args.repo_root)

    plan_text = plan_path.read_text(encoding="utf-8")
    rows = parse_stage_rows(plan_text)
    designs_data = tomllib.loads(designs_path.read_text(encoding="utf-8"))
    power_data = tomllib.loads(power_path.read_text(encoding="utf-8"))
    mor_ids = load_mor_case_ids(mor_path.read_text(encoding="utf-8"))

    trust_stages: list[dict] | None = None
    if args.trust_root:
        tr = json.loads(pathlib.Path(args.trust_root).read_text(encoding="utf-8"))
        trust_stages = tr.get("stages", [])

    stage_report = lint_stages(rows, designs_data, power_data, repo_root, args.milestone, trust_stages)
    fact_failures = lint_fact_anchors(plan_text, mor_ids) if args.check_facts else []

    overall_passed = stage_report["passed"] and len(fact_failures) == 0
    report = {
        "schema": "fquarry.plan_lint_report.v1",
        "stage_report": stage_report,
        "fact_check_enabled": args.check_facts,
        "fact_failures": fact_failures,
        "passed": overall_passed,
    }
    print(json.dumps(report, sort_keys=True))
    return 0 if overall_passed else 8


if __name__ == "__main__":
    sys.exit(main())
