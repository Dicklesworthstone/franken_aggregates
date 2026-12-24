#!/usr/bin/env python3
"""A synthetic milestone of three exit stages and an optional one for tests/e2e/bd-068.01.sh, made without product code.

    python3 -I synthetic_milestone.py roster DIR            the frozen tree, its build manifest and the trust root
    python3 -I synthetic_milestone.py receipts DIR KEY_FILE three signed receipts, one input per case, and what the
                                                            collector must answer to each; the steps of both drivers
    python3 -I synthetic_milestone.py assembly DIR KEY_FILE the inputs of the assembly, from the signed receipt

The receipts are signed by OpenSSL, so the verifier meets signatures that its own library did not make. The expected
answers follow from the tree and from plan §41.2 and §45.1; nothing here reads an answer of the verifier.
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
VERIFIER, PRODUCER, HOST = "synthetic-verifier", "synthetic-producer", "synthetic-runner"
STEPS = ["prepare", "run", "compare"]
# The rows of the milestone: three exits, a capability that never gets a receipt, and the collector's own exit, which
# its input may not hold (§41.2).
ROWS = {"GATE-CORE-01": "BD-901", "GATE-CLAIM-01": "BD-902", "GATE-LEDGER-01": "BD-903", "GATE-GEO-04": "BD-904",
        "GATE-VERIFY-01": "BD-068"}
OPTIONAL = "GATE-GEO-04"
# A bead with a smoke log and no receipt: its registered steps, each with the exit code that it must have.
LOGGED, LOG_STEPS = "BD-905", [["build", 0], ["refused", 8]]


def jcs(value) -> bytes:
    """RFC 8785 bytes: every value here is a string, a bool, null or a small integer, and every key is ASCII."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


def digest(text: str) -> str:
    return blake3(text.encode())


def tagged(domain: str, value) -> bytes:
    """The bytes that a digest or signature with a domain tag covers (ADR-SURF-04)."""
    return len(domain).to_bytes(8, "big") + domain.encode() + jcs(value)


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "xb") as file:
        file.write(value if isinstance(value, bytes) else jcs(value))


def read(path: Path):
    return json.loads(path.read_bytes())


def registration(gate: str, bead: str) -> dict:
    """What a committed stage file registers: everything but the runner (§40.5)."""
    return {
        "gate": gate, "scope": f"synthetic {gate}", "determinism_class": "BitwisePortable",
        "operating_characteristic": {"Deterministic": {
            "expected_roster": digest(f"roster of {gate}"), "mutated_controls": digest(f"controls of {gate}")}},
        "expected_roster": {
            "schema": "fquarry.step_roster.v1", "roster_id": f"{bead.lower()}.synthetic.v1",
            "steps": [{"step": step, "world": "Replay", "required_detail_fields": []} for step in STEPS]},
        "expected_steps": [{"step": step, "expected_cut": "cut.synthetic", "expected_world": "Replay",
                            "expected_exit_code": 0} for step in STEPS],
        "terminal_position": str(len(STEPS)), "comparison_rule": {"kind": "exact_digest"}, "allowed_args": [],
        "allowed_oracles": [], "allowed_observations": [], "registered_entrypoint": {"kind": "builtin_toy_gate_v1"},
        "expected_outputs": [{"name": "answer", "digest": digest(f"answer of {gate}")}], "require_custody": True,
        "require_recomputation": True, "require_implementation": False, "require_empirical_measurement": False,
        "max_support_level": "local_deterministic_control",
    }


