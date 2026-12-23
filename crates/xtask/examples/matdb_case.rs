#![forbid(unsafe_code)]
//! GATE-MATDB-01 on the pinned `matdb-pack` (BD-021.08), for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `--pins` is the folder that `tests/e2e/lib/build_pin.sh` filled with FrankenSim's `xtask`, and
//! `xtask::external_case` describes the other options. The program checks that it is the registered build of the pin,
//! compiles the sources in `gate-matdb-01/` twice, and reads the packs with `fquarry_verify::known_answers::matdb`. The
//! cases:
//! - `material-pack`, `constitutive-pack`: MATDB-01, equal bytes from both runs and the predicted identities;
//! - `readback`, `two-programs`, `source-bundle`: every number against its original record, MATDB-02, and the manifest;
//! - `neg-…`: MATDB-N1 to N5, MATDB-I1 and the mutated controls, with one thing changed each.

mod pins;

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Duration;

use fquarry_runtime::intake::ExecutionControl;
use fquarry_verify::known_answers::matdb::{
    AggdbBundleManifest, AggdbReadReceipt, Answer, BundleParts, Catalogue, ConstitutiveRecord,
    Evidence, IndexEntry, MaterialPack, MaterialRecords, ModelPack, Refusal, Rule, Selector,
    SelectorIndex, classify,
};
use fquarry_verify::oracles::pin_build::ConformanceEligibility;
use fquarry_verify::plan_evidence::SourcePin;
use pins::{Pins, ended, once, read};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-matdb-01";
const MATERIAL: [&str; 2] = ["material/manifest.tsv", "material/properties.tsv"];
const CONSTITUTIVE: [&str; 2] = ["constitutive/manifest.tsv", "constitutive/constitutive.tsv"];
const TIER: &str = "T2OpenAttribution";

fn why(refusal: Refusal) -> String {
    format!("{}: {}", refusal.rule.code(), refusal.why)
}

fn sorted(entries: impl Iterator<Item = String>) -> String {
    let mut entries: Vec<_> = entries.collect();
    entries.sort();
    entries.join(" ")
}

/// The same catalogue with other index entries.
fn indexed(catalogue: &Catalogue, entries: Vec<IndexEntry>) -> Result<Catalogue, Refusal> {
    Ok(Catalogue {
        index: SelectorIndex::new(entries)?,
        ..catalogue.clone()
    })
}

/// One run of the compiler: its decisions, and the pack if it wrote one.
struct Compiled {
    decisions: Vec<Value>,
    pack: Option<Vec<u8>>,
}

impl Compiled {
    fn reasons(&self, verdict: &str) -> Vec<&str> {
        self.decisions
            .iter()
            .filter(|decision| decision["verdict"] == verdict)
            .filter_map(|decision| decision["reason_code"].as_str())
            .collect()
    }

    /// The pack and the identity that the compiler prints for it.
    fn published(&self) -> Result<(&[u8], &str), String> {
        let hash = self
            .decisions
            .iter()
            .find(|decision| decision["reason_code"] == "published_new_verified_artifact")
            .and_then(|decision| decision["pack_hash"].as_str());
        match (&self.pack, hash) {
            (Some(pack), Some(hash)) if self.reasons("refuse").is_empty() => Ok((pack, hash)),
            _ => Err(format!(
                "matdb-pack published nothing: {:?}",
                self.decisions
            )),
        }
    }
}

struct Built {
    sources: BTreeMap<String, Vec<u8>>,
    licence: Vec<u8>,
    pin: SourcePin,
    /// The first run for each pack, and whether the second gave the same.
    material: (Compiled, bool),
    constitutive: (Compiled, bool),
    catalogue: Catalogue,
    models: ModelPack,
    law: ConstitutiveRecord,
}

struct Battery {
    pins: Pins,
    built: OnceCell<Built>,
}

impl Battery {
    fn given(&self, name: &str) -> Result<Vec<u8>, String> {
        read(&self.pins.tree.join(GIVEN).join(name))
    }

    fn records<T: DeserializeOwned>(&self, name: &str) -> Result<T, String> {
        serde_json::from_slice(&self.given(name)?).map_err(|e| format!("{name}: {e}"))
    }

