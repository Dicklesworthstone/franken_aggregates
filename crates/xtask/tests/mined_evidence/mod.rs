//! Time evidence for one commitment, over a chain mined in the test (`mined_chain`). The forecast
//! tests of `fquarry-ledger` and `fquarry-cli` include both files by path.

use ed25519_dalek::{Signer, SigningKey};
use fquarry_wire::commitment_log::{
    CommitmentKind, CommitmentManifest, TIME_EVIDENCE_SCHEMA, TimeEvidence, commitment_entry,
};
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::{AnchorStep, TIME_ANCHOR_SCHEMA, TimeAnchorProof};

use crate::mined_chain::{mine_on, sha256};

/// A manifest that holds only `commitment`, signed by `signing_key`, under a chain whose median later
/// block time is `upper_bound_ns`. Block times are whole seconds.
pub fn mined_time_evidence(
    signing_key: &SigningKey,
    commitment: HexBytes<32>,
    upper_bound_ns: i128,
) -> TimeEvidence {
    let salt = HexBytes([0x42; 32]);
    let entry = commitment_entry(CommitmentKind::Forecast, &salt, &commitment);
    let manifest = CommitmentManifest::after(None, vec![entry]).unwrap();
    let subject = manifest.subject().unwrap();
    let median = u32::try_from(upper_bound_ns / 1_000_000_000).unwrap();
    let signature = signing_key.sign(&manifest.signing_preimage().unwrap());
    TimeEvidence {
        schema: TIME_EVIDENCE_SCHEMA.to_string(),
        manifest,
        manifest_signature: HexBytes(signature.to_bytes()),
        salt,
        proof: TimeAnchorProof {
            schema: TIME_ANCHOR_SCHEMA.to_string(),
            subject,
            steps: vec![AnchorStep::Sha256],
            headers: mine_on(sha256(&subject.0), median),
        },
    }
}