def slot(gate: str, bead: str, stage: dict) -> dict:
    """The row as the frozen roster holds it, with the one stage that the trust root registers for it."""
    return {
        "stage_key": digest(f"synthetic row {gate}"), "gate": gate, "milestone_spec": "M0",
        "treatment": "capability" if gate == OPTIONAL else "exit",
        "fallback": {"kind": "withhold_capability" if gate == OPTIONAL else "date_moves"}, "unregistered": [],
        "is_collector_output": gate == "GATE-VERIFY-01",
        "stages": [{
            "registered_stage": stage["registered_stage"], "bead": bead, "scope": stage["scope"],
            "runner_hosts": [HOST], "require_implementation": False, "require_empirical_measurement": False,
            "expected_step_order": STEPS, "output_mode": {"kind": "portable_exact_digest"},
            "expected_output_digests": {each["name"]: each["digest"] for each in stage["expected_outputs"]},
        }],
    }


def roster(out: Path) -> None:
    toolchain = {"channel": "1.100.0", "digest": digest("synthetic toolchain")}
    runner = {"kind": "RchWorker", "host": HOST, "toolchain": toolchain}
    files, stages, slots, designs = {}, [], [], ""
    for gate, bead in ROWS.items():
        stage, path = registration(gate, bead), f"stages/{gate.lower()}/stage.json"
        files[path] = jcs({"schema": "fquarry.stage_file.v1", "input_provenance": {}, "registration": stage})
        stage |= {"allowed_runner_hosts": [HOST], "allowed_runner_kinds": ["RchWorker"],
                  "runner_digest": blake3(jcs(runner))}
        stages.append(stage | {"registered_stage": blake3(jcs(stage))})
        slots.append(slot(gate, bead, stages[-1]))
        designs += "[[stages]]\n" + "".join(f'{key} = "{value}"\n' for key, value in {
            "stage_key": slots[-1]["stage_key"], "milestone": "M0", "gate": gate,
            "treatment": slots[-1]["treatment"], "wp": "WP-06", "bead": bead,
            "fallback": "withhold the capability" if gate == OPTIONAL else "date moves", "kind": "deterministic",
            "expected_roster": path, "mutated_controls": "none"}.items())
    files["registries/stage_designs.toml"] = designs.encode()
    files["registries/scope.toml"] = "".join([
        'milestone = "M0"\n', "required_exit_stages = [\n",
        *(f'    "{each["stage_key"]}", # {each["gate"]}\n' for each in slots if each["treatment"] == "exit"),
        "]\n"]).encode()
    files["registries/bootstrap_logs.json"] = jcs({
        "schema": "fquarry.bootstrap_logs.v1", "milestones": {"M0": [{"bead_id": LOGGED, "steps": LOG_STEPS}]}})
    for path, content in files.items():
        write(out / "tree" / path, content)

    tree = [{"path": path, "digest": blake3(files[path])} for path in sorted(files)]
    manifest = {
        "source_tree": blake3(tagged("fquarry.clean_build.source_tree.v1", tree)), "generated_sources": [],
        "allowlisted_env": [], "build_scripts_and_proc_macros": [], "toolchain": toolchain,
        "lock_checksums": digest("synthetic lock"), "feature_union": digest("synthetic features"),
        "runner": runner | {"clean_input_manifest": None},
    }
    write(out / "manifest.json", manifest)
    write(out / "trust.json", {
        "schema": "fquarry.trust_root.v1", "trust_root_id": "synthetic-milestone", "verifier_principal": VERIFIER,
        "external_provenance": None, "trusted_principals": [], "trusted_witness_keys": [], "stages": stages,
    })
    # What the two later commands go by; the verifier never sees this file.
    slots.sort(key=lambda each: each["stage_key"])
    write(out / "roster.json", {"build_cut_digest": blake3(jcs(manifest)), "slots": slots,
                                "scope_digest": blake3(files["registries/scope.toml"])})