    /// Compile a manifest and its source in a folder of their own.
    fn compile(&self, [manifest, source]: [(&str, &[u8]); 2]) -> Result<Compiled, String> {
        let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
        for (name, bytes) in [manifest, source] {
            let name = name.rsplit('/').next().unwrap_or(name);
            std::fs::write(scratch.path().join(name), bytes).map_err(|e| e.to_string())?;
        }
        let pack = scratch.path().join("out.pack");
        let manifest = scratch.path().join("manifest.tsv");
        let (Some(input), Some(output)) = (manifest.to_str(), pack.to_str()) else {
            return Err("a path is not UTF-8".into());
        };
        let argv = ["matdb-pack", "--manifest", input, "--out", output];
        let control = ExecutionControl::new(Duration::from_secs(10));
        let (exit_code, stdout) = self
            .pins
            .start("frankensim", &argv, scratch.path(), &control)
            .map_err(|e| e.to_string())
            .and_then(ended)
            .map_err(|what| format!("matdb-pack: {what}"))?;
        let decisions: Vec<Value> = String::from_utf8_lossy(&stdout)
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .map_err(|e| format!("matdb-pack printed something else than decisions: {e}"))?;
        let compiled = Compiled {
            decisions,
            pack: std::fs::read(&pack).ok(),
        };
        // It writes a pack exactly when it ends with 0.
        if (exit_code == 0) == compiled.pack.is_some() {
            Ok(compiled)
        } else {
            Err(format!("matdb-pack ended with {exit_code}"))
        }
    }

    /// Two runs on unchanged sources.
    fn twice(
        &self,
        sources: &BTreeMap<String, Vec<u8>>,
        names: [&str; 2],
    ) -> Result<(Compiled, bool), String> {
        let files = names.map(|name| (name, sources[name].as_slice()));
        let (first, second) = (self.compile(files)?, self.compile(files)?);
        let same = first.published()? == second.published()?;
        Ok((first, same))
    }

    fn built(&self) -> Result<&Built, String> {
        once(&self.built, || {
            let record = self.pins.record("frankensim")?;
            let program = self.pins.program("frankensim")?;
            let outcome = self.pins.eligibility("frankensim", &record, program)?;
            if !matches!(outcome, ConformanceEligibility::Eligible { .. }) {
                return Err(format!("not the registered FrankenSim build: {outcome:?}"));
            }
            let sources: BTreeMap<_, _> = [MATERIAL, CONSTITUTIVE]
                .into_iter()
                .flatten()
                .map(|name| Ok((name.to_owned(), self.given(name)?)))
                .collect::<Result<_, String>>()?;
            let material = self.twice(&sources, MATERIAL)?;
            let constitutive = self.twice(&sources, CONSTITUTIVE)?;
            let (pack, hash) = material.0.published()?;
            let pack = MaterialPack::read(hash, pack).map_err(why)?;
            let records: MaterialRecords = self.records("material_records.json")?;
            let catalogue = Catalogue::open(pack, records).map_err(why)?;
            let (pack, hash) = constitutive.0.published()?;
            let models = ModelPack::read(hash, pack).map_err(why)?;
            Ok(Built {
                licence: read(&self.pins.tree.join("LICENSE"))?,
                pin: record.source_pin(),
                law: self.records("constitutive_records.json")?,
                sources,
                material,
                constitutive,
                catalogue,
                models,
            })
        })
    }

    fn parts<'a>(&'a self, built: &'a Built) -> Result<BundleParts<'a>, String> {
        Ok(BundleParts {
            sources: &built.sources,
            licence: &built.licence,
            licence_tier: TIER,
            catalogue: &built.catalogue,
            constitutive: &built.models,
            law: &built.law,
            compiler_pin: &built.pin,
            compiler_binary: &self.pins.program("frankensim")?.sha256,
        })
    }

