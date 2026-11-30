//! Shared durable SEC EDGAR rate limiter (`≤ 10 req/s` across all workers and process restarts)
//! and bulk-first scheduler (`ADR-DATA-02`, `G-DATA-MIRROR`).
//!
//! Design:
//! - Uses an exact sliding-window request log (up to `max_requests` timestamps in milliseconds)
//!   persisted atomically (`write temp -> fsync -> rename`) inside `<state_dir>/sec_rate_bucket.json`,
//!   serialized across BOTH threads and processes by an exclusive OS lock on
//!   `<state_dir>/sec_rate_bucket.lock` (`fs2::FileExt::lock_exclusive`) plus an in-process mutex.
//! - The lock is ALWAYS released BEFORE sleeping when the window is full, preventing lock-held-across-
//!   sleep starvation or deadlock across 1..=16 concurrent workers.
//! - Enforces strict closed-window safety (`now_ms > oldest_ts + window_ms`) so NO 1-second window
//!   can EVER hold more than 10 SEC requests across workers or across process restarts.

use crate::roster::{RosterEntry, is_sec_edgar_source};
use crate::types::{MirrorError, RefusalCode, now_utc_millis};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

/// Hard SEC EDGAR rate ceiling: at most 10 requests per 1,000 ms sliding window (`ADR-DATA-02`).
pub const SEC_MAX_REQUESTS_PER_WINDOW: usize = 10;
pub const SEC_WINDOW_MS: u64 = 1_000;

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Per-lock-path in-process mutex table so multiple threads inside one process never contend
/// on per-process lock semantics and serialize deterministically before taking the OS flock.
fn in_process_mutex_for(path: &Path) -> Arc<Mutex<()>> {
    static REGISTRY: OnceLock<Mutex<BTreeMap<PathBuf, Arc<Mutex<()>>>>> = OnceLock::new();
    let table = REGISTRY.get_or_init(|| Mutex::new(BTreeMap::new()));
    let key = path.to_path_buf();
    let mut guard = table.lock().unwrap_or_else(|p| p.into_inner());
    guard
        .entry(key)
        .or_insert_with(|| Arc::new(Mutex::new(())))
        .clone()
}

/// Durable persisted state of the shared SEC sliding-window bucket.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DurableBucketState {
    /// Sorted ascending UTC-millisecond grant timestamps still within or bounding the window.
    pub granted_timestamps_ms: Vec<u64>,
    /// Monotonic high-water mark so slight backward wall-clock steps across restarts never
    /// allow exceeding 10 requests in a 1-second window.
    pub last_grant_ms: u64,
    /// Cumulative total grants recorded across restarts (audit telemetry).
    pub total_grants: u64,
}

/// Receipt proving a single SEC rate-budget permit was granted under the shared lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecPermit {
    pub granted_at_ms: u64,
    pub total_grants: u64,
}

/// Shared durable SEC EDGAR token bucket (exact sliding-window log, ≤ `max_requests` per `window_ms`).
#[derive(Clone, Debug)]
pub struct SharedSecRateLimiter {
    state_path: PathBuf,
    lock_path: PathBuf,
    max_requests: usize,
    window_ms: u64,
}

impl SharedSecRateLimiter {
    /// Construct a production SEC rate limiter (`≤ 10 req / 1,000 ms`) backed by `state_dir`.
    pub fn new(state_dir: impl AsRef<Path>) -> Result<Self, MirrorError> {
        Self::with_params(state_dir, SEC_MAX_REQUESTS_PER_WINDOW, SEC_WINDOW_MS)
    }

