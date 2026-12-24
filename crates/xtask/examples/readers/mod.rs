//! The cases of the two stages of GATE-DATA-03 M0, for `tests/e2e/lib/battery.sh` and for the verifier's rerun:
//! `data_03_readers_case` and `data_03_case`. `xtask::external_case` describes the common options.
//!
//! - `--pins`: the folder that `tests/e2e/lib/ship.sh` filled with `fquarry`, `fquarry-ingest`, `fquarry-mirror` and
//!   `range-audit`. Each case runs one of them, as a user would.
//! - `--archives`: the folder that `tests/e2e/lib/reader_files.py` filled with the made-up files and `inputs.json`.
//!
//! The `cases.toml` of a stage holds its cases, and that of `gate-data-03-readers` says what each field of one means.
//! This program knows none of the answers: it copies out what the fixture names, and `stage.json` holds what that has
//! to be. The cases of one run share a folder, and a case first runs those that it needs.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::marker::PhantomData;
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::rc::Rc;
use std::thread;
use std::time::Duration;

use fquarry_wire::WireDigest;
use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::{Map, Value, json};
use tempfile::TempDir;
use xtask::canonical::to_canonical_json_bytes;
use xtask::external_case::{self, Cases, Finding, Options};

use crate::pins::{once, read, sha256};
use crate::shipped::{Shipped, envelope, one_line};

/// What sets one stage apart from another.
pub trait Stage {
    const MODE: &'static str;
    /// The cases, as a path in the tree.
    const GIVEN: &'static str;
}

const ROSTER: &str = "registries/m0_week1_mirror.toml";
const DIALECTS: &str = "registries/dialects.toml";
const PROGRAMS: [&str; 4] = ["fquarry", "fquarry-ingest", "fquarry-mirror", "range-audit"];
/// The programs that hold the digest of the extractor.
const PINNING: [&str; 2] = ["fquarry", "fquarry-ingest"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    shows: BTreeMap<String, BTreeMap<String, String>>,
    asks: BTreeMap<String, Ask>,
    made: Made,
    cases: Vec<Case>,
    /// What the script of the stage expects of files that this program does not get.
    #[serde(default, rename = "captured")]
    _captured: IgnoredAny,
}

/// The builder of the files reads the rest.
#[derive(Deserialize)]
struct Made {
    pages: BTreeMap<String, IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ask {
    shows: String,
    words: String,
    read: Option<[String; 2]>,
}

/// The fixture says what each of these is for.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    ask: Option<String>,
    shows: Option<String>,
    words: Option<String>,
    read: Option<[String; 2]>,
    file: Option<String>,
    #[serde(default)]
    needs: Vec<String>,
    #[serde(default)]
    same: Vec<[String; 3]>,
    query: Option<Query>,
    damage: Option<Damage>,
    change: Option<Change>,
    #[serde(default)]
    other_pin: bool,
    #[serde(default)]
    hidden: Vec<String>,
    #[serde(default)]
    tells: Vec<String>,
    leaves_no: Option<String>,
    /// The content of the case's file, for its builder.
    #[serde(default, rename = "made")]
    _made: IgnoredAny,
    /// What a refusal has to say. The stage holds it, and the program only prints what it found.
    #[serde(default, rename = "refused")]
    _refused: IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    #[serde(default = "own_store")]
    store: String,
    operation: Option<String>,
    claims: Vec<String>,
}