    /// Every number of both packs, read through the bundle, and the manifest with the digest of the receipts.
    fn read_all(
        &self,
    ) -> Result<(Vec<Answer>, Vec<AggdbReadReceipt>, AggdbBundleManifest), String> {
        let built = self.built()?;
        let parts = self.parts(built)?;
        let bundle = AggdbBundleManifest::new(&parts, &[])
            .map_err(why)?
            .contents();
        let mut answers = Vec::new();
        for record in &built.catalogue.given.records {
            if record.claim.is_some() {
                let answer = built.catalogue.read(&record.selector(), &bundle);
                answers.push(answer.map_err(why)?);
            }
        }
        answers.push(built.law.read(&built.models, &bundle).map_err(why)?);
        let receipts: Vec<_> = answers
            .iter()
            .map(|answer| answer.receipt.clone())
            .collect();
        let manifest = AggdbBundleManifest::new(&parts, &receipts).map_err(why)?;
        Ok((answers, receipts, manifest))
    }

    fn finding(
        &self,
        refusal: Option<&Refusal>,
        found: impl Into<String>,
        holds: bool,
        note: Value,
        decisions: &[Value],
    ) -> Result<Finding, String> {
        let record = self.pins.record("frankensim")?;
        Ok(Finding {
            exit_code: refusal.map_or(0, |refusal| refusal.rule.exit().into()),
            refusal_code: refusal.map(|refusal| refusal.rule.code().into()),
            found: found.into(),
            holds,
            report: json!({
                "frankensim_commit": record.source_pin().commit_or_version,
                "compiler_sha256": self.pins.program("frankensim")?.sha256,
                "synthetic": true,
                "decisions": decisions,
                "refusal": refusal.map(|refusal| &refusal.why),
                "note": note,
            }),
        })
    }

    /// A pack: its identity, the identities of its records, and equal bytes from both runs.
    fn pack(&self, material: bool) -> Result<Finding, String> {
        let built = self.built()?;
        let ((compiled, same), found) = if material {
            let pack = &built.catalogue.pack;
            let claims = sorted(
                built
                    .catalogue
                    .index
                    .entries()
                    .iter()
                    .map(|entry| entry.claim.to_string()),
            );
            let head = &pack.head;
            (
                &built.material,
                format!("FSMATPK v{} {}, claims {claims}", head.schema, head.digest),
            )
        } else {
            let head = &built.models.head;
            let models = sorted(
                built
                    .models
                    .models
                    .iter()
                    .map(|model| fquarry_wire::hex::encode_hex(&model.id)),
            );
            (
                &built.constitutive,
                format!("FSMODPK v{} {}, model {models}", head.schema, head.digest),
            )
        };
        self.finding(
            None,
            found,
            *same,
            json!({ "runs": 2 }),
            &compiled.decisions,
        )
    }

    fn readback(&self) -> Result<Finding, String> {
        let (answers, receipts, _) = self.read_all()?;
        let shown: Vec<_> = answers
            .iter()
            .map(|answer| {
                format!(
                    "{} {} = {:016x}",
                    answer.reported,
                    answer.unit,
                    answer.value.to_bits()
                )
            })
            .collect();
        let estimated = answers
            .iter()
            .all(|answer| answer.evidence == Evidence::Estimated);
        let ceiling = if estimated {
            "Estimated"
        } else {
            "more than Estimated"
        };
        let found = format!("{}; {ceiling}", shown.join(", "));
        self.finding(None, found, true, json!(receipts), &[])
    }

    /// MATDB-02: one producer, material and property in two programs, each with its own value and `*`.
    fn two_programs(&self) -> Result<Finding, String> {
        let (answers, ..) = self.read_all()?;
        let catalogue = &self.built()?.catalogue;
        let entries = catalogue.index.entries();
        let mut scoped = Vec::new();
        for answer in &answers {
            if let Some(identity) = &answer.identity {
                let flag = if identity.project_testing_flagged {
                    " *"
                } else {
                    ""
                };
                scoped.push(format!(
                    "{} {}{flag}",
                    identity.agency_catalog_program, answer.reported
                ));
            }
        }
        let holds = matches!(entries, [one, other] if one.claim != other.claim
            && one.property == other.property
            && one.identity.producer_code == other.identity.producer_code
            && one.identity.material_code == other.identity.material_code
            && entries.iter().all(|entry| entry.pack == catalogue.pack.head.digest));
        let found = format!("{} entries: {}", entries.len(), scoped.join(", "));
        self.finding(None, found, holds, json!(entries), &[])
    }

