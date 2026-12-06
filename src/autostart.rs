//! Starting ZapFast when the person logs in, through fastframe-autostart: in
//! the tray when "Start minimized" is on, with its window otherwise.
//!
//! The platform's own login-item record is the only state: Settings reads it
//! back rather than keeping a copy that could disagree with it. Every read and
//! change may block (`SMAppService`, the registry, the Flatpak portal, which can
//! ask the person first), so each runs on a thread of its own.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};

use fastframe_autostart::{Autostart, Start, State};

fn autostart() -> Autostart {
    Autostart::new("zapfast", "ZapFast")
}

/// How ZapFast starts at login for the "Start minimized" setting.
fn start(minimized: bool) -> Start {
    if minimized {
        Start::Hidden
    } else {
        Start::Window
    }
}

/// What a finished read or change found.
#[derive(Debug)]
pub struct Outcome {
    /// The login item as the platform has it now, or why it could not be
    /// changed.
    pub state: Result<State, String>,
    /// Whether the person asked for the change, rather than a read at start.
    pub changed: bool,
}

/// The one read or change of the login item in flight.
#[derive(Default)]
pub struct LoginItem {
    job: Option<Receiver<Outcome>>,
}

impl LoginItem {
    /// Reads the login item, after moving an older macOS registration over.
    /// A registered one is written again so its command follows "Start
    /// minimized" (including entries saved before that option) and, outside
    /// macOS, where `SMAppService` keeps the bundle's own, a moved executable.
    pub fn read(&mut self, minimized: bool, wake: impl Fn() + Send + 'static) {
        self.spawn(
            move || {
                #[cfg(target_os = "macos")]
                move_launch_agent(minimized);
                let autostart = autostart();
                let state = autostart.state();
                let wanted = start(minimized);
                let stale = state
                    .start()
                    .is_some_and(|start| cfg!(not(target_os = "macos")) || start != wanted);
                let state = if stale {
                    autostart.set(Some(wanted)).unwrap_or_else(|error| {
                        log::warn!("could not update the login item: {error}");
                        state
                    })
                } else {
                    state
                };
                Outcome {
                    state: Ok(state),
                    changed: false,
                }
            },
            wake,
        );
    }

    /// Starts ZapFast at login, in the tray when `minimized`, or stops it.
    pub fn set(&mut self, enabled: bool, minimized: bool, wake: impl Fn() + Send + 'static) {
        self.spawn(
            move || Outcome {
                state: autostart()
                    .set(enabled.then(|| start(minimized)))
                    .map_err(|error| error.to_string()),
                changed: true,
            },
            wake,
        );
    }

    fn spawn(
        &mut self,
        work: impl FnOnce() -> Outcome + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) {
        let (sender, receiver) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("login-item".into())
            .spawn(move || {
                let _ = sender.send(work());
                wake();
            });
        match spawned {
            Ok(_) => self.job = Some(receiver),
            Err(error) => log::warn!("could not read the login item: {error}"),
        }
    }

    /// The finished read or change, once.
    pub fn poll(&mut self) -> Option<Outcome> {
        match self.job.as_ref()?.try_recv() {
            Ok(outcome) => {
                self.job = None;
                Some(outcome)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.job = None;
                None
            }
        }
    }
}

/// The Settings switch for `state`: hidden where ZapFast cannot start at
/// login, on for a registration awaiting approval.
pub fn switch(state: State) -> Option<bool> {
    match state {
        State::Unsupported => None,
        State::Off => Some(false),
        State::On(_) | State::NeedsApproval(_) => Some(true),
        _ => None,
    }
}

/// The file to start: an AppImage runs from a temporary mount, so its own
/// path is the stable one.
pub(crate) fn executable() -> Option<PathBuf> {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
}

/// Quotes a path for a desktop entry's `Exec` key.
#[cfg(target_os = "linux")]
pub(crate) fn exec_quote(path: &str) -> String {
    let mut quoted = String::from("\"");
    for character in path.chars() {
        if matches!(character, '"' | '`' | '$' | '\\') {
            quoted.push('\\');
        }
        if character == '%' {
            quoted.push('%');
        }
        quoted.push(character);
    }
    quoted.push('"');
    quoted
}

/// Registers the login item that ZapFast's own code kept in
/// `~/Library/LaunchAgents` through `SMAppService` instead, and deletes the
/// old file once that worked.
#[cfg(target_os = "macos")]
fn move_launch_agent(minimized: bool) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let old = std::path::Path::new(&home).join("Library/LaunchAgents/me.paolino.zapfast.plist");
    if !old.is_file() {
        return;
    }
    match autostart().set(Some(start(minimized))) {
        Ok(_) => {
            if let Err(error) = std::fs::remove_file(&old) {
                log::warn!("could not remove the old login item: {error}");
            }
        }
        Err(error) => log::info!("the old login item stays: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_switch_shows_only_where_zapfast_can_start_at_login() {
        assert_eq!(switch(State::Unsupported), None);
        assert_eq!(switch(State::Off), Some(false));
        assert_eq!(switch(State::On(Start::Hidden)), Some(true));
        assert_eq!(switch(State::NeedsApproval(Start::Hidden)), Some(true));
        assert_eq!(switch(State::On(Start::Window)), Some(true));
    }

    #[test]
    fn start_minimized_picks_the_tray() {
        assert_eq!(start(true), Start::Hidden);
        assert_eq!(start(false), Start::Window);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn exec_quote_escapes_a_desktop_entry_path() {
        assert_eq!(
            exec_quote("/opt/Zap Fast/100%/zap\"fast"),
            "\"/opt/Zap Fast/100%%/zap\\\"fast\""
        );
    }
}