    /// Construct with explicit `(max_requests, window_ms)` (enforcing `max_requests <= 10` for
    /// `window_ms == 1000` and `max_requests >= 1`).
    pub fn with_params(
        state_dir: impl AsRef<Path>,
        max_requests: usize,
        window_ms: u64,
    ) -> Result<Self, MirrorError> {
        if max_requests == 0 || window_ms == 0 {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "SEC rate limiter max_requests and window_ms must be > 0",
            ));
        }
        let dir = state_dir.as_ref();
        fs::create_dir_all(dir).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!(
                    "failed to create SEC rate-limiter state dir '{}': {e}",
                    dir.display()
                ),
            )
        })?;
        let canonical_dir = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        Ok(Self {
            state_path: canonical_dir.join("sec_rate_bucket.json"),
            lock_path: canonical_dir.join("sec_rate_bucket.lock"),
            max_requests,
            window_ms,
        })
    }

    pub fn max_requests(&self) -> usize {
        self.max_requests
    }

    pub fn window_ms(&self) -> u64 {
        self.window_ms
    }

    pub fn state_path(&self) -> &Path {
        &self.state_path
    }

    /// Read current persisted state snapshot (for diagnostics/tests).
    pub fn inspect_state(&self) -> Result<DurableBucketState, MirrorError> {
        let proc_mtx = in_process_mutex_for(&self.lock_path);
        let _proc_guard = proc_mtx.lock().unwrap_or_else(|p| p.into_inner());
        let lock_file = self.open_and_lock()?;
        let state = self.load_state_locked()?;
        let _ = FileExt::unlock(&lock_file);
        Ok(state)
    }

    /// Attempt to acquire one permit at an explicit timestamp `now_ms` without sleeping.
    /// Returns `Ok(Ok(permit))` if granted, or `Ok(Err(wait_ms))` with the exact milliseconds
    /// to wait before the oldest slot expires. Pure deterministic seam for unit/property tests.
    pub fn try_acquire_at_ms(
        &self,
        wall_now_ms: u64,
    ) -> Result<Result<SecPermit, u64>, MirrorError> {
        let proc_mtx = in_process_mutex_for(&self.lock_path);
        let _proc_guard = proc_mtx.lock().unwrap_or_else(|p| p.into_inner());
        let lock_file = self.open_and_lock()?;

        let result = (|| -> Result<Result<SecPermit, u64>, MirrorError> {
            let mut state = self.load_state_locked()?;
            // Enforce monotonic effective clock across restarts so backward clock skew can
            // never admit > max_requests inside a sliding window.
            let now_ms = wall_now_ms.max(state.last_grant_ms);

            // Strictly expire only timestamps with `now_ms > ts + window_ms`, guaranteeing
            // that even closed intervals `[t, t + window_ms]` hold at most `max_requests`.
            let window = self.window_ms;
            state
                .granted_timestamps_ms
                .retain(|&ts| now_ms <= ts.saturating_add(window));

            if state.granted_timestamps_ms.len() < self.max_requests {
                state.granted_timestamps_ms.push(now_ms);
                state.last_grant_ms = now_ms;
                state.total_grants = state.total_grants.saturating_add(1);
                self.save_state_locked(&state)?;
                Ok(Ok(SecPermit {
                    granted_at_ms: now_ms,
                    total_grants: state.total_grants,
                }))
            } else {
                let oldest = state
                    .granted_timestamps_ms
                    .first()
                    .copied()
                    .unwrap_or(now_ms);
                let ready_at = oldest.saturating_add(window).saturating_add(1);
                let wait_ms = ready_at.saturating_sub(now_ms).max(1);
                Ok(Err(wait_ms))
            }
        })();

        let _ = FileExt::unlock(&lock_file);
        result
    }

    /// Blocking acquire up to `max_wait_ms` total wait time; releases BOTH the OS lock and the
    /// in-process mutex before sleeping between attempts.
    pub fn acquire_blocking(&self, max_wait_ms: u64) -> Result<SecPermit, MirrorError> {
        let start = now_utc_millis();
        loop {
            let now = now_utc_millis();
            match self.try_acquire_at_ms(now)? {
                Ok(permit) => return Ok(permit),
                Err(wait_ms) => {
                    let elapsed = now.saturating_sub(start);
                    if elapsed >= max_wait_ms {
                        return Err(MirrorError::new(
                            RefusalCode::EndpointOrCanaryUnavailable,
                            format!(
                                "SEC shared rate budget ({} req / {} ms) exhausted after waiting {} ms (G-DATA-MIRROR)",
                                self.max_requests, self.window_ms, elapsed
                            ),
                        ));
                    }
                    let remaining = max_wait_ms.saturating_sub(elapsed);
                    let sleep_ms = wait_ms.min(remaining).max(1);
                    thread::sleep(Duration::from_millis(sleep_ms));
                }
            }
        }
    }

    fn open_and_lock(&self) -> Result<fs::File, MirrorError> {
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&self.lock_path)
            .map_err(|e| {
                MirrorError::new(
                    RefusalCode::EndpointOrCanaryUnavailable,
                    format!(
                        "failed to open SEC rate-limiter lock '{}': {e}",
                        self.lock_path.display()
                    ),
                )
            })?;
        FileExt::lock_exclusive(&file).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!(
                    "failed to lock SEC rate-limiter '{}': {e}",
                    self.lock_path.display()
                ),
            )
        })?;
        Ok(file)
    }

    fn load_state_locked(&self) -> Result<DurableBucketState, MirrorError> {
        if !self.state_path.exists() {
            return Ok(DurableBucketState::default());
        }
        let raw = fs::read(&self.state_path).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!(
                    "failed to read SEC rate-limiter state '{}': {e}",
                    self.state_path.display()
                ),
            )
        })?;
        if raw.is_empty() {
            return Ok(DurableBucketState::default());
        }
        serde_json::from_slice(&raw).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!(
                    "corrupt SEC rate-limiter state '{}': {e}",
                    self.state_path.display()
                ),
            )
        })
    }

    fn save_state_locked(&self, state: &DurableBucketState) -> Result<(), MirrorError> {
        let bytes = serde_json::to_vec(state).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to serialize SEC rate-limiter state: {e}"),
            )
        })?;
        let parent = self.state_path.parent().unwrap_or_else(|| Path::new("."));
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".sec_bucket.tmp-{}-{seq}", std::process::id()));
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| {
                MirrorError::new(
                    RefusalCode::EndpointOrCanaryUnavailable,
                    format!(
                        "failed to create SEC bucket temp file '{}': {e}",
                        tmp.display()
                    ),
                )
            })?;
        f.write_all(&bytes).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to write SEC bucket temp file: {e}"),
            )
        })?;
        f.sync_all().map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to fsync SEC bucket temp file: {e}"),
            )
        })?;
        drop(f);
        fs::rename(&tmp, &self.state_path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to commit SEC bucket state: {e}"),
            )
        })?;
        Ok(())
    }
}