fn own_store() -> String {
    "store".into()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Damage {
    copy: String,
    to: String,
    digest: [String; 2],
    #[serde(default)]
    missing: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    copy: String,
    to: String,
    file: Option<String>,
    set: BTreeMap<String, Value>,
    #[serde(default)]
    seal: bool,
}

struct Programs {
    dir: PathBuf,
    shipped: Shipped,
}

impl Programs {
    fn open(tree: &Path, dir: PathBuf, names: &[&str]) -> Result<Self, String> {
        let shipped = Shipped::open(tree.to_owned(), dir.clone(), names)?;
        Ok(Self { dir, shipped })
    }
}

/// The folder in which every case of a run works.
struct World {
    folder: TempDir,
    /// What `inputs.json` says of each file.
    files: BTreeMap<String, WireDigest>,
}

/// What a command answered.
struct Answered {
    exit: i32,
    answer: Value,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

pub struct Readers<S> {
    stage: PhantomData<S>,
    tree: PathBuf,
    archives: PathBuf,
    given: Given,
    programs: Programs,
    altered: OnceCell<Programs>,
    world: OnceCell<World>,
    answers: RefCell<BTreeMap<String, Rc<Answered>>>,
}

fn at(path: &Path) -> impl Fn(io::Error) -> String {
    move |e| format!("{}: {e}", path.display())
}

fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<(), String> {
    fs::write(path, bytes).map_err(at(path))
}

fn parse<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = String::from_utf8(read(path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// What an answer has at `place`. `*` is every element of a list, or the keys of an object.
fn shown(answer: &Value, place: &[&str]) -> Value {
    match (place, answer) {
        ([], _) => answer.clone(),
        (["*", rest @ ..], Value::Array(items)) => {
            items.iter().map(|item| shown(item, rest)).collect()
        }
        (["*"], Value::Object(fields)) => fields.keys().cloned().collect(),
        ([name, rest @ ..], _) => shown(&answer[*name], rest),
    }
}

fn is_nothing(value: &Value) -> bool {
    match value {
        Value::Array(items) => !items.is_empty() && items.iter().all(Value::is_null),
        value => value.is_null(),
    }
}

/// Whether `text` has `word` by itself and not as a part of a longer one.
fn has_word(text: &[u8], word: &str) -> bool {
    let text = String::from_utf8_lossy(text);
    text.match_indices(word).any(|(start, _)| {
        let before = text[..start].chars().next_back();
        let after = text[start + word.len()..].chars().next();
        [before, after]
            .into_iter()
            .flatten()
            .all(|each| !each.is_ascii_alphanumeric())
    })
}

/// The files at or below `path`.
fn files_in(path: &Path) -> Result<Vec<PathBuf>, String> {
    if !path.is_dir() {
        return Ok(path
            .is_file()
            .then(|| path.to_owned())
            .into_iter()
            .collect());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(path).map_err(at(path))? {
        files.extend(files_in(&entry.map_err(at(path))?.path())?);
    }
    Ok(files)
}

/// Copy the file `from`, or every file below it, to `to`. The copies can be written to.
fn copied(from: &Path, to: &Path) -> Result<Vec<PathBuf>, String> {
    let mut copies = Vec::new();
    for file in files_in(from)? {
        let copy = match file.strip_prefix(from).map_err(|e| e.to_string())? {
            below if below.as_os_str().is_empty() => to.to_owned(),
            below => to.join(below),
        };
        let parent = copy.parent().ok_or("a file without a folder")?;
        fs::create_dir_all(parent).map_err(at(parent))?;
        fs::copy(&file, &copy).map_err(at(&copy))?;
        fs::set_permissions(&copy, fs::Permissions::from_mode(0o644)).map_err(at(&copy))?;
        copies.push(copy);
    }
    Ok(copies)
}

/// Copy the folder `from` to `to`, where the file whose name is `digest` has another byte or is `missing`.
fn damaged_copy(from: &Path, to: &Path, digest: &str, missing: bool) -> Result<(), String> {
    let mut copies = copied(from, to)?;
    copies.retain(|copy| copy.file_name().is_some_and(|name| name == digest));
    let [copy] = copies.as_slice() else {
        let found = copies.len();
        return Err(format!("{} has {found} files {digest}", from.display()));
    };
    if missing {
        return fs::remove_file(copy).map_err(at(copy));
    }
    let mut bytes = read(copy)?;
    let middle = bytes.len() / 2;
    *bytes.get_mut(middle).ok_or("the file to damage is empty")? ^= 1;
    write(copy, bytes)
}

/// Copy a JSON file, or a folder with one, and set other values at some places of it.
fn changed_copy(from: &Path, to: &Path, change: &Change) -> Result<(), String> {
    copied(from, to)?;
    let path = change.file.as_ref().map_or(to.into(), |file| to.join(file));
    let mut value: Value =
        serde_json::from_slice(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    for (place, new) in &change.set {
        let old = value
            .pointer_mut(place)
            .ok_or_else(|| format!("{} has no {place}", path.display()))?;
        if old == new {
            return Err(format!("{place} is already {new}"));
        }
        *old = new.clone();
    }
    if change.seal {
        value["manifest_sha256"] = manifest_digest(&value)?.into();
    }
    write(&path, to_canonical_json_bytes(&value)?)
}

/// The digest that FMT-CORPUS-1 gives a manifest: BLAKE3 over a domain and the canonical JSON of all other fields.
fn manifest_digest(manifest: &Value) -> Result<String, String> {
    let mut fields = manifest
        .as_object()
        .ok_or("a manifest that is no object")?
        .clone();
    fields.remove("manifest_sha256");
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"fquarry.fmt_corpus_1.manifest.v1\0");
    hasher.update(&to_canonical_json_bytes(&fields)?);
    Ok(hasher.finalize().to_hex().to_string())
}

/// Give out `pages` on a free port of this computer for as long as this program runs. Any other page answers 503.
fn serve(pages: BTreeMap<String, Vec<u8>>) -> io::Result<u16> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A client that breaks off gets no answer, and its case then fails.
            let _ = reply(&stream, &pages);
        }
    });
    Ok(port)
}

fn reply(mut stream: &TcpStream, pages: &BTreeMap<String, Vec<u8>>) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut lines = BufReader::new(stream).lines();
    let request = lines.next().transpose()?.unwrap_or_default();
    while lines
        .next()
        .transpose()?
        .is_some_and(|line| !line.is_empty())
    {}
    let name = request.split(' ').nth(1).unwrap_or_default();
    let (status, body) = match pages.get(name.trim_start_matches('/')) {
        Some(body) => ("200 OK", body.as_slice()),
        None => ("503 Service Unavailable", &[][..]),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}

impl<S: Stage> Readers<S> {
    pub fn open(options: Options) -> Result<Self, String> {
        let [pins, archives]: [String; 2] = options
            .own
            .try_into()
            .map_err(|_| "two folders, `--pins` and `--archives`")?;
        Ok(Self {
            stage: PhantomData,
            given: parse(&options.tree.join(S::GIVEN))?,
            programs: Programs::open(&options.tree, pins.into(), &PROGRAMS)?,
            tree: options.tree,
            archives: archives.into(),
            altered: OnceCell::new(),
            world: OnceCell::new(),
            answers: RefCell::default(),
        })
    }

    fn case(&self, name: &str) -> Result<&Case, String> {
        let mut cases = self.given.cases.iter();
        cases
            .find(|case| case.name == name)
            .ok_or_else(|| format!("no case `{name}`"))
    }

    fn world(&self) -> Result<&World, String> {
        once(&self.world, || {
            let folder = TempDir::new().map_err(|e| format!("a folder for the run: {e}"))?;
            let inputs = self.archives.join("inputs.json");
            let files: BTreeMap<String, WireDigest> = serde_json::from_slice(&read(&inputs)?)
                .map_err(|e| format!("{}: {e}", inputs.display()))?;
            for (name, digest) in &files {
                let bytes = read(&self.archives.join(name))?;
                if sha256(&bytes)? != *digest {
                    return Err(format!("`{name}` is not the file that inputs.json names"));
                }
                write(&folder.path().join(name), bytes)?;
            }
            self.mirror_setup(folder.path())?;
            Ok(World { folder, files })
        })
    }

    /// The configuration of the mirror, and the frozen roster's own entries for the made-up files with addresses on
    /// this computer: in `manifest.toml` those of the files, and in `gone.toml` one without a page.
    fn mirror_setup(&self, folder: &Path) -> Result<(), String> {
        let mut pages = BTreeMap::new();
        for name in self.given.made.pages.keys() {
            pages.insert(name.clone(), read(&folder.join(name))?);
        }
        let port = serve(pages).map_err(|e| format!("a server on this computer: {e}"))?;
        let address = |page: &str| toml::Value::String(format!("http://127.0.0.1:{port}/{page}"));

        let frozen: toml::Table = parse(&self.tree.join(ROSTER))?;
        for (file, gone) in [("manifest.toml", false), ("gone.toml", true)] {
            let mut roster = frozen.clone();
            roster.insert("roster_id".into(), "bd-019.07-loopback".into());
            let sources = roster
                .get_mut("sources")
                .and_then(toml::Value::as_array_mut)
                .ok_or("the frozen roster has no sources")?;
            let wanted = |source: &toml::Value| {
                let id = source["source_id"].as_str()?;
                self.given
                    .made
                    .pages
                    .contains_key(id)
                    .then(|| id.to_owned())
            };
            sources.retain(|source| wanted(source).is_some());
            for source in sources {
                let id = wanted(source).ok_or("a source without an id")?;
                let entry = source.as_table_mut().ok_or("a source that is no table")?;
                let page = if gone { "gone" } else { &id };
                entry.insert("canonical_url".into(), address(page));
                entry.insert("terms_url".into(), address("terms"));
            }
            let text = toml::to_string(&roster).map_err(|e| format!("{file}: {e}"))?;
            write(&folder.join(file), text)?;
        }

        let user = Command::new("/usr/bin/id")
            .arg("-un")
            .output()
            .map_err(|e| format!("/usr/bin/id: {e}"))?;
        let user = String::from_utf8(user.stdout).map_err(|e| format!("/usr/bin/id: {e}"))?;
        let config = format!(
            "mirror_user = \"{}\"\nloopback_test_mode = true\ntimeout_ms = 5000\n",
            user.trim_end()
        );
        write(&folder.join("config.toml"), config)
    }

    /// Copies of the programs that hold the digest of the extractor, in which its first hex digit is another one.
    fn altered(&self) -> Result<&Programs, String> {
        once(&self.altered, || {
            let dialects: toml::Table = parse(&self.tree.join(DIALECTS))?;
            let pinned = dialects["pdf_extractor"]["program_sha256"]
                .as_str()
                .ok_or("no pinned extractor")?
                .as_bytes();
            let folder = self.world()?.folder.path().join("other-pin");
            fs::create_dir(&folder).map_err(at(&folder))?;
            for name in PINNING {
                let mut program = read(&self.programs.dir.join(name))?;
                let places: Vec<usize> = (0..program.len().saturating_sub(pinned.len()))
                    .filter(|&start| program[start..].starts_with(pinned))
                    .collect();
                if places.is_empty() {
                    return Err(format!(
                        "`{name}` does not hold the digest of the extractor"
                    ));
                }
                for place in places {
                    program[place] = if program[place] == b'0' { b'1' } else { b'0' };
                }
                let record = json!({ "program_sha256": sha256(&program)? });
                let path = folder.join(name);
                write(&path, program)?;
                fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).map_err(at(&path))?;
                write(
                    &folder.join(format!("{name}.build.json")),
                    record.to_string(),
                )?;
            }
            Programs::open(&self.tree, folder, &PINNING)
        })
    }

    /// The answer of the case `name`, which runs once, after those that it needs.
    fn answered(&self, name: &str) -> Result<Rc<Answered>, String> {
        if let Some(answered) = self.answers.borrow().get(name) {
            return Ok(answered.clone());
        }
        let case = self.case(name)?;
        for needed in &case.needs {
            self.answered(needed)?;
        }
        let answered = Rc::new(self.start(case).map_err(|why| format!("{name}: {why}"))?);
        self.answers
            .borrow_mut()
            .insert(name.to_owned(), answered.clone());
        Ok(answered)
    }

    /// A text of the answer of an earlier case.
    fn told(&self, case: &str, place: &str) -> Result<String, String> {
        let earlier = self.answered(case)?;
        let value = earlier.answer.pointer(place).and_then(Value::as_str);
        Ok(value
            .ok_or_else(|| format!("{case} has no {place}"))?
            .into())
    }

    fn write_query(&self, folder: &Path, case: &Case, query: &Query) -> Result<(), String> {
        let mut claims = Vec::new();
        for claim in &query.claims {
            let [claim, capture, support, period] = claim
                .split(' ')
                .collect::<Vec<_>>()
                .try_into()
                .map_err(|_| {
                    format!("`{claim}` is not a claim, a capture, a place and a period")
                })?;
            let receipt = self.told(capture, "/receipt_id")?;
            let mut row = json!({ "claim": claim, "receipt_sha256": receipt, "support": support });
            if period != "-" {
                row["period"] = period.into();
            }
            claims.push(row);
        }
        let mut text = json!({
            "schema": "fquarry.table-claim-query.v1",
            "store": folder.join(&query.store),
            "claims": claims,
        });
        if let Some(operation) = &query.operation {
            text["operation"] = operation.as_str().into();
        }
        write(
            &folder.join(format!("{}.query.json", case.name)),
            text.to_string(),
        )
    }

    fn start(&self, case: &Case) -> Result<Answered, String> {
        let folder = self.world()?.folder.path();
        if let Some(query) = &case.query {
            self.write_query(folder, case, query)?;
        }
        if let Some(damage) = &case.damage {
            let digest = self.told(&damage.digest[0], &damage.digest[1])?;
            let (from, to) = (folder.join(&damage.copy), folder.join(&damage.to));
            damaged_copy(&from, &to, &digest, damage.missing)?;
        }
        if let Some(change) = &case.change {
            let to = folder.join(change.to.replace("{}", &case.name));
            changed_copy(&folder.join(&change.copy), &to, change)?;
        }
        let programs = if case.other_pin {
            self.altered()?
        } else {
            &self.programs
        };
        let file = case.file.as_ref().unwrap_or(&case.name);
        let words = case
            .words
            .as_ref()
            .or(self.ask(case)?.map(|ask| &ask.words))
            .ok_or("no command")?;
        let mut argv = Vec::new();
        for word in words.split_whitespace() {
            let word = word
                .replace("{}", file)
                .replace('%', &folder.to_string_lossy())
                .replace('&', &programs.dir.to_string_lossy());
            argv.push(match word.strip_prefix('<') {
                Some(path) => fs::read_to_string(path).map_err(at(Path::new(path)))?,
                None => word,
            });
        }
        let program = argv.remove(0);
        let (exit, stdout, stderr) = programs.shipped.output(&program, folder, &argv)?;
        let answer = if program == "fquarry" {
            envelope(exit, one_line(&stdout)?)?
        } else {
            serde_json::from_slice(&stdout).map_err(|e| {
                let stderr = String::from_utf8_lossy(&stderr);
                format!("ended with {exit} and no JSON: {e}: {stderr}")
            })?
        };
        Ok(Answered {
            exit,
            answer,
            stdout,
            stderr,
        })
    }

    fn ask(&self, case: &Case) -> Result<Option<&Ask>, String> {
        let Some(name) = &case.ask else {
            return Ok(None);
        };
        let ask = self.given.asks.get(name);
        Ok(Some(ask.ok_or_else(|| format!("no `asks.{name}`"))?))
    }

    /// What does not hold although the answer shows what it has to.
    fn failures(&self, case: &Case, answered: &Answered) -> Result<Vec<String>, String> {
        let World { folder, files } = self.world()?;
        let Answered { exit, answer, .. } = answered;
        let mut failures = Vec::new();
        if answer.get("exit_code").is_some_and(|said| said != exit) {
            failures.push(format!("the answer has another exit code than {exit}"));
        }
        let read = case
            .read
            .as_ref()
            .or(self.ask(case)?.and_then(|ask| ask.read.as_ref()));
        // A refusal does not always say which file it read, but it never names another one.
        if let Some([file, place]) = read {
            let file = file.replace("{}", case.file.as_ref().unwrap_or(&case.name));
            let digest = files
                .get(&file)
                .ok_or_else(|| format!("no file `{file}`"))?;
            let said = answer.pointer(place).and_then(Value::as_str);
            if said.map_or(*exit == 0, |said| said != digest.as_str()) {
                failures.push(format!("{place} is not the digest of {file}"));
            }
        }
        for [place, earlier, there] in &case.same {
            let (here, there) = (
                answer.pointer(place),
                &self.answered(earlier)?.answer.pointer(there).cloned(),
            );
            if here.is_none() || here != there.as_ref() {
                failures.push(format!("{place} is not that of {earlier}"));
            }
        }
        // Also as a part of a longer word: a telephone number may have its country code in front.
        for hidden in &case.hidden {
            if [&answered.stdout, &answered.stderr]
                .into_iter()
                .any(|text| String::from_utf8_lossy(text).contains(hidden.as_str()))
            {
                failures.push("the answer gives away what it has to hide".into());
            }
        }
        for name in &case.tells {
            if !has_word(&answered.stdout, name) {
                failures.push(format!("the answer does not name {name}"));
            }
        }
        if let Some(path) = &case.leaves_no
            && !files_in(&folder.path().join(path))?.is_empty()
        {
            failures.push(format!("the refusal left {path}"));
        }
        Ok(failures)
    }
}

