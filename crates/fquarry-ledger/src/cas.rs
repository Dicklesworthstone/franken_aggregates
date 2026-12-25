//! Context checks precede storage and are repeated on every persisted read.

use std::collections::BTreeSet;
use std::path::Path;

use fquarry_core::ids::EvidenceCutId;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, canonicalize_jcs};
use fquarry_wire::exact::ExactU128;
use fquarry_wire::exchange::{
    BodyEncoding, EXCHANGE_SCHEMA_V1, ExchangeManifest, ExpectedParent, decode_exchange_manifest,
};

use crate::CasError;
use crate::backend::{Listing, LocalFs};
use crate::fault::{BoundaryFaultHook, InstallBoundaries};

/// Both encoded bytes and the structure of canonical JSON are explicitly bounded.
#[derive(Clone, Copy, Debug)]
pub struct StoreLimits {
    pub body: DecodeBudget,
    pub manifest: DecodeBudget,
}

impl Default for StoreLimits {
    fn default() -> Self {
        Self {
            body: DecodeBudget::new(8 * 1024 * 1024, 16 * 1024 * 1024, 32, 16_384),
            manifest: DecodeBudget::new(64 * 1024, 64 * 1024, 8, 32),
        }
    }
}

impl StoreLimits {
    fn validate(self) -> Result<(), CasError> {
        for budget in [self.body, self.manifest] {
            if budget.max_encoded_bytes == 0
                || budget.max_encoded_bytes == usize::MAX
                || u64::try_from(budget.max_encoded_bytes).is_err()
                || budget.max_encoded_bytes as u128 >= u64::MAX as u128
                || budget.max_decoded_bytes == 0
                || budget.max_nesting == 0
                || budget.max_keys == 0
            {
                return Err(CasError::InvalidConfiguration(
                    "invalid artifact decode budget",
                ));
            }
        }
        Ok(())
    }
}

/// Independently supplied consumer bindings, never inferred from a loaded manifest.
///
/// Construct this from the admitted operation, cut and access decision. Equality
/// with these references does not authenticate a producer or validate a grant.
#[derive(Clone, Debug)]
pub struct ExchangeExpectation {
    template: ExchangeManifest,
}

impl ExchangeExpectation {
    pub fn new(
        purpose: impl Into<String>,
        cut: &EvidenceCutId,
        parent: ExpectedParent,
        producer: impl Into<String>,
        source_access: impl Into<String>,
        body_encoding: BodyEncoding,
    ) -> Result<Self, CasError> {
        let template = ExchangeManifest {
            schema: EXCHANGE_SCHEMA_V1.to_owned(),
            bytes: ExactU128(0),
            body: digest(b"")?,
            purpose: purpose.into(),
            cut: cut.as_str().to_owned(),
            parent,
            producer: producer.into(),
            source_access: source_access.into(),
            body_encoding,
        };
        template.validate()?;
        Ok(Self { template })
    }

    /// Describe these exact bytes. The store checks the body's declared encoding.
    pub fn manifest_for(&self, body: &[u8]) -> Result<ExchangeManifest, CasError> {
        let length = u64::try_from(body.len())
            .map_err(|_| CasError::BudgetExceeded("body byte count exceeds u64"))?;
        let mut manifest = self.template.clone();
        manifest.bytes = ExactU128(length as u128);
        manifest.body = digest(body)?;
        Ok(manifest)
    }

    fn check(&self, manifest: &ExchangeManifest) -> Result<(), CasError> {
        manifest.validate()?;
        let expected = &self.template;
        for (field, matches) in [
            ("schema", manifest.schema == expected.schema),
            ("purpose", manifest.purpose == expected.purpose),
            ("cut", manifest.cut == expected.cut),
            ("parent", manifest.parent == expected.parent),
            ("producer", manifest.producer == expected.producer),
            (
                "source_access",
                manifest.source_access == expected.source_access,
            ),
            (
                "body_encoding",
                manifest.body_encoding == expected.body_encoding,
            ),
        ] {
            if !matches {
                return Err(CasError::ContextMismatch(field));
            }
        }
        Ok(())
    }
}

/// Internal manifest address; carrying this value does not authorize disclosure.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExchangeRef(WireDigest);

impl ExchangeRef {
    pub fn from_digest(digest: WireDigest) -> Self {
        Self(digest)
    }