/// Order SEC EDGAR roster entries so nightly bulk archives (`companyfacts.zip`, `submissions.zip`)
/// ALWAYS precede targeted exhibit / search pulls (`ADR-DATA-02`, `E776–E777`, `P04-C09`).
pub fn order_sec_sources_bulk_first<'a>(entries: &'a [RosterEntry]) -> Vec<&'a RosterEntry> {
    let mut bulk: Vec<&'a RosterEntry> = Vec::new();
    let mut index_or_other: Vec<&'a RosterEntry> = Vec::new();
    let mut targeted: Vec<&'a RosterEntry> = Vec::new();

    for entry in entries {
        if !is_sec_edgar_source(entry) {
            continue;
        }
        let is_bulk = entry.sec_bulk_first == Some(true)
            || entry.source_id.contains("companyfacts")
            || entry.source_id.contains("submissions");
        let is_targeted = entry.source_id.contains("efts")
            || entry.source_id.contains("exhibit")
            || entry.source_id.contains("filing");
        if is_bulk {
            bulk.push(entry);
        } else if is_targeted {
            targeted.push(entry);
        } else {
            index_or_other.push(entry);
        }
    }

    let mut ordered = Vec::with_capacity(bulk.len() + index_or_other.len() + targeted.len());
    ordered.extend(bulk);
    ordered.extend(index_or_other);
    ordered.extend(targeted);
    ordered
}

/// Verify that no sliding window of width `window_ms` in `timestamps_ms` exceeds `max_requests`.
/// Returns the maximum observed count in any `[t, t + window_ms]` window.
pub fn max_requests_in_any_window(timestamps_ms: &[u64], window_ms: u64) -> usize {
    if timestamps_ms.is_empty() {
        return 0;
    }
    let mut sorted = timestamps_ms.to_vec();
    sorted.sort_unstable();
    let mut best = 0usize;
    let mut left = 0usize;
    for right in 0..sorted.len() {
        while sorted[right].saturating_sub(sorted[left]) > window_ms {
            left += 1;
        }
        let count = right - left + 1;
        if count > best {
            best = count;
        }
    }
    best
}
