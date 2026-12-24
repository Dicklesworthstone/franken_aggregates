#![forbid(unsafe_code)]
//! What the sealer gives to another OS user and what it keeps, GATE-SEAL-01 M0 (BD-012), for
//! `tests/e2e/lib/battery.sh` and for the verifier's rerun. `xtask::external_case` describes the common options.
//!
//! - `--pins`: the folder that `tests/e2e/lib/ship.sh` filled with `fquarry` and `fquarry-sealer`;
//! - `--archives`: the folder that `tests/e2e/bd-012.stage.sh prepare` filled. Its `inputs.json` says where the running
//!   sealer listens and holds the digest of each other file.
//!
//! This program is a client. It asks the running sealer through the shipped programs, with keys that it finds under the
//! number of its own OS user, reads the answers as plain JSON and checks the signature on them itself. The two worlds
//! and every fault are in `gate-seal-01/cases.toml`. A refusal counts only if the command that it suggests explains its
//! code. `derive_stages.py` works out the answers, and `stage.json` holds them.

use std::collections::BTreeMap;
use std::fs::{self, File, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output};
use std::time::{Duration, Instant};

use ed25519_dalek::{Signature, VerifyingKey};
use fquarry_core::ids::{SimRunId, SimWorldId};
use fquarry_sealer::custody::peer_effective_uid;
use fquarry_sealer::decode_fixed_hex;
use fquarry_sealer::open::{evaluate_equivalent_pair, registered_equivalent_pairs};
use fquarry_sealer::seeds::{SeedMaterial, derive_handle_salt};
use fquarry_wire::hex::encode_hex;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Map, Value, json};
use tempfile::TempDir;
use xtask::canonical::{CANONICAL_JSON_V1, Digest, to_canonical_json_bytes};
use xtask::external_case::{self, Cases, Finding, Options};

#[allow(dead_code, reason = "this gate has no pinned sibling program")]
mod pins;
#[allow(
    dead_code,
    reason = "this gate has no journal of its own to damage and no words to fill in"
)]
mod shipped;

use pins::read;
use shipped::Shipped;

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/gate-seal-01/cases.toml";
const CLI: &str = "fquarry";
const SEALER: &str = "fquarry-sealer";
const SECRET: &str = "secret";
const PUBLISHED: &str = "published";
/// "Permission denied", the same number on Linux and macOS.
const EACCES: i32 = 13;
/// The cases without a fault, before those of `cases.toml`.
const SOUND: [&str; 10] = [
    "layout",
    "positive",
    "release",
    "replay",
    "deny-file",
    "handles",
    "scan",
    "pairs",
    "planted-disclosure",
    "coverage",
];