    pub fn digest(&self) -> &WireDigest {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedExchange {
    pub manifest: ExchangeManifest,
    pub body: Vec<u8>,
}

/// A private local store with immutable no-clobber object names and bounded reads.
#[derive(Clone, Debug)]
pub struct CasStore {
    backend: LocalFs,
    limits: StoreLimits,
}

impl CasStore {
    /// Inspect a previously initialized store without creating directories or
    /// syncing storage. A missing namespace remains an error, never a repair.
    pub fn open_existing(root: impl AsRef<Path>, limits: StoreLimits) -> Result<Self, CasError> {
        limits.validate()?;
        Ok(Self {
            backend: LocalFs::open_existing(root.as_ref())?,
            limits,
        })
    }

    /// Create or reopen a dedicated store. Its parent directory must already exist.
    ///
    /// The caller controls this directory and its ancestors. Concurrent puts from
    /// this implementation are supported; hostile filesystem mutation is not an
    /// admitted storage profile. Symlink and non-regular leaf entries are refused.
    pub fn open(root: impl AsRef<Path>, limits: StoreLimits) -> Result<Self, CasError> {
        limits.validate()?;
        Ok(Self {
            backend: LocalFs::open(root.as_ref())?,
            limits,
        })
    }

    /// Persist exact bytes, then their canonical context-bound manifest.
    ///
    /// Repeating this put returns the same reference after re-verifying and syncing
    /// existing objects. A failed put can leave complete unreferenced files, including
    /// a manifest whose final namespace barrier failed; it is safe to retry exactly.
    pub fn put_exchange(
        &self,
        body: &[u8],
        manifest: &ExchangeManifest,
        expected: &ExchangeExpectation,
    ) -> Result<ExchangeRef, CasError> {
        expected.check(manifest)?;
        self.check_body(body, manifest)?;
        let canonical = manifest.to_canonical_jcs_bytes(self.limits.manifest)?;
        let reference = ExchangeRef(digest(&canonical)?);
        if self.backend.has_manifest(reference.digest())? {
            // An existing manifest must still resolve completely. Exact retry is
            // not an implicit repair route for missing or corrupt stored evidence.
            self.get_exchange(&reference, expected)?;
        }
        self.backend
            .publish_body(&manifest.body, body, self.limits.body.max_encoded_bytes)?;
        self.backend.publish_manifest(
            reference.digest(),
            &canonical,
            self.limits.manifest.max_encoded_bytes,
        )?;
        Ok(reference)
    }

    /// Re-read and verify both persisted files; no caller can bypass context checks.
    pub fn get_exchange(
        &self,
        reference: &ExchangeRef,
        expected: &ExchangeExpectation,
    ) -> Result<LoadedExchange, CasError> {
        let canonical = self
            .backend
            .read_manifest(reference.digest(), self.limits.manifest.max_encoded_bytes)?;
        if digest(&canonical)? != *reference.digest() {
            return Err(CasError::Integrity("manifest digest mismatch"));
        }
        let manifest = decode_exchange_manifest(&canonical, self.limits.manifest)?;
        expected.check(&manifest)?;
        if manifest.bytes.value() > self.limits.body.max_encoded_bytes as u128 {
            return Err(CasError::BudgetExceeded(
                "declared body size exceeds the read budget",
            ));
        }
        // The manifest's declared length, already within the budget, bounds the read. A
        // stored object longer than that is corrupt: an integrity refusal (232), whatever
        // body budget this reader runs under, never a budget refusal (236).
        let declared = usize::try_from(manifest.bytes.value())
            .map_err(|_| CasError::BudgetExceeded("declared body size exceeds the read budget"))?;
        let body = match self.backend.read_body(&manifest.body, declared) {
            Err(CasError::BudgetExceeded(_)) => {
                return Err(CasError::Integrity(
                    "stored body is longer than its manifest declares",
                ));
            }
            read => read?,
        };
        self.check_body(&body, &manifest)?;
        Ok(LoadedExchange { manifest, body })
    }

    /// Journal records carry their own verified schema and context. Keep this raw
    /// seam crate-private so exchange callers cannot bypass their expectations.
    pub(crate) fn put_journal_object(&self, bytes: &[u8]) -> Result<WireDigest, CasError> {
        let reference = digest(bytes)?;
        self.backend
            .publish_body(&reference, bytes, self.limits.body.max_encoded_bytes)?;
        Ok(reference)
    }

    pub(crate) fn put_journal_object_with_fault(
        &self,
        bytes: &[u8],
        boundaries: InstallBoundaries,
        fault: Option<&BoundaryFaultHook>,
    ) -> Result<WireDigest, CasError> {
        let reference = digest(bytes)?;
        self.backend.publish_body_with_fault(
            &reference,
            bytes,
            self.limits.body.max_encoded_bytes,
            boundaries,
            fault,
        )?;
        Ok(reference)
    }

    pub(crate) fn has_journal_object(&self, reference: &WireDigest) -> Result<bool, CasError> {
        self.backend.has_body(reference)
    }

    pub(crate) fn read_journal_object(
        &self,
        reference: &WireDigest,
        max_bytes: usize,
    ) -> Result<Vec<u8>, CasError> {
        let bytes = self
            .backend
            .read_body(reference, max_bytes.min(self.limits.body.max_encoded_bytes))?;
        if digest(&bytes)? != *reference {
            return Err(CasError::Integrity("journal object digest mismatch"));
        }
        Ok(bytes)
    }

    /// What a cell may remove: every object but the named ones, and what interrupted puts have left. A
    /// store that also holds exchanges is refused, because nothing here names their bodies.
    pub(crate) fn unreferenced(
        &self,
        referenced: &BTreeSet<WireDigest>,
    ) -> Result<Listing, CasError> {
        if self.backend.holds_manifests()? {
            return Err(CasError::InvalidConfiguration(
                "a store that holds exchanges cannot be collected",
            ));
        }
        let mut found = self.backend.list_bodies()?;
        found.objects.retain(|own, _| !referenced.contains(own));
        Ok(found)
    }

    pub(crate) fn remove(&self, listed: &Listing) -> Result<(), CasError> {
        self.backend.remove_bodies(listed)
    }

    fn check_body(&self, body: &[u8], manifest: &ExchangeManifest) -> Result<(), CasError> {
        if body.len() > self.limits.body.max_encoded_bytes {
            return Err(CasError::BudgetExceeded(
                "body exceeds the encoded byte budget",
            ));
        }
        if body.len() as u128 != manifest.bytes.value() {
            return Err(CasError::Integrity("body byte count differs from manifest"));
        }
        if digest(body)? != manifest.body {
            return Err(CasError::Integrity("body digest differs from manifest"));
        }
        if manifest.body_encoding == BodyEncoding::CanonicalJson
            && canonicalize_jcs(body, self.limits.body)? != body
        {
            return Err(CasError::Integrity("body is not canonical JCS"));
        }
        Ok(())
    }
}

fn digest(bytes: &[u8]) -> Result<WireDigest, CasError> {
    Ok(WireDigest::parse_hex(
        blake3::hash(bytes).to_hex().as_str(),
    )?)
}
