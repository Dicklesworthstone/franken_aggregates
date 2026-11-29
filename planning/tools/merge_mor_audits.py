#!/usr/bin/env python3
"""Fold independent audit records into the canonical MOR claim ledger (MOR Prompt 5, mechanical).

Usage: python3 -I planning/tools/merge_mor_audits.py <run_dir> MOR_CLAIMS.jsonl MOR_CLAIMS.next.jsonl

For each claim with exactly one audit record (matched by claim_id; never merged into another ID):
status <- outcome; statement <- corrected_statement (original kept as pre_audit_statement); auditor; audit_record_refs
<- [audit_id]; evidence_refs <- E### actually inspected that exist in the original refs or MOR_CASE (else original);
audit_evidence_inspected <- full inspected list; independence_groups <- independence_assessment;
alternative_or_defeater_check, resolution_or_reversal (<- resolution_analysis), uncertainty (<- remaining_uncertainty)
and decision_impact updated. Refuses (exit 8) when an auditor authored any contributing raw assignment, when a claim
has zero or several audits, or an audit names an unknown claim. Exit 2 on usage. Never edits the inputs.
"""
import json
import re
import sys
from pathlib import Path

AUTHORS = {"P00-BASELINE": "cod_4", "P01-FQ-value-levers": "agy_2", "P02-SB-twin-identification": "cod_4",
           "P03-ADV-gym-exploits": "cod_1", "P04-ETH-competition-law-and-licences": "cod_2"}
OUTCOMES = {"VERIFIED", "PARTIALLY_SUPPORTED", "HYPOTHESIS", "REJECTED", "DUPLICATE", "NON_MATERIAL", "SUPERSEDED"}
EID = re.compile(r"\bE\d{3,}\b")


def as_list(v):
    if v is None:
        return []
    return v if isinstance(v, list) else [v]


def main(argv):
    if len(argv) != 4:
        print(__doc__)
        return 2
    run, src, dst = Path(argv[1]), Path(argv[2]), Path(argv[3])
    case_ids = set(EID.findall((src.parent / "MOR_CASE.md").read_text(encoding="utf-8")))
    claims = [json.loads(l) for l in src.read_text(encoding="utf-8").splitlines() if l.strip()]
    by_id = {c["claim_id"]: c for c in claims}
    audits, problems = {}, []
    for f in sorted((run / "audit").glob("*.jsonl")):
        for n, line in enumerate(f.read_text(encoding="utf-8").splitlines(), 1):
            if not line.strip():
                continue
            a = json.loads(line)
            cid = a.get("claim_id")
            if cid not in by_id:
                problems.append(f"UNKNOWN claim {cid} in {f.name}:{n}")
                continue
            if a.get("outcome") not in OUTCOMES:
                problems.append(f"BADOUTCOME {cid} {a.get('outcome')!r} in {f.name}:{n}")
            audits.setdefault(cid, []).append(a)
    for cid, c in by_id.items():
        got = audits.get(cid, [])
        if len(got) != 1:
            problems.append(f"AUDITS {cid}: {len(got)}")
            continue
        a = got[0]
        contrib = {c.get("assignment_id")} | {re.sub(r"-C\d+$", "", s) for s in as_list(c.get("source_claim_ids"))}
        authors = {AUTHORS.get(x) for x in contrib if x}
        if a.get("auditor") in authors:
            problems.append(f"SELF-AUDIT {cid}: auditor {a.get('auditor')} authored {sorted(contrib)}")
            continue
        insp = [str(x) for x in as_list(a.get("evidence_inspected"))]
        eids = sorted({e for x in insp for e in EID.findall(x)} & case_ids, key=lambda e: int(e[1:]))
        c["pre_audit_statement"] = c["statement"]
        if a.get("corrected_statement"):
            c["statement"] = a["corrected_statement"]
        c["status"] = a["outcome"]
        if a["outcome"] in ("DUPLICATE", "NON_MATERIAL", "SUPERSEDED") and not c.get("disposition_reason"):
            c["disposition_reason"] = (a.get("resolution_analysis") or a.get("decision_impact") or "")[:600]
        c["auditor"] = a.get("auditor")
        c["audit_record_refs"] = [a["audit_id"]]
        c["evidence_refs"] = eids or c.get("evidence_refs", [])
        c["audit_evidence_inspected"] = insp
        c["independence_groups"] = [str(x) for x in as_list(a.get("independence_assessment"))] or \
            c.get("independence_groups", [])
        for k_claim, k_audit in (("alternative_or_defeater_check", "alternative_or_defeater_check"),
                                 ("resolution_or_reversal", "resolution_analysis"),
                                 ("uncertainty", "remaining_uncertainty"), ("decision_impact", "decision_impact")):
            if a.get(k_audit):
                c[k_claim] = a[k_audit]
        if a.get("execution_performed"):
            c["audit_execution"] = a["execution_performed"]
    if problems:
        print("\n".join(problems))
        return 8
    dst.write_text("".join(json.dumps(c, ensure_ascii=False) + "\n" for c in claims), encoding="utf-8")
    counts = {}
    for c in claims:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    print(f"merged={len(claims)} -> {dst}; " + ", ".join(f"{k}={v}" for k, v in sorted(counts.items())))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