    fn bundle(&self) -> Result<Finding, String> {
        let built = self.built()?;
        let (_, receipts, manifest) = self.read_all()?;
        let checked = manifest.check(&self.parts(built)?, &receipts);
        let found = format!(
            "sources {}, index {}",
            manifest.source_root_digest, manifest.selector_index_digest
        );
        let holds = checked.is_ok() && manifest.synthetic;
        self.finding(checked.as_ref().err(), found, holds, json!(manifest), &[])
    }

    /// The compiler has to refuse the changed manifest, and this crate's own reading of it as well.
    fn uncompiled(
        &self,
        [name, source]: [&str; 2],
        from: &str,
        to: &str,
    ) -> Result<Finding, String> {
        let manifest = String::from_utf8(self.given(name)?).map_err(|e| e.to_string())?;
        let changed = manifest.replacen(from, to, 1);
        let compiled =
            self.compile([(name, changed.as_bytes()), (source, &self.given(source)?)])?;
        let refusal = classify(&changed).err();
        let found = compiled.reasons("refuse").join(" ");
        let holds = changed != manifest && compiled.pack.is_none();
        self.finding(
            refusal.as_ref(),
            found,
            holds,
            Value::Null,
            &compiled.decisions,
        )
    }

    /// `done` has to be a refusal by `rule`. `found` is what the case shows besides.
    fn refused<T>(
        &self,
        rule: Rule,
        found: &str,
        done: Result<T, Refusal>,
        note: Value,
    ) -> Result<Finding, String> {
        let refusal = done.err();
        let holds = refusal.as_ref().is_some_and(|refusal| refusal.rule == rule);
        self.finding(refusal.as_ref(), found, holds, note, &[])
    }

