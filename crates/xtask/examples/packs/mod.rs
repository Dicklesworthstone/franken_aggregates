//! Git packs as evidence: git computes the id of a commit from the bytes, so no repository has to be trusted.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

/// Run a tool of the host with nothing of the caller's environment, and return what it printed.
pub fn tool(program: &str, home: &Path, args: &[&OsStr], stdin: Stdio) -> Result<Vec<u8>, String> {
    let done = Command::new(program)
        .env_clear()
        .env("PATH", "/usr/local/bin:/usr/bin:/bin")
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args)
        .stdin(stdin)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if done.status.success() {
        return Ok(done.stdout);
    }
    let said = String::from_utf8_lossy(&done.stderr);
    Err(format!("{program}: {}: {}", done.status, said.trim()))
}

/// Run git on the repository that [`unpack`] made in `home`.
pub fn git(home: &Path, args: &[&str], stdin: Stdio) -> Result<Vec<u8>, String> {
    let repository = home.join("pack.git");
    let mut words = vec![OsStr::new("--git-dir"), repository.as_os_str()];
    words.extend(args.iter().map(OsStr::new));
    tool("git", home, &words, stdin)
}

/// Put `pack` into a new repository in `home`, and return the id of its only commit. `checks` are more options of
/// `git index-pack`.
pub fn unpack(pack: &Path, home: &Path, checks: &[&str]) -> Result<String, String> {
    git(home, &["init", "-q", "--bare"], Stdio::null())?;
    let bytes = fs::File::open(pack).map_err(|e| format!("{}: {e}", pack.display()))?;
    git(
        home,
        &[&["index-pack", "--stdin"][..], checks].concat(),
        Stdio::from(bytes),
    )?;
    let listed = git(
        home,
        &[
            "cat-file",
            "--batch-all-objects",
            "--batch-check=%(objecttype) %(objectname)",
        ],
        Stdio::null(),
    )?;
    let listed = String::from_utf8(listed).map_err(|e| e.to_string())?;
    let commits: Vec<&str> = listed
        .lines()
        .filter_map(|line| line.strip_prefix("commit "))
        .collect();
    let [commit] = commits[..] else {
        return Err(format!(
            "{}: {} commits, not one",
            pack.display(),
            commits.len()
        ));
    };
    Ok(commit.to_owned())
}
