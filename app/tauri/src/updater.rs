//! Updates the app in place from its GitHub releases.
//!
//! The app looks at `latest.json` on the newest release (the endpoint and the
//! public key are in `tauri.conf.json`), downloads the new version when asked,
//! and swaps itself for it when the person chooses to restart. It never
//! downloads or restarts on its own. The updater plugin refuses any download
//! that isn't signed with the project's key.
//!
//! Every window follows along through `updater://state`, which carries an
//! [`UpdateState`] whenever it changes.

use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tauri_plugin_updater::{Update, UpdaterExt};

pub const STATE_EVENT: &str = "updater://state";

const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// How soon to look again when a check failed, as when the Mac is offline.
const RETRY_AFTER: Duration = Duration::from_secs(60 * 60);
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    /// Nothing is known yet.
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    /// Downloaded and verified; waiting for the person to restart.
    Ready,
    Installing,
    CheckFailed,
    DownloadFailed,
    InstallFailed,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    pub status: Status,
    /// The new version, once one was found.
    pub version: Option<String>,
    /// Size of the download in bytes, when known.
    pub size: Option<u64>,
    pub received: u64,
}

impl UpdateState {
    /// Whether a check may replace what is shown. It must not disturb an update
    /// that is being downloaded or is waiting for a restart.
    fn can_check(&self) -> bool {
        !matches!(
            self.status,
            Status::Checking
                | Status::Downloading
                | Status::Ready
                | Status::Installing
                | Status::InstallFailed
        )
    }

    fn can_download(&self) -> bool {
        matches!(self.status, Status::Available | Status::DownloadFailed)
    }

    fn can_restart(&self) -> bool {
        matches!(self.status, Status::Ready | Status::InstallFailed)
    }

    fn found(version: String, size: Option<u64>) -> Self {
        Self {
            status: Status::Available,
            version: Some(version),
            size,
            received: 0,
        }
    }

    /// Adds a downloaded chunk. Returns whether the shown percentage moved, so
    /// that windows get about a hundred updates and not thousands.
    fn add_chunk(&mut self, chunk: usize, total: Option<u64>) -> bool {
        let before = self.percent();
        self.size = total.or(self.size);
        self.received += chunk as u64;
        self.percent() != before
    }

    fn percent(&self) -> u64 {
        match self.size {
            Some(size) if size > 0 => (self.received * 100 / size).min(100),
            // Without a size, count in steps of 100 kB.
            _ => self.received / 100_000,
        }
    }
}

#[derive(Default)]
struct Inner {
    state: UpdateState,
    update: Option<Update>,
    bytes: Option<Vec<u8>>,
    download: Option<JoinHandle<()>>,
    /// Goes up with every download and cancel, so that a download that was
    /// cancelled as it finished can't report back.
    attempt: u64,
    auto: bool,
    next_check: Option<Instant>,
}

#[derive(Default)]
pub struct Updates(Mutex<Inner>);

impl Updates {
    fn with<T>(&self, f: impl FnOnce(&mut Inner) -> T) -> T {
        f(&mut self.0.lock().expect("updater lock poisoned"))
    }
}

/// Changes the state and tells every window.
fn change<R: Runtime>(app: &AppHandle<R>, f: impl FnOnce(&mut Inner)) {
    let state = app.state::<Updates>().with(|inner| {
        f(inner);
        inner.state.clone()
    });
    let _ = app.emit(STATE_EVENT, state);
}

/// Starts the clock for the daily check. It does nothing until the main window
/// has said whether automatic checks are on.
pub fn setup<R: Runtime>(app: &AppHandle<R>) {
    app.manage(Updates::default());

    #[cfg(feature = "update-test")]
    test_run(app.clone());

    let app = app.clone();
    thread::Builder::new()
        .name("updates".into())
        .spawn(move || loop {
            thread::sleep(Duration::from_secs(5));
            let due = app.state::<Updates>().with(|inner| {
                inner.auto
                    && inner.state.can_check()
                    && inner.next_check.map_or(true, |at| Instant::now() >= at)
            });
            if due {
                let ok = tauri::async_runtime::block_on(check(&app, false));
                let wait = if ok { CHECK_EVERY } else { RETRY_AFTER };
                app.state::<Updates>()
                    .with(|inner| inner.next_check = Some(Instant::now() + wait));
            }
        })
        .expect("failed to start updates thread");
}