    fn control(&self, case: &str) -> Result<Finding, String> {
        let built = self.built()?;
        let catalogue = &built.catalogue;
        let (answers, receipts, manifest) = self.read_all()?;
        let bundle = manifest.contents();
        let mut entries = catalogue.index.entries().to_vec();
        let [first, second] = entries.as_mut_slice() else {
            return Err("MATDB-02 needs two entries".into());
        };
        let query = json!(catalogue.given.records[0].selector());
        match case {
            "neg-wrong-program" => {
                let mut selector = catalogue.given.records[0].selector();
                selector.agency_catalog_program = "HMAC".into();
                self.refused(
                    Rule::Selector,
                    "Refused",
                    catalogue.read(&selector, &bundle),
                    query,
                )
            }
            "neg-missing-selector" => {
                let mut query = query;
                if let Some(fields) = query.as_object_mut() {
                    fields.remove("agency_catalog_program");
                }
                self.refused(
                    Rule::Selector,
                    "Refused",
                    Selector::from_json(&query),
                    query,
                )
            }
            "neg-numeric-cote" => {
                let raw = catalogue
                    .given
                    .records
                    .iter()
                    .find(|record| record.unit.is_none());
                let selector = raw.ok_or("no cell without a verified unit")?.selector();
                let text = catalogue.text(&selector).map_err(why)?;
                let done = catalogue.read(&selector, &bundle);
                self.refused(Rule::Unit, &format!("raw {text}"), done, json!(selector))
            }
            "neg-validated-promotion" => {
                let answer = answers.into_iter().next().ok_or("no answer")?;
                let found = format!("{:?}", answer.evidence);
                let done = answer.as_evidence(Evidence::Validated);
                self.refused(Rule::Ceiling, &found, done, Value::Null)
            }
            "neg-swapped-claims" => {
                std::mem::swap(&mut first.claim, &mut second.claim);
                let swapped = indexed(catalogue, entries).map_err(why)?;
                let mut refusals = Vec::new();
                for entry in swapped.index.entries() {
                    let selector = Selector::of(&entry.identity, &entry.property);
                    refusals.extend(swapped.read(&selector, &bundle).err());
                }
                let both = refusals.len() == 2;
                let found = if both {
                    "both readbacks refused"
                } else {
                    "a readback passed"
                };
                let done = refusals.pop().map_or(Ok(()), Err);
                // §45.3: an undetected swap moves the date of the stage. It has no narrower fallback.
                self.refused(
                    Rule::Selector,
                    found,
                    done,
                    json!({ "on_failure": "date moves" }),
                )
            }
            "neg-duplicate-key" => {
                entries.push(entries[0].clone());
                let done = indexed(catalogue, entries);
                self.refused(Rule::Selector, "Refused", done, Value::Null)
            }
            "neg-ambiguous-key" => {
                let mut other = entries[0].clone();
                other.identity.project_testing_flagged ^= true;
                entries.push(other);
                let done = indexed(catalogue, entries);
                self.refused(Rule::Selector, "Refused", done, Value::Null)
            }
            "neg-dangling-claim" => {
                // The identity of the law is no claim of the material pack.
                first.claim = answers.last().ok_or("no answer")?.receipt.claim.clone();
                let selector = Selector::of(&first.identity, &first.property);
                let done = indexed(catalogue, entries).and_then(|one| one.read(&selector, &bundle));
                self.refused(Rule::Selector, "Refused", done, json!(selector))
            }
            "neg-digest-prefix" => {
                let mut receipt = json!(receipts[0]);
                let prefix = receipts[0].digest.as_str()[..16].to_owned();
                receipt["digest"] = json!(prefix);
                let (pack, hash) = built.material.0.published()?;
                let by_prefix = MaterialPack::read(&hash[..16], pack);
                let holds = by_prefix.is_err_and(|refusal| refusal.rule == Rule::Parity);
                let done = AggdbReadReceipt::from_json(&receipt);
                let finding = self.refused(Rule::Parity, "Refused", done, receipt)?;
                Ok(Finding {
                    holds: holds && finding.holds,
                    ..finding
                })
            }
            "neg-altered-pack" => {
                let (pack, hash) = built.material.0.published()?;
                let mut altered = pack.to_vec();
                let middle = altered.len() / 2;
                altered[middle] ^= 1;
                let done = MaterialPack::read(hash, &altered);
                self.refused(Rule::Parity, "Refused", done, json!({ "byte": middle }))
            }
            other => Err(format!("unknown case `{other}`")),
        }
    }
}

impl Cases for Battery {
    const MODE: &'static str = "gate-matdb-01-m0-v1";

    fn names(&self) -> Vec<String> {
        [
            "material-pack",
            "constitutive-pack",
            "readback",
            "two-programs",
            "source-bundle",
            "neg-profile-version",
            "neg-profile-mixed",
            "neg-wrong-program",
            "neg-missing-selector",
            "neg-numeric-cote",
            "neg-validated-promotion",
            "neg-swapped-claims",
            "neg-duplicate-key",
            "neg-ambiguous-key",
            "neg-dangling-claim",
            "neg-redistribution",
            "neg-digest-prefix",
            "neg-altered-pack",
        ]
        .map(String::from)
        .to_vec()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        // No case counts with another compiler than the registered one.
        self.built()?;
        match case {
            "material-pack" => self.pack(true),
            "constitutive-pack" => self.pack(false),
            "readback" => self.readback(),
            "two-programs" => self.two_programs(),
            "source-bundle" => self.bundle(),
            "neg-profile-version" => {
                self.uncompiled(CONSTITUTIVE, "matdb-manifest.v1", "matdb-manifest.v3")
            }
            "neg-profile-mixed" => self.uncompiled(
                MATERIAL,
                "source\trows\t",
                "source\tlaws\tconstitutive.tsv\tconstitutive-v1\nsource\trows\t",
            ),
            "neg-redistribution" => self.uncompiled(MATERIAL, "\tpermitted\t", "\twithheld\t"),
            control => self.control(control),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |mut options: Options| {
        let dir = options.own.remove(0).into();
        Battery {
            pins: Pins::new(options.tree, dir),
            built: OnceCell::new(),
        }
    })
}