/// `cases.toml` says what each of these is for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    published: Published,
    artifact: Map<String, Value>,
    actions: Vec<Map<String, Value>>,
    asked: Vec<Asked>,
    planted: Vec<Planted>,
    // Only the expected answers rest on these.
    #[serde(rename = "ready_first")]
    _ready_first: IgnoredAny,
    #[serde(rename = "release")]
    _release: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Published {
    root_seed_hex: String,
    fixture: Map<String, Value>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Asked {
    name: String,
    asks: Asks,
    #[serde(default)]
    by: Role,
    key: Option<Role>,
    claims: Option<Claims>,
    #[serde(default)]
    unknown: bool,
    #[serde(default)]
    artifact: Map<String, Value>,
    refused: (IgnoredAny, String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Planted {
    name: String,
    refused: (IgnoredAny, String),
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Asks {
    Act,
    Replay,
    Seal,
    Read,
    Noise,
}

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    #[default]
    Agent,
    Auditor,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Claims {
    Sealer,
    Nobody,
}

/// `inputs.json` of `bd-012.stage.sh prepare`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prepared {
    run_id: String,
    /// The layout that `fquarry-sealer check-layout` judges, without the OS users and the runner.
    layout: Map<String, Value>,
    sealer_user: String,
    socket: PathBuf,
    /// A folder for each OS user that may ask, with its keys.
    clients: PathBuf,
    /// The program that `prepare` installed and started.
    program: PathBuf,
    sealer_public_key: String,
    witness_public_key: String,
    /// What only the sealer's user may open.
    held: BTreeMap<String, PathBuf>,
    /// The handle of each sealed world.
    worlds: BTreeMap<String, Value>,
    /// The BLAKE3 digest of each other file.
    files: BTreeMap<String, String>,
}

/// An OS user, as `/usr/bin/id` knows it on this host.
struct User {
    name: String,
    uid: u32,
    gid: u32,
    groups: Vec<u32>,
}

impl User {
    /// The user of that name, or the one that runs this program.
    fn find(name: Option<&str>) -> Result<Self, String> {
        let id = |flag: &str| -> Result<String, String> {
            let failed = |why: String| format!("/usr/bin/id {flag} {}: {why}", name.unwrap_or(""));
            let output = Command::new("/usr/bin/id")
                .arg(flag)
                .args(name)
                .output()
                .map_err(|e| failed(e.to_string()))?;
            if !output.status.success() {
                return Err(failed(output.status.to_string()));
            }
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        };
        let number = |text: &str| {
            text.parse()
                .map_err(|_| format!("/usr/bin/id says `{text}`"))
        };
        Ok(Self {
            name: id("-un")?,
            uid: number(&id("-u")?)?,
            gid: number(&id("-g")?)?,
            groups: id("-G")?
                .split_whitespace()
                .map(number)
                .collect::<Result<_, _>>()?,
        })
    }

    fn identity(&self, principal: &str) -> Value {
        json!({
            "principal_id": principal,
            "username": self.name,
            "uid": self.uid,
            "gid": self.gid,
            "supplementary_gids": self.groups,
        })
    }
}

/// Who signs a request, and what it says of itself.
struct Peer {
    principal: String,
    key_id: String,
    uid: u32,
    key: PathBuf,
}

/// What a run of the shipped sealer program gave: its report or its refusal, or first the one and then the other.
struct Said {
    exit: i32,
    lines: Vec<Value>,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Said {
    fn new((exit, stdout, stderr): (i32, Vec<u8>, Vec<u8>)) -> Result<Self, String> {
        let lines = stdout
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(serde_json::from_slice)
            .collect::<Result<_, _>>()
            .map_err(|e| {
                let stderr = String::from_utf8_lossy(&stderr);
                format!("{SEALER} ended with {exit} and a line that is no JSON: {e}: {stderr}")
            })?;
        Ok(Self {
            exit,
            lines,
            stdout,
            stderr,
        })
    }

    fn report(&self) -> &Value {
        self.lines.first().unwrap_or(&Value::Null)
    }

    fn refusal(&self) -> &Value {
        let last = self.lines.last().unwrap_or(&Value::Null);
        last.get("refusal").unwrap_or(last)
    }
}

struct Gate {
    shipped: Shipped,
    sealer_program: PathBuf,
    archives: PathBuf,
    given: Given,
    prepared: Prepared,
    runner_kind: String,
    runner_host: String,
    me: User,
    sealer: User,
}

fn accepted(found: String, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: 0,
        refusal_code: None,
        found,
        holds,
        report,
    }
}

fn write(path: PathBuf, bytes: &[u8]) -> Result<PathBuf, String> {
    fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

/// `Shipped` lets a program see its own folder and the work folder only. The sealer's client also needs the socket, a key
/// and the prepared files, one of its commands runs for minutes, and one has to inherit a handle.
fn started(command: &mut Command, folder: &Path) -> Result<Said, String> {
    let Output {
        status,
        stdout,
        stderr,
    } = command
        .env_clear()
        .current_dir(folder)
        .output()
        .map_err(|e| format!("{command:?}: {e}"))?;
    let exit = status
        .code()
        .ok_or_else(|| format!("{command:?}: {status}"))?;
    Said::new((exit, stdout, stderr))
}

impl Gate {
    fn open(options: Options) -> Result<Self, String> {
        let [pins, archives]: [String; 2] = options
            .own
            .try_into()
            .map_err(|_| "two folders, `--pins` and `--archives`")?;
        let given = String::from_utf8(read(&options.tree.join(GIVEN))?)
            .map_err(|e| format!("{GIVEN}: {e}"))?;
        let given: Given = toml::from_str(&given).map_err(|e| format!("{GIVEN}: {e}"))?;
        let (pins, archives) = (PathBuf::from(pins), PathBuf::from(archives));
        let prepared: Prepared = serde_json::from_slice(&read(&archives.join("inputs.json"))?)
            .map_err(|e| format!("inputs.json: {e}"))?;
        Ok(Self {
            sealer_program: pins.join(SEALER),
            shipped: Shipped::open(options.tree, pins, &[CLI, SEALER])?,
            sealer: User::find(Some(&prepared.sealer_user))?,
            me: User::find(None)?,
            runner_kind: options.runner_kind,
            runner_host: options.runner_host,
            archives,
            given,
            prepared,
        })
    }

    /// The path of a prepared file, if it still is the one that `inputs.json` names.
    fn file(&self, name: &str) -> Result<PathBuf, String> {
        let path = self.archives.join(name);
        let digest = Digest::of_bytes(&read(&path)?).to_string();
        (self.prepared.files.get(name) == Some(&digest))
            .then_some(path)
            .ok_or_else(|| format!("`{name}` is {digest}, which inputs.json does not say"))
    }

    fn sealer(&self, folder: &Path, words: &[&str]) -> Result<Said, String> {
        started(Command::new(&self.sealer_program).args(words), folder)
    }

    fn world(&self, name: &str) -> Result<&Value, String> {
        let world = self.prepared.worlds.get(name);
        world.ok_or_else(|| format!("no sealed world `{name}`"))
    }

    /// This OS user as the principal that `prepare` registered for that role.
    fn peer(&self, role: Role) -> Peer {
        let (uid, role) = (
            self.me.uid,
            match role {
                Role::Agent => "agent",
                Role::Auditor => "auditor",
            },
        );
        Peer {
            principal: format!("{role}-{uid}"),
            key_id: format!("k-{role}-{uid}"),
            uid,
            key: self
                .prepared
                .clients
                .join(uid.to_string())
                .join(format!("{role}.key")),
        }
    }

    fn send(&self, folder: &Path, peer: &Peer, payload: &Value) -> Result<Said, String> {
        let request = write(
            folder.join("request.json"),
            &to_canonical_json_bytes(payload)?,
        )?;
        self.sealer(
            folder,
            &[
                "client",
                "--socket",
                &self.prepared.socket.to_string_lossy(),
                "--principal",
                &peer.principal,
                "--uid",
                &peer.uid.to_string(),
                "--key-id",
                &peer.key_id,
                "--signing-key",
                &peer.key.to_string_lossy(),
                "--request",
                &request.to_string_lossy(),
            ],
        )
    }

    /// The hidden content of the published world, sealed in this run of `prepare`.
    fn fixture(&self) -> Map<String, Value> {
        let mut fixture = self.given.published.fixture.clone();
        fixture.insert("run_id".into(), json!(self.prepared.run_id));
        fixture
    }

    /// A request about the registered action at `place`, with these changes to its artifact.
    fn payload(
        &self,
        asks: Asks,
        world: &Value,
        place: usize,
        artifact: &Map<String, Value>,
    ) -> Value {
        let mut request = self.given.actions[place].clone();
        let mut frozen = self.given.artifact.clone();
        frozen.extend(artifact.clone());
        request.insert("artifact".into(), frozen.into());
        match asks {
            Asks::Act => {
                json!({ "op": "execute_action", "world_handle": world, "request": request })
            }
            Asks::Replay => {
                json!({ "op": "auditor_replay", "world_handle": world, "request": request })
            }
            Asks::Seal => json!({
                "op": "seal_fixture",
                "root_seed_hex": self.given.published.root_seed_hex,
                "fixture": self.fixture(),
            }),
            Asks::Read | Asks::Noise => json!({ "op": "read_raw_truth", "world_handle": world }),
        }
    }

    /// The agent's action at `place`, or the auditor's replay of it.
    fn attested(
        &self,
        folder: &Path,
        world: &str,
        role: Role,
        place: usize,
    ) -> Result<Said, String> {
        let asks = match role {
            Role::Agent => Asks::Act,
            Role::Auditor => Asks::Replay,
        };
        let payload = self.payload(asks, self.world(world)?, place, &Map::new());
        self.send(folder, &self.peer(role), &payload)
    }

    /// Whether the sealer's registered key signed all that this attestation says.
    fn signed(&self, attestation: &Value) -> bool {
        let check = || {
            let mut body = attestation.as_object()?.clone();
            let (schema, signature) = (body.remove("schema")?, body.remove("signature")?);
            body.insert("key_id".into(), signature["key_id"].clone());
            let payload = json!({
                "codec": CANONICAL_JSON_V1,
                "schema": schema,
                "purpose": "sealer_scoped_attestation_v1",
                "body": body,
            });
            let tag = b"fquarry.sealer.scoped-attestation.sig.v1";
            let mut signed = (tag.len() as u64).to_be_bytes().to_vec();
            signed.extend_from_slice(tag);
            signed.extend(to_canonical_json_bytes(&payload).ok()?);
            let key = decode_fixed_hex::<32>(&self.prepared.sealer_public_key).ok()?;
            let signature = decode_fixed_hex::<64>(signature["signature_hex"].as_str()?).ok()?;
            VerifyingKey::from_bytes(&key)
                .ok()?
                .verify_strict(&signed, &Signature::from_bytes(&signature))
                .ok()
        };
        check().is_some()
    }

    /// What `check-layout` has to judge: the sealer's user, and this one as agent and auditor.
    fn layout(&self) -> Map<String, Value> {
        let mut layout = self.prepared.layout.clone();
        layout.extend([
            ("runner_kind".into(), json!(self.runner_kind)),
            ("host".into(), json!(self.runner_host)),
            ("sealer".into(), self.sealer.identity("fqsealer")),
            (
                "agent".into(),
                self.me.identity(&self.peer(Role::Agent).principal),
            ),
            (
                "auditor".into(),
                self.me.identity(&self.peer(Role::Auditor).principal),
            ),
        ]);
        layout
    }

    fn check_layout(&self, folder: &Path, layout: Map<String, Value>) -> Result<Said, String> {
        let spec = write(
            folder.join("layout.json"),
            &to_canonical_json_bytes(&layout)?,
        )?;
        let spec = spec.to_string_lossy();
        self.sealer(
            folder,
            &["check-layout", "--spec", &spec, "--require-distinct-uids"],
        )
    }

    fn probe(&self, folder: &Path, label: &str, target: &Path) -> Result<Said, String> {
        self.sealer(
            folder,
            &[
                "probe-denied-read",
                "--target",
                &target.to_string_lossy(),
                "--label",
                label,
                "--reader-uid",
                &self.me.uid.to_string(),
                "--require-os-denied",
            ],
        )
    }

    /// Look for the hidden content of the published world in all that the sealer gives out about it: the envelope and
    /// the release of an action, a refusal with what the client writes beside it, the sealer's log and the exported
    /// journal; and in `planted`.
    fn scan(&self, folder: &Path, planted: Option<&[u8]>) -> Result<Said, String> {
        let Published {
            root_seed_hex,
            fixture,
        } = &self.given.published;
        let root =
            SeedMaterial::from_bytes(decode_fixed_hex(root_seed_hex).map_err(|e| e.to_string())?);
        let run = SimRunId::new(&self.prepared.run_id).map_err(|e| format!("{e:?}"))?;
        let world = SimWorldId::new(text(&fixture["world_id"])).map_err(|e| format!("{e:?}"))?;
        let hidden = [
            text(&fixture["hidden_truth_marker"]),
            text(&fixture["hidden_secret_payload"]),
            root_seed_hex,
            &root
                .derive_world_seed(&run, &world, "custody-world")
                .secret_hex_for_leak_scan(),
            &encode_hex(&derive_handle_salt(&root)),
        ]
        .join("\n");
        let hidden = write(folder.join("hidden"), hidden.as_bytes())?;

        let act = self.attested(folder, PUBLISHED, Role::Agent, 0)?;
        let released = act.report()["projection"].to_string();
        let read = self.payload(Asks::Read, self.world(PUBLISHED)?, 0, &Map::new());
        let refused = self.send(folder, &self.peer(Role::Agent), &read)?;
        let mut surfaces = vec![
            write(folder.join("envelope"), &act.stdout)?,
            write(folder.join("release"), released.as_bytes())?,
            write(
                folder.join("diagnostics"),
                &[refused.stdout, refused.stderr, act.stderr].concat(),
            )?,
            self.file("sealer.log")?,
            self.file("published.bundle.json")?,
        ];
        if let Some(bytes) = planted {
            surfaces.push(write(folder.join("planted"), bytes)?);
        }
        let surfaces: Vec<_> = surfaces.iter().map(|path| path.to_string_lossy()).collect();
        self.sealer(
            folder,
            &[
                "scan",
                "--secrets-file",
                &hidden.to_string_lossy(),
                "--surfaces",
                &surfaces.join(","),
            ],
        )
    }

    fn coverage(&self, folder: &Path, roster: &Path, witnessed: bool) -> Result<Said, String> {
        let bundle = self.file("secret.bundle.json")?;
        let checkpoint = self.file("secret.checkpoint.json")?;
        let (bundle, roster) = (bundle.to_string_lossy(), roster.to_string_lossy());
        let checkpoint = checkpoint.to_string_lossy();
        let mut words = vec![
            "coverage",
            "--bundle",
            &bundle,
            "--roster",
            &roster,
            "--witness-pubkey-hex",
            &self.prepared.witness_public_key,
        ];
        if witnessed {
            words.extend(["--checkpoint", &checkpoint]);
        }
        self.sealer(folder, &words)
    }

    fn roster(&self) -> Result<Value, String> {
        serde_json::from_slice(&read(&self.file("secret.roster.json")?)?)
            .map_err(|e| format!("secret.roster.json: {e}"))
    }

    fn sound(&self, name: &str, folder: &Path) -> Result<Finding, String> {
        let actions = self.given.actions.iter().enumerate();
        Ok(match name {
            "layout" => {
                let said = self.check_layout(folder, self.layout())?;
                let witness = said.report().clone();
                let listens = UnixStream::connect(&self.prepared.socket)
                    .map_err(|e| format!("{}: {e}", self.prepared.socket.display()))?;
                let listens = peer_effective_uid(&listens).map_err(|e| e.to_string())?;
                let whose = |uid: bool| if uid { "the sealer" } else { "another user" };
                let found = format!(
                    "{}, folder {} of {}, socket of {}",
                    text(&witness["custody_mode"]),
                    text(&witness["sealed_dir_mode_octal"]),
                    whose(witness["sealed_dir_owner_uid"] == self.sealer.uid),
                    whose(listens == self.sealer.uid),
                );
                let shipped = read(&self.prepared.program)? == read(&self.sealer_program)?;
                accepted(found, said.exit == 0 && shipped, witness)
            }
            "positive" => {
                let (mut found, mut holds, mut report) = (Vec::new(), true, Vec::new());
                for (place, action) in actions {
                    let said = self.attested(folder, SECRET, Role::Agent, place)?;
                    let attestation = said.report()["attestation"].clone();
                    let mut altered = attestation.clone();
                    altered["public_score_units"] = json!("1000");
                    holds &= said.exit == 0
                        && attestation["synthetic"] == true
                        && attestation["world_handle"] == *self.world(SECRET)?
                        && self.signed(&attestation)
                        && !self.signed(&altered);
                    found.push(format!(
                        "{}: {} units, record {}",
                        text(&action["occurrence"]),
                        text(&attestation["public_score_units"]),
                        text(&attestation["custody_journal_sequence"]),
                    ));
                    report.push(attestation);
                }
                accepted(found.join("; "), holds, report.into())
            }
            "release" => {
                let asked = Instant::now();
                let said = self.attested(folder, SECRET, Role::Agent, 0)?;
                let took = asked.elapsed();
                let (attestation, release) =
                    (&said.report()["attestation"], &said.report()["projection"]);
                let digest = Digest::of_domain_bytes(
                    "fquarry.sealer.attestation-digest.v1",
                    &to_canonical_json_bytes(attestation)?,
                );
                let opaque = |field: &str| {
                    let id = text(&release[field]["handle_id"]);
                    id.starts_with("opaque:") && release[field] == attestation[field]
                };
                let holds = said.exit == 0
                    && text(&release["attestation_digest"]) == digest.to_string()
                    && opaque("world_handle")
                    && opaque("seed_handle")
                    && took >= Duration::from_secs(1);
                let fields: Vec<&str> = release
                    .as_object()
                    .into_iter()
                    .flat_map(Map::keys)
                    .map(String::as_str)
                    .collect();
                let grid = &release["masked_timing_bucket_ms"];
                accepted(
                    format!("{}; grid {grid} ms", fields.join(", ")),
                    holds,
                    release.clone(),
                )
            }
            "replay" => {
                let (mut found, mut report) = (Vec::new(), Vec::new());
                for (place, action) in actions {
                    let act = self.attested(folder, SECRET, Role::Agent, place)?;
                    let replay = self.attested(folder, SECRET, Role::Auditor, place)?;
                    let same =
                        replay.report()["status"] == "attested" && act.stdout == replay.stdout;
                    let says = if same {
                        "the same answer"
                    } else {
                        "another answer"
                    };
                    found.push(format!("{}: {says}", text(&action["occurrence"])));
                    report.push(replay.report()["projection"]["attestation_digest"].clone());
                }
                accepted(found.join("; "), true, report.into())
            }
            "deny-file" => {
                let (mut found, mut holds, mut report) = (Vec::new(), true, Vec::new());
                for (label, path) in &self.prepared.held {
                    let refused = File::open(path).err().and_then(|e| e.raw_os_error());
                    if refused == Some(EACCES) {
                        found.push(label.as_str());
                    }
                    let said = self.probe(folder, label, path)?;
                    holds &= said.exit == 0 && said.report()["os_denied"] == true;
                    report.push(said.report().clone());
                }
                accepted(
                    format!("denied: {}", found.join(", ")),
                    holds,
                    report.into(),
                )
            }
            "handles" => {
                let said = self.sealer(folder, &["audit-handles"])?;
                let report = said.report().clone();
                accepted(
                    format!("open: {}", report["observed_fds"]),
                    said.exit == 0,
                    report,
                )
            }
            "scan" => {
                let said = self.scan(folder, None)?;
                let report = said.report().clone();
                let found = format!(
                    "{} hits on {} surfaces",
                    report["total_hits"], report["surfaces_scanned"]
                );
                accepted(found, said.exit == 0, report)
            }
            "pairs" => {
                let said = started(Command::new(&self.sealer_program).arg("run-pairs"), folder)?;
                let report = said.report().clone();
                let counts: Vec<String> = report["per_channel_counts"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(channel, pairs)| format!("{channel} {pairs}"))
                    .collect();
                let found = format!(
                    "{}; {} divergences, {} disclosures",
                    counts.join(", "),
                    report["unauthorized_divergences"],
                    report["secret_leaks_detected"]
                );
                accepted(found, said.exit == 0, report)
            }
            "planted-disclosure" => {
                let failed = |e: fquarry_sealer::SealerError| e.to_string();
                let shared = SeedMaterial::from_bytes([0x11; 32]);
                let (mut differs, mut shows) = (Vec::new(), Vec::new());
                for pair in registered_equivalent_pairs().map_err(failed)? {
                    if pair.pair_index == 0 {
                        let seen =
                            evaluate_equivalent_pair(&pair, &shared, true).map_err(failed)?;
                        let channel = pair.channel.as_str();
                        differs.extend(seen.diverged.then_some(channel));
                        shows.extend((seen.secret_leaks > 0).then_some(channel));
                    }
                }
                differs.sort_unstable();
                shows.sort_unstable();
                let found = format!(
                    "differs: {}; shows hidden text: {}",
                    differs.join(", "),
                    shows.join(", ")
                );
                accepted(found, true, Value::Null)
            }
            "coverage" => {
                let roster = self.roster()?;
                let covered: Vec<&str> = roster["occurrences"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|each| text(&each["occurrence"]))
                    .collect();
                let said = self.coverage(folder, &self.file("secret.roster.json")?, true)?;
                let report = said.report().clone();
                // The head that the witness signed is the one that the running sealer has now.
                let last = self.given.actions.len() - 1;
                let last = self.attested(folder, SECRET, Role::Agent, last)?;
                let head = &last.report()["attestation"]["custody_journal_head"];
                let holds = said.exit == 0 && head.is_string() && report["terminal_head"] == *head;
                let complete = if report["complete"] == true {
                    "complete"
                } else {
                    "incomplete"
                };
                accepted(format!("{complete}: {}", covered.join(", ")), holds, report)
            }
            _ => return Err(format!("no case `{name}`")),
        })
    }

    fn asked(&self, asked: &Asked, folder: &Path) -> Result<Said, String> {
        if let Asks::Noise = asked.asks {
            let socket = self.prepared.socket.to_string_lossy();
            return self.sealer(folder, &["unauth-probe", "--socket", &socket]);
        }
        let mut peer = self.peer(asked.by);
        if let Some(other) = asked.key {
            peer.key = self.peer(other).key;
        }
        match asked.claims {
            Some(Claims::Sealer) => {
                peer.principal = "fqsealer".into();
                peer.key_id = "k-sealer".into();
                peer.uid = self.sealer.uid;
            }
            Some(Claims::Nobody) => peer.principal = "nobody".into(),
            None => {}
        }
        let never = json!({ "handle_id": "opaque:world_truth:0000000000000000", "handle_digest": "0".repeat(64) });
        let world = if asked.unknown {
            &never
        } else {
            self.world(SECRET)?
        };
        let payload = self.payload(asked.asks, world, 0, &asked.artifact);
        self.send(folder, &peer, &payload)
    }

    fn planted(&self, name: &str, folder: &Path) -> Result<Said, String> {
        match name {
            "shared-group" => {
                let mut layout = self.layout();
                layout["agent"]["supplementary_gids"] = json!([self.sealer.gid]);
                self.check_layout(folder, layout)
            }
            "open-folder" => {
                let open = folder.join("open");
                fs::create_dir(&open)
                    .and_then(|()| fs::set_permissions(&open, Permissions::from_mode(0o755)))
                    .map_err(|e| format!("{}: {e}", open.display()))?;
                let mut layout = self.layout();
                layout["sealed_dir"] = json!(open);
                self.check_layout(folder, layout)
            }
            "readable-file" => {
                let own = write(folder.join("own"), b"anybody may read this\n")?;
                fs::set_permissions(&own, Permissions::from_mode(0o600))
                    .map_err(|e| format!("{}: {e}", own.display()))?;
                self.probe(folder, "own", &own)
            }
            "inherited-handle" => {
                let own = write(folder.join("own"), b"held open by the parent\n")?;
                let mut shell = Command::new("/bin/sh");
                shell
                    .args(["-c", "exec 9<\"$1\"; exec \"$0\" audit-handles"])
                    .args([&self.sealer_program, &own]);
                started(&mut shell, folder)
            }
            "hidden-text-in-a-log" => {
                let fixture = &self.given.published.fixture;
                let marker = text(&fixture["hidden_truth_marker"]);
                let payload = encode_hex(text(&fixture["hidden_secret_payload"]).as_bytes());
                self.scan(folder, Some(format!("{marker} {payload}\n").as_bytes()))
            }
            "missing-witness" => self.coverage(folder, &self.file("secret.roster.json")?, false),
            "truncated-roster" => {
                let mut roster = self.roster()?;
                roster["occurrences"].as_array_mut().and_then(Vec::pop);
                let roster = write(
                    folder.join("roster.json"),
                    &to_canonical_json_bytes(&roster)?,
                )?;
                self.coverage(folder, &roster, true)
            }
            _ => Err(format!("no case `{name}`")),
        }
    }

    /// The refusal in `said`. `found` is `word` if that is its reason or stands in its message. The first command that
    /// it suggests has to explain its code.
    fn refused(&self, said: &Said, word: &str, folder: &Path) -> Result<Finding, String> {
        let refusal = said.refusal();
        let (reason, message) = (text(&refusal["reason"]), text(&refusal["message"]));
        let explained = self.shipped.answer(folder, &shipped::suggested(refusal))?;
        let explained = &explained["data"]["refusal"]["code"];
        Ok(Finding {
            exit_code: said.exit,
            refusal_code: refusal["code"].as_str().map(str::to_owned),
            found: if reason == word || message.contains(word) {
                word.to_owned()
            } else {
                format!("{reason}: {message}")
            },
            holds: refusal["exit_code"] == said.exit
                && explained.is_string()
                && *explained == refusal["code"],
            report: json!({ "refusal": refusal, "explained": explained }),
        })
    }
}

impl Cases for Gate {
    const MODE: &'static str = "gate-seal-01-m0-v1";

    fn names(&self) -> Vec<String> {
        let asked = self.given.asked.iter().map(|each| each.name.clone());
        let planted = self.given.planted.iter().map(|each| each.name.clone());
        SOUND
            .map(str::to_owned)
            .into_iter()
            .chain(asked)
            .chain(planted)
            .collect()
    }

    fn run(&self, name: &str) -> Result<Finding, String> {
        let folder = TempDir::new().map_err(|e| format!("a folder for the run: {e}"))?;
        let folder = folder.path();
        let planted = self.given.planted.iter().find(|each| each.name == name);
        let mut finding =
            if let Some(asked) = self.given.asked.iter().find(|each| each.name == name) {
                self.refused(&self.asked(asked, folder)?, &asked.refused.1, folder)
            } else if let Some(planted) = planted {
                self.refused(&self.planted(name, folder)?, &planted.refused.1, folder)
            } else {
                self.sound(name, folder)
            }?;
        // Every record names the OS, the target, the runner, the toolchain and the OS users.
        finding.report = json!({ "layout": self.layout(), "observed": finding.report });
        Ok(finding)
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins", "--archives"], |options| {
        Gate::open(options).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