async fn find<R: Runtime>(app: &AppHandle<R>) -> tauri_plugin_updater::Result<Option<Update>> {
    app.updater_builder()
        .timeout(CHECK_TIMEOUT)
        .build()?
        .check()
        .await
}

/// Looks for a newer version. Only a check the person asked for shows that it is
/// running or that it failed. Returns whether GitHub could be reached.
async fn check<R: Runtime>(app: &AppHandle<R>, asked: bool) -> bool {
    let allowed = app.state::<Updates>().with(|inner| inner.state.can_check());
    if !allowed {
        return true;
    }
    if asked {
        change(app, |inner| inner.state.status = Status::Checking);
    }

    let result = find(app).await;
    let ok = result.is_ok();
    if let Err(e) = &result {
        eprintln!("Could not check for updates: {e}");
    }
    change(app, |inner| {
        // Something else may have started while GitHub was answering.
        if !(inner.state.can_check() || (asked && inner.state.status == Status::Checking)) {
            return;
        }
        match result {
            Ok(Some(mut update)) => {
                let size = update.raw_json.get("size").and_then(|s| s.as_u64());
                inner.state = UpdateState::found(update.version.clone(), size);
                // The time limit is for the check; a slow download may take longer.
                update.timeout = None;
                inner.update = Some(update);
            }
            Ok(None) => {
                inner.state = UpdateState {
                    status: Status::UpToDate,
                    ..Default::default()
                };
                inner.update = None;
            }
            Err(_) if asked => {
                inner.state = UpdateState {
                    status: Status::CheckFailed,
                    ..Default::default()
                };
                inner.update = None;
            }
            Err(_) => {}
        }
    });
    ok
}

async fn download<R: Runtime>(app: AppHandle<R>, update: Update, attempt: u64) {
    let progress = app.clone();
    let result = update
        .download(
            move |chunk, total| {
                let updates = progress.state::<Updates>();
                let moved = updates.with(|inner| {
                    (inner.attempt == attempt && inner.state.add_chunk(chunk, total))
                        .then(|| inner.state.clone())
                });
                if let Some(state) = moved {
                    let _ = progress.emit(STATE_EVENT, state);
                }
            },
            || {},
        )
        .await;
    if let Err(e) = &result {
        eprintln!("Could not download the update: {e}");
    }
    change(&app, |inner| {
        if inner.attempt != attempt {
            return;
        }
        inner.download = None;
        match result {
            Ok(bytes) => {
                inner.bytes = Some(bytes);
                inner.state.status = Status::Ready;
            }
            Err(_) => inner.state.status = Status::DownloadFailed,
        }
    });
}

#[tauri::command]
pub fn update_get_state(updates: State<'_, Updates>) -> UpdateState {
    updates.with(|inner| inner.state.clone())
}

/// Turns the daily check on or off. Turning it on checks within seconds.
#[tauri::command]
pub fn update_set_auto(auto: bool, updates: State<'_, Updates>) {
    updates.with(|inner| inner.auto = auto);
}

#[tauri::command]
pub async fn update_check<R: Runtime>(app: AppHandle<R>) {
    check(&app, true).await;
}

#[tauri::command]
pub fn update_download<R: Runtime>(app: AppHandle<R>) {
    change(&app, |inner| {
        let Some(update) = inner.update.clone().filter(|_| inner.state.can_download()) else {
            return;
        };
        inner.attempt += 1;
        inner.state.status = Status::Downloading;
        inner.state.received = 0;
        let task = download(app.clone(), update, inner.attempt);
        inner.download = Some(tauri::async_runtime::spawn(task));
    });
}