impl<S: Stage> Cases for Readers<S> {
    const MODE: &'static str = S::MODE;

    fn names(&self) -> Vec<String> {
        let cases = self.given.cases.iter();
        cases.map(|case| case.name.clone()).collect()
    }

    fn run(&self, name: &str) -> Result<Finding, String> {
        let case = self.case(name)?;
        let answered = self.answered(name)?;
        let shows = case
            .shows
            .as_ref()
            .or(self.ask(case)?.map(|ask| &ask.shows))
            .and_then(|shows| self.given.shows.get(shows))
            .ok_or_else(|| format!("{name} shows nothing"))?;
        let mut found = Map::new();
        for (name, place) in shows {
            let place: Vec<&str> = place.split('/').skip(1).collect();
            let value = shown(&answered.answer, &place);
            if !is_nothing(&value) {
                found.insert(name.clone(), value);
            }
        }
        let refusal_code = ["/refusal/code", "/code", "/refusal_code"]
            .into_iter()
            .find_map(|place| answered.answer.pointer(place)?.as_str())
            .map(str::to_owned);
        let failures = self.failures(case, &answered)?;
        Ok(Finding {
            exit_code: answered.exit,
            refusal_code,
            found: String::from_utf8(to_canonical_json_bytes(&found)?)
                .map_err(|e| e.to_string())?,
            holds: failures.is_empty(),
            report: json!({ "failures": failures }),
        })
    }
}

pub fn run<S: Stage>() -> ExitCode {
    external_case::run(&["--pins", "--archives"], |options| {
        Readers::<S>::open(options).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}