def signed(receipt: dict, domain: str, key: Path) -> dict:
    """The receipt with an Ed25519 signature over everything else in it."""
    body = {name: value for name, value in receipt.items() if name != "signature_hex"}
    with tempfile.NamedTemporaryFile() as message:
        message.write(tagged(domain, body))
        message.flush()
        # PKCS#8 for an Ed25519 seed (RFC 8410) is a fixed head and the 32 bytes.
        pkcs8 = bytes.fromhex("302e020100300506032b657004220420" + key.read_text().strip())
        signature = subprocess.run(
            ["openssl", "pkeyutl", "-sign", "-rawin", "-keyform", "DER", "-inkey", "/dev/stdin", "-in", message.name],
            input=pkcs8, stdout=subprocess.PIPE, check=True).stdout
    return body | {"signature_hex": signature.hex()}


def receipts(out: Path, key: Path) -> None:
    frozen = read(out / "roster.json")
    cut = frozen["build_cut_digest"]
    rows = [each for each in frozen["slots"] if not each["is_collector_output"]]
    exits = [each for each in rows if each["treatment"] == "exit"]
    [optional] = [each for each in rows if each["treatment"] != "exit"]
    [own] = [each for each in frozen["slots"] if each["is_collector_output"]]

    def receipt(row: dict, **change) -> dict:
        [stage] = row["stages"]
        return signed({
            "schema": "fquarry.stage_receipt.v1", "receipt_id": f"receipt {row['gate']}",
            "registered_stage": stage["registered_stage"], "gate": row["gate"], "scope": stage["scope"],
            "producer": PRODUCER, "verifier": VERIFIER, "build_cut_digest": cut, "runner_kind": "RchWorker",
            "runner_host": HOST, "status": "pass", "step_log_order": STEPS,
            "independence": [{"kind": "custody", "principal": PRODUCER, "storage": "a folder of the producer"},
                             {"kind": "recomputation", "pinned_inputs": digest(f"inputs of {row['gate']}")}],
            "output_digests": stage["expected_output_digests"], "observed_micro_units": None, "sealer_key_id": None,
            "sealed_attestation_digest": None, "narrow_fallback": None,
        } | change, "fquarry.verify.stage_receipt.sig.v1", key)

    good = [receipt(row) for row in exits]
    ids = [each["registered_stage"] for each in good]
    changed = {
        "reordered-steps": {"step_log_order": ["run", "prepare", "compare"]},
        "duplicate-step": {"step_log_order": ["prepare", "run", "run", "compare"]},
        "wrong-cut": {"build_cut_digest": digest("another cut")},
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
    cases = {name: [good[0], receipt(exits[1], **change), good[2]] for name, change in changed.items()}
    cases["omitted-stage"] = [good[0], good[2]]
    expected = {name: {"first_failure_stage": ids[1], "stages_to_reproduce": [ids[1]],
                       "valid_unaffected_stages": [ids[0], ids[2]]} for name in cases}
    # The first receipt also lies in the place of the second: the second stage has none and must be named.
    cases["one-receipt-two-stages"] = [good[0], good[0], good[2]]
    expected["one-receipt-two-stages"] = {"stages_to_reproduce": [ids[0], ids[1]]}
    own_receipt = receipt(own)
    cases["collector-own-stage"] = [*good, own_receipt]
    expected["collector-own-stage"] = {"first_failure_stage": own_receipt["registered_stage"],
                                       "stages_to_reproduce": [own_receipt["registered_stage"]]}
    answers = {name: REFUSED | {"says": says[name]} | answer for name, answer in expected.items()}

    log = "".join(json.dumps({
        "run_id": "synthetic", "step": step, "world": "Replay", "command": step, "argv_digest": digest(step),
        "exit_code": exit_code, "duration_ms": 1, "output_digests": {}}) + "\n" for step, exit_code in LOG_STEPS)
    cases["collect"] = good
    answers["collect"] = signed({
        "schema": "fquarry.collection_receipt.v1", "milestone": "M0", "verifier_principal": VERIFIER,
        "build_cut_digest": cut, "collector_output_stage": own["stage_key"],
        "bootstrap_checks": [{"bead_id": LOGGED, "log_digest": digest(log), "step_count": len(LOG_STEPS),
                              "credit_granted": False}],
        "roster_digest": blake3(jcs(["M0", own["stage_key"], [own_receipt["registered_stage"]], rows])),
        "stage_records": [{
            "stage_key": row["stage_key"], "gate": row["gate"], "treatment": row["treatment"],
            "build_cut_digest": cut,
            "outcome": {"kind": "not_yet_evaluated_at_cut"} if row is optional else {
                "kind": "passed", "receipt_ids": [f"receipt {row['gate']}"],
                "admitted_scopes": [f"synthetic {row['gate']}"]},
        } for row in rows],
    }, "fquarry.verify.collection_receipt.sig.v1", key)
    for name, given in cases.items():
        write(out / f"{name}.json", {"receipts": given, "bootstrap_logs": {LOGGED: log}})
    write(out / "expected.json", answers)

    # The steps that BD-068 and BD-025 register, each with its case: the key of a row, or else the step's own name.
    def named(row: dict) -> list:
        return [f"{row['gate']}.{row['stage_key'][:12]}", row["stage_key"]]

    def itself(*names: str) -> list:
        return [[name, name] for name in names]

    write(out / "expected-steps.json", {
        "collect": [*itself("record-cut", "freeze-roster", "check-bootstrap-logs"), *map(named, [*exits, optional]),
                    *itself("collection", "sign-collection-receipt")],
        "assemble": [*itself("record-cut"), ["check-collection-receipt", own["stage_key"]], *map(named, exits),
                     *itself("delivered-capabilities", "milestone", "sign-milestone-receipt")],
    })


def assembly(out: Path, key: Path) -> None:
    frozen = read(out / "roster.json")
    receipt = read(out / "runs/collect/collection.signed.json")
    statement = {"milestone": "M0"} | {topic: f"synthetic: {topic}" for topic in [
        "person_can", "agent_can", "decision_coverage", "unresolved_inputs", "runtime_and_inference_cost",
        "guarantee_earned", "acceptance_receipts", "against_target"]}
    # The verifier signed this one too, but it says nothing about the second exit.
    missing = [each["stage_key"] for each in receipt["stage_records"] if each["treatment"] == "exit"][1]
    short = receipt | {"stage_records": [each for each in receipt["stage_records"] if each["stage_key"] != missing]}
    short = signed(short, "fquarry.verify.collection_receipt.sig.v1", key)
    for name, given in {"assemble": receipt, "unsigned-collection": receipt | {"signature_hex": ""},
                        "missing-stage": short}.items():
        write(out / f"{name}.json", {"collection_receipt": given, "statement": statement})
    write(out / "expected-assembly.json", {
        "assemble": signed({
            "schema": "fquarry.milestone_receipt.v1", "milestone": "M0", "narrowed_stages": [],
            "build_cut_digest": frozen["build_cut_digest"], "scope_allowlist_digest": frozen["scope_digest"],
            "required_exit_stages": [each["stage_key"] for each in frozen["slots"] if each["treatment"] == "exit"],
            "collection_receipt_digest": blake3(jcs(receipt)), "issues_stage_verdicts": False,
            "delivered_capabilities": {
                "statement": statement, "admitted_capabilities": [],
                "withheld_or_pending_capabilities": [f"{OPTIONAL}: not yet evaluated at this cut"]},
        }, "fquarry.verify.milestone_receipt.sig.v1", key),
        "unsigned-collection": REFUSED | {"says": "unsigned", "missing_exit_stages": []},
        "missing-stage": REFUSED | {"says": "missing 1 required exit stage", "missing_exit_stages": [missing]},
    })


if __name__ == "__main__":
    command, folder, *rest = sys.argv[1:]
    commands = {"roster": roster, "receipts": receipts, "assembly": assembly}
    if command not in commands:
        sys.exit(2)
    commands[command](Path(folder), *map(Path, rest))