#[tauri::command]
pub fn update_cancel<R: Runtime>(app: AppHandle<R>) {
    change(&app, |inner| {
        if inner.state.status != Status::Downloading {
            return;
        }
        inner.attempt += 1;
        if let Some(task) = inner.download.take() {
            task.abort();
        }
        inner.state.status = Status::Available;
        inner.state.received = 0;
    });
}

/// Swaps the app for the downloaded version and opens it. A running focus is
/// saved first and comes back paused.
#[tauri::command]
pub async fn update_restart<R: Runtime>(app: AppHandle<R>) {
    let mut job = None;
    change(&app, |inner| {
        if !inner.state.can_restart() {
            return;
        }
        if let (Some(update), Some(bytes)) = (inner.update.clone(), inner.bytes.take()) {
            inner.state.status = Status::Installing;
            job = Some((update, bytes));
        }
    });
    let Some((update, bytes)) = job else { return };

    match update.install(&bytes) {
        Ok(()) => {
            crate::timer::save_on_exit(&app);
            app.request_restart();
        }
        Err(e) => {
            eprintln!("Could not install the update: {e}");
            change(&app, |inner| {
                inner.bytes = Some(bytes);
                inner.state.status = Status::InstallFailed;
            });
        }
    }
}

/// Goes through a whole update by itself. Only for `update-test.sh` on CI: the
/// feature is never on in a build that people get.
#[cfg(feature = "update-test")]
fn test_run<R: Runtime>(app: AppHandle<R>) {
    tauri::async_runtime::spawn(async move {
        check(&app, true).await;
        update_download(app.clone());
        loop {
            let state = update_get_state(app.state::<Updates>());
            println!("update-test: {state:?}");
            match state.status {
                Status::Downloading => {}
                Status::Ready => return update_restart(app).await,
                _ => return,
            }
            let _ = tauri::async_runtime::spawn_blocking(|| {
                thread::sleep(Duration::from_millis(200))
            })
            .await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_status(status: Status) -> UpdateState {
        UpdateState {
            status,
            ..Default::default()
        }
    }

    #[test]
    fn a_check_never_disturbs_an_update_in_progress() {
        for status in [Status::Downloading, Status::Ready, Status::Installing] {
            assert!(!with_status(status).can_check(), "{status:?}");
        }
        for status in [Status::Idle, Status::UpToDate, Status::Available, Status::CheckFailed] {
            assert!(with_status(status).can_check(), "{status:?}");
        }
    }

    #[test]
    fn failed_steps_can_be_tried_again() {
        assert!(with_status(Status::DownloadFailed).can_download());
        assert!(with_status(Status::InstallFailed).can_restart());
        assert!(!with_status(Status::Downloading).can_download());
        assert!(!with_status(Status::Available).can_restart());
    }

    #[test]
    fn progress_is_sent_once_per_percent() {
        let mut state = UpdateState::found("1.14.0".into(), Some(1000));
        assert!(!state.add_chunk(5, None));
        assert!(state.add_chunk(5, None));
        assert!(state.add_chunk(990, Some(1000)));
        assert_eq!((state.received, state.percent()), (1000, 100));
    }

    #[test]
    fn progress_without_a_known_size_still_moves() {
        let mut state = UpdateState::found("1.14.0".into(), None);
        assert!(!state.add_chunk(60_000, None));
        assert!(state.add_chunk(60_000, None));
    }

    #[test]
    fn windows_get_the_state_in_the_form_they_expect() {
        let state = UpdateState::found("1.14.0".into(), Some(10));
        assert_eq!(
            serde_json::to_value(state).unwrap(),
            serde_json::json!({
                "status": "available", "version": "1.14.0", "size": 10, "received": 0
            })
        );
        assert_eq!(serde_json::to_value(Status::DownloadFailed).unwrap(), "downloadFailed");
    }
}
