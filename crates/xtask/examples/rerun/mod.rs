//! The batteries that the verifier's library does not hold itself, for the programs that rerun whole batteries
//! (GATE-VERIFY-04 and BD-021).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::plan_evidence::BatteryProgram;

/// The case program of `battery`, which lies beside the calling one, with the arguments that belong to this host. The
/// map is empty for a battery of the library. `runner` is the kind and the host of the runner; `--pins` is the folder
/// with the pinned programs, and `--rows` the one with the adopted tables.
pub fn programs(
    battery: &str,
    tree: &Path,
    runner: [&str; 2],
    pins: &str,
    rows: &str,
) -> Result<BTreeMap<String, BatteryProgram>, String> {
    let (name, flag, folder) = match battery {
        "BD-016" => ("fa_pin_case", "--pins", pins),
        "BD-021.07" => ("qual_case", "--rows", rows),
        "BD-021.08" => ("matdb_case", "--pins", pins),
        "BD-021.15" => ("int_num_case", "--pins", pins),
        _ => return Ok(BTreeMap::new()),
    };
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(name);
    let bytes = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let program = BatteryProgram {
        binary_digest: blake3_wire_digest(&bytes),
        executable_path: path.display().to_string(),
        host_args: [
            "--fixtures",
            &tree.display().to_string(),
            "--runner-kind",
            runner[0],
            "--runner-host",
            runner[1],
            flag,
            folder,
        ]
        .map(String::from)
        .to_vec(),
    };
    Ok(BTreeMap::from([(battery.to_owned(), program)]))
}
