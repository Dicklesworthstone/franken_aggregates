#!/usr/bin/env python3
"""A synthetic milestone of three exit stages for tests/e2e/bd-068.01.sh, made without product code.

    python3 -I synthetic_milestone.py roster DIR PUBLIC_KEY_HEX    the stages, the frozen cut and who may verify
    python3 -I synthetic_milestone.py receipts DIR KEY_FILE        three signed receipts, one input per case, and what
                                                                   the collector must answer to each
    python3 -I synthetic_milestone.py assembly DIR                 the inputs of the assembly, from the signed receipt

The receipts are signed by OpenSSL, so the verifier meets signatures that its own library did not make. The expected
answers follow from the roster and from plan §41.2 and §45.1; nothing here reads an answer of the verifier.
"""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.append(str(Path(__file__).resolve().parent))
from b3sum import blake3_hex as blake3  # noqa: E402

REFUSED = {"exit_code": 8, "refusal_code": "FQUARRY-REF-233"}
VERIFIER, HOST = "synthetic-verifier", "synthetic-runner"


def jcs(value) -> bytes:
    """RFC 8785 bytes: every value here is a string, a bool, null or a small integer, and every key is ASCII."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


def digest(text: str) -> str:
    return blake3(text.encode())


def write(path: Path, value) -> None:
    with open(path, "xb") as file:
        file.write(jcs(value))


def read(path: Path):
    return json.loads(path.read_bytes())


def slot(gate: str, collector: bool = False) -> dict:
    return {
        "registered_stage": digest(f"synthetic stage {gate}"), "gate": gate, "scope": f"synthetic {gate}",
        "milestone_spec": "M0", "treatment": "exit", "fallback": {"kind": "date_moves"}, "sub_rosters": [],
        "is_collector_output": collector, "expected_step_order": ["prepare", "run", "compare"],
        "expected_output_digests": {"answer": digest(f"answer of {gate}")},
        "output_mode": {"kind": "portable_exact_digest"},
    }


def roster(out: Path, public_key: str) -> None:
    write(out / "roster.json", {
        "verifier_principal": VERIFIER, "verifier_public_key_hex": public_key, "allowed_runner_hosts": [HOST],
        "build_cut_digest": digest("synthetic frozen cut"),
        "slots": [slot("GATE-CORE-01"), slot("GATE-CLAIM-01"), slot("GATE-LEDGER-01"), slot("GATE-VERIFY-01", True)],
    })


def signed(receipt: dict, key: Path) -> dict:
    """The receipt with an Ed25519 signature over its domain tag and its RFC 8785 bytes (ADR-SURF-04)."""
    tag = b"fquarry.verify.stage_receipt.sig.v1"
    with tempfile.NamedTemporaryFile() as message:
        message.write(len(tag).to_bytes(8, "big") + tag + jcs(receipt))
        message.flush()
        # PKCS#8 for an Ed25519 seed (RFC 8410) is a fixed head and the 32 bytes.
        pkcs8 = bytes.fromhex("302e020100300506032b657004220420" + key.read_text().strip())
        signature = subprocess.run(
            ["openssl", "pkeyutl", "-sign", "-rawin", "-keyform", "DER", "-inkey", "/dev/stdin", "-in", message.name],
            input=pkcs8, stdout=subprocess.PIPE, check=True).stdout
    return receipt | {"signature_hex": signature.hex()}


def receipts(out: Path, key: Path) -> None:
    base = read(out / "roster.json")
    cut = base["build_cut_digest"]
    exits = sorted((s for s in base["slots"] if not s["is_collector_output"]), key=lambda s: s["registered_stage"])
    [own] = [s for s in base["slots"] if s["is_collector_output"]]

    def body(stage: dict) -> dict:
        return {
            "receipt_id": f"receipt {stage['gate']}", "registered_stage": stage["registered_stage"],
            "sub_roster": None, "gate": stage["gate"], "scope": stage["scope"], "producer": "synthetic-producer",
            "verifier": VERIFIER, "build_cut_digest": cut, "runner_kind": "RchWorker", "runner_host": HOST,
            "status": "pass", "step_log_order": stage["expected_step_order"],
            "independence": [{"kind": "custody", "principal": VERIFIER, "storage": "a folder of the verifier"},
                             {"kind": "recomputation", "pinned_inputs": cut}],
            "output_digests": stage["expected_output_digests"], "observed_micro_units": None, "sealer_key_id": None,
            "sealed_attestation_digest": None, "narrow_fallback": None,
        }

    first, second, third = exits
    good = [signed(body(stage), key) for stage in exits]
    ids = [stage["registered_stage"] for stage in exits]
    other_cut = digest("another cut")
    changed = {
        "reordered-steps": {"step_log_order": ["run", "prepare", "compare"]},
        "duplicate-step": {"step_log_order": ["prepare", "run", "run", "compare"]},
        "wrong-cut": {"build_cut_digest": other_cut},
        "unregistered-runner": {"runner_host": "another-runner"},
        "substituted-principal": {"producer": VERIFIER},
    }
    says = {
        "omitted-stage": "omitted required exit stage", "reordered-steps": "step order",
        "duplicate-step": "duplicate step", "wrong-cut": "wrong-cut receipt",
        "unregistered-runner": "unregistered runner", "substituted-principal": "substituted principal",
        "one-receipt-two-stages": "duplicate receipt_id", "collector-own-stage": "collector's own",
    }
    # Only the second stage is spoilt, so the first and the third stay valid and only the second is to be reproduced.
    cases = {name: [good[0], signed(body(second) | change, key), good[2]] for name, change in changed.items()}
    cases["omitted-stage"] = [good[0], good[2]]
    expected = {name: {"first_failure_stage": ids[1], "stages_to_reproduce": [ids[1]],
                       "valid_unaffected_stages": [ids[0], ids[2]]} for name in cases}
    # The first receipt also lies in the place of the second: the second stage has none and must be named.
    cases["one-receipt-two-stages"] = [good[0], good[0], good[2]]
    expected["one-receipt-two-stages"] = {"stages_to_reproduce": [ids[0], ids[1]]}
    cases["collector-own-stage"] = [*good, signed(body(own), key)]
    expected["collector-own-stage"] = {"first_failure_stage": own["registered_stage"],
                                       "stages_to_reproduce": [own["registered_stage"]]}
    answers = {name: REFUSED | {"says": says[name]} | answer for name, answer in expected.items()}

    cases["collect"] = good
    answers["collect"] = {
        "schema": "fquarry.collection_receipt.v1", "milestone": "M0", "verifier_principal": VERIFIER,
        "build_cut_digest": cut, "collector_output_stage": own["registered_stage"], "bootstrap_checks": [],
        "roster_digest": blake3(jcs(["M0", own["registered_stage"], exits])), "signature_hex": "",
        "stage_records": [{
            "registered_stage": stage["registered_stage"], "gate": stage["gate"], "treatment": "exit",
            "build_cut_digest": cut, "outcome": {"kind": "passed", "receipt_ids": [f"receipt {stage['gate']}"],
                                                 "admitted_scope": stage["scope"]},
        } for stage in exits],
    }
    for name, given in cases.items():
        write(out / f"{name}.json", base | {"receipts": given})
    write(out / "expected.json", answers)


def assembly(out: Path) -> None:
    base = read(out / "roster.json")
    receipt = read(out / "collection.signed.json")
    stages = sorted(s["registered_stage"] for s in base["slots"])
    absent = digest("synthetic stage without a receipt")
    capabilities = {"milestone": "M0", "admitted_capabilities": [], "withheld_or_pending_capabilities": []}
    common = {
        "verifier_public_key_hex": base["verifier_public_key_hex"], "scope_gate_receipt_cut": base["build_cut_digest"],
        "scope_allowlist_digest": digest("synthetic allowlist"), "required_exit_stages": stages,
        "delivered_capabilities": capabilities, "collection_receipt": receipt,
    }
    write(out / "assemble.json", common)
    write(out / "unsigned-collection.json", common | {"collection_receipt": receipt | {"signature_hex": ""}})
    write(out / "missing-stage.json", common | {"required_exit_stages": [*stages, absent]})
    write(out / "expected-assembly.json", {
        "assemble": {
            "schema": "fquarry.milestone_receipt.v1", "milestone": "M0", "build_cut_digest": base["build_cut_digest"],
            "scope_allowlist_digest": common["scope_allowlist_digest"], "required_exit_stages": stages,
            "collection_receipt_digest": blake3(jcs(receipt)), "narrowed_stages": [],
            "delivered_capabilities": capabilities, "issues_stage_verdicts": False,
        },
        "unsigned-collection": REFUSED | {"says": "unsigned", "missing_exit_stages": []},
        "missing-stage": REFUSED | {"says": "missing 1 required exit stage", "missing_exit_stages": [absent]},
    })


if __name__ == "__main__":
    command, folder, *rest = sys.argv[1:]
    if command == "roster":
        roster(Path(folder), *rest)
    elif command == "receipts":
        receipts(Path(folder), Path(*rest))
    elif command == "assembly":
        assembly(Path(folder), *rest)
    else:
        sys.exit(2)
