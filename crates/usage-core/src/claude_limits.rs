//! Claude's 5h, weekly and weekly Fable limits. Three passive sources that
//! never touch Claude login data; per window the newest reading wins:
//!
//! - T3 Code's provider logs (`t3.rs`): the Claude Agent SDK's
//!   `rate_limit_event`, while Claude works in T3 Code.
//! - Claude Code's status line (`claude_code.rs`): `rate_limits` from the CLI
//!   in any terminal (iTerm2, Terminal, …), once connected in Settings.
//! - Claude Code's global config (`claude_config.rs`): the limits Claude Code
//!   caches for itself about every 10 minutes while it runs anywhere. The
//!   weekly Fable limit comes from here (and from T3 Code when the SDK sends
//!   its `seven_day_overage_included` window).
//!
//! ```text
//!  every 5 s ─┬▶ t3::Tail::poll          (appended log lines)   ─┐ each new
//!             ├▶ claude_code::Records    (one file per session) ─┤ reading
//!             └▶ claude_config::ConfigFile (on change)          ─┴▶ Update::ClaudeLimits
//! ```
//!
//! Window states (the readings are passive, so time alone never ages them):
//! Known until Claude work no source reported shows up in the JSONL more than
//! 15 min after the reading (the value may be higher) → Stale. Work in T3 Code
//! does not count for up to 5 h: the SDK sends `rate_limit_event` only when the
//! numbers change, so its silence means they still hold. Once `resetsAt`
//! passes: Known 0 % when there was no Claude work since the reset, AfterReset
//! otherwise.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::claude_code::Records;
use crate::claude_config::ConfigFile;
use crate::codex::governing;
use crate::diag::Diag;
use crate::model::{LimitWindow, LimitsState, Provider, ProviderLimits, WindowKind, WindowState};
use crate::t3::Tail;
use crate::{Clock, CoreMsg, Update};

const POLL: Duration = Duration::from_secs(5);
const STEP: Duration = Duration::from_millis(250);
/// Claude work this long after the reading happened where no source reports
/// limits.
pub(crate) const STALE_AFTER_WORK: i64 = 15 * 60;
/// How long T3 Code may work without a new event before its silence stops
/// meaning "unchanged": a 5h window ends within this time, which changes the
/// numbers, so a longer silence is a source that no longer reports.
const T3_SILENCE_MAX: i64 = 5 * 3600;
/// `entrypoint` of T3 Code's sessions in the JSONL. Older T3 Code versions
/// wrote the generic `sdk-ts`, which any other SDK app writes as well.
const T3_ENTRYPOINT: &str = "t3-code";
const WEEK: i64 = 7 * 86_400;

pub(crate) const NOTE_OFF: &str = "limity Claude: připoj Claude Code v Nastavení";
/// Label of the weekly Fable window (Claude Code calls it "Fable limit").
pub(crate) const FABLE_LABEL: &str = "Fable";

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClaudeWindow {
    /// 0..100
    pub percent: f64,
    pub resets_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClaudeReading {
    /// When the numbers were current (epoch s).
    pub at: i64,
    pub five_hour: Option<ClaudeWindow>,
    pub seven_day: Option<ClaudeWindow>,
    /// Weekly limit of Fable alone; only some plans have one and only Claude
    /// Code's cache and the SDK's `seven_day_overage_included` report it.
    pub fable: Option<ClaudeWindow>,
}

impl ClaudeReading {
    /// Carries the 5h or weekly window (a reading may hold only Fable).
    pub(crate) fn has_main(&self) -> bool {
        self.five_hour.is_some() || self.seven_day.is_some()
    }
}

/// Per source: T3 Code's log folder, Claude Code's status line folder.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Sources {
    pub t3: bool,
    pub code: bool,
}

impl Sources {
    fn any(self) -> bool {
        self.t3 || self.code
    }
}

/// Newest Claude work in the JSONL (epoch s), any model unless noted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Work {
    pub last: Option<i64>,
    /// Outside T3 Code.
    pub outside_t3: Option<i64>,
    /// Fable models only.
    pub fable: Option<i64>,
}

/// Work T3 Code ran, and so reports itself.
pub(crate) fn is_t3_work(entrypoint: &str) -> bool {
    entrypoint == T3_ENTRYPOINT
}

/// Why a reading no longer holds for sure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outdated {
    /// Claude worked where no source reports limits.
    WorkedElsewhere,
    /// Claude works in T3 Code, but its limits stopped coming.
    T3Silent,
}

const NOTE_T3_SILENT: &str = "T3 Code přestal hlásit limity Claude";

fn note_waiting(available: Sources) -> &'static str {
    match (available.code, available.t3) {
        (true, true) => "limity Claude se ukážou po další odpovědi v Claude Code nebo T3 Code",
        (true, false) => "limity Claude se ukážou po další odpovědi v Claude Code",
        _ => "limity Claude se ukážou po další zprávě v T3 Code",
    }
}

fn note_stale(available: Sources) -> &'static str {
    match (available.code, available.t3) {
        (true, true) => "Claude od té doby běžel mimo terminál i T3 Code",
        (true, false) => "Claude od té doby běžel mimo terminál",
        (false, true) => "Claude od té doby běžel mimo T3 Code",
        (false, false) => "Claude od té doby běžel jinde",
    }
}

// ---------------------------------------------------------------- thread

pub(crate) struct ClaudeLimitsThread {
    pub t3_dir: Option<PathBuf>,
    pub code_dir: Option<PathBuf>,
    /// Claude Code's `.claude.json` (`claude_config.rs`).
    pub config_file: Option<PathBuf>,
    pub core: Sender<CoreMsg>,
    /// Any message polls right away (manual refresh, Claude Code connected).
    pub wake: Receiver<()>,
    pub stop: Arc<AtomicBool>,
    pub clock: Clock,
    pub diag: Diag,
}

impl ClaudeLimitsThread {
    pub(crate) fn spawn(self) -> JoinHandle<()> {
        std::thread::Builder::new()
            .name("usage-claude-limits".into())
            .spawn(move || self.run())
            .expect("spawn Claude limits reader")
    }

    fn run(self) {
        let mut tail = Tail::default();
        let mut records = Records::default();
        let mut config = ConfigFile::default();
        // Per source the newest `at` already sent: each source goes to the
        // core on its own, which keeps the newest per window (only some
        // sources know Fable).
        let mut sent_at: [Option<i64>; 3] = [None; 3];
        let mut sent_sources: Option<Sources> = None;
        let present = |dir: &Option<PathBuf>| dir.as_deref().is_some_and(Path::is_dir);
        loop {
            let now = (self.clock)();
            let sources = Sources {
                t3: present(&self.t3_dir),
                code: present(&self.code_dir),
            };
            let found = [
                self.t3_dir.as_deref().filter(|_| sources.t3).and_then(|d| tail.poll(d, now, &self.diag)),
                self.code_dir.as_deref().filter(|_| sources.code).and_then(|d| records.newest(d)),
                self.config_file.as_deref().and_then(|f| config.poll(f)),
            ];
            let mut readings = Vec::new();
            for (sent, reading) in sent_at.iter_mut().zip(found) {
                if let Some(r) = reading.filter(|r| sent.is_none_or(|t| r.at > t)) {
                    *sent = Some(r.at);
                    readings.push(r);
                }
            }
            if !readings.is_empty() || sent_sources != Some(sources) {
                sent_sources = Some(sources);
                if self
                    .core
                    .send(CoreMsg::Update(Update::ClaudeLimits { sources, readings }))
                    .is_err()
                {
                    return;
                }
            }
            let mut waited = Duration::ZERO;
            while waited < POLL {
                if self.stop.load(Ordering::Relaxed) {
                    return;
                }
                match self.wake.recv_timeout(STEP) {
                    Ok(()) => break,
                    Err(RecvTimeoutError::Timeout) => waited += STEP,
                    // The core is gone; keep honouring `stop` with plain sleeps.
                    Err(RecvTimeoutError::Disconnected) => {
                        std::thread::sleep(STEP);
                        waited += STEP;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- view

/// What the core knows about Claude's limits.
#[derive(Debug, Clone, Default)]
pub(crate) struct ClaudeLimitsView {
    /// Sources present right now (T3 Code installed, Claude Code connected).
    pub available: Sources,
    /// Newest reading of the 5h and weekly windows (its `fable` is unused).
    pub reading: Option<ClaudeReading>,
    /// Newest weekly Fable window and when it was current; it may come from
    /// another source and time than `reading`.
    pub fable: Option<(i64, ClaudeWindow)>,
}

impl ClaudeLimitsView {
    /// Keeps what is newer than what the view has, per window group.
    /// Returns (5h and week changed, Fable changed).
    pub(crate) fn take(&mut self, r: ClaudeReading) -> (bool, bool) {
        let fable = match &r.fable {
            Some(w) if self.fable.as_ref().is_none_or(|(at, _)| r.at > *at) => {
                self.fable = Some((r.at, w.clone()));
                true
            }
            _ => false,
        };
        let main = r.has_main() && self.reading.as_ref().is_none_or(|old| r.at > old.at);
        if main {
            self.reading = Some(r);
        }
        (main, fable)
    }

    /// Does Claude work after a reading from `at` leave it in doubt?
    fn outdated(&self, at: i64, work: Work) -> Option<Outdated> {
        let later = |t: Option<i64>, by: i64| t.is_some_and(|t| t > at + by);
        // Without T3 Code's logs nobody vouches for the work done in it.
        let elsewhere = if self.available.t3 { work.outside_t3 } else { work.last };
        if later(elsewhere, STALE_AFTER_WORK) {
            Some(Outdated::WorkedElsewhere)
        } else if later(work.last, T3_SILENCE_MAX) {
            Some(Outdated::T3Silent)
        } else {
            None
        }
    }

    pub(crate) fn provider_limits(&self, now: i64, work: Work) -> ProviderLimits {
        let Some(r) = &self.reading else {
            let waiting = self.available.any();
            return ProviderLimits {
                provider: Provider::Claude,
                state: if waiting { LimitsState::Unknown } else { LimitsState::Off },
                governing: None,
                windows: if waiting {
                    vec![unknown(WindowKind::FiveHour, "5h"), unknown(WindowKind::Week, "týden")]
                } else {
                    Vec::new()
                },
                note: Some(if waiting { note_waiting(self.available) } else { NOTE_OFF }.into()),
            };
        };
        let outdated = self.outdated(r.at, work);
        let stale = outdated.is_some();
        let mut windows = vec![
            claude_window(WindowKind::FiveHour, "5h", r.five_hour.as_ref(), r.at, now, work.last, stale),
            claude_window(WindowKind::Week, "týden", r.seven_day.as_ref(), r.at, now, work.last, stale),
        ];
        // Below the weekly window; never governs mood or tray (only Fable work
        // counts toward it). T3 Code's events rarely carry this window, so its
        // silence says nothing here: any Fable work ages the reading.
        if let Some((at, w)) = &self.fable {
            let stale = work.fable.is_some_and(|t| t > at + STALE_AFTER_WORK);
            windows.push(claude_window(WindowKind::WeekModel, FABLE_LABEL, Some(w), *at, now, work.fable, stale));
        }
        let (state, governing) = governing(&windows);
        ProviderLimits {
            provider: Provider::Claude,
            state,
            governing,
            note: match state {
                LimitsState::Stale if outdated == Some(Outdated::T3Silent) => Some(NOTE_T3_SILENT.into()),
                LimitsState::Stale => Some(note_stale(self.available).into()),
                LimitsState::Unknown => Some(note_waiting(self.available).into()),
                _ => None,
            },
            windows,
        }
    }
}

fn unknown(kind: WindowKind, label: &str) -> LimitWindow {
    LimitWindow {
        kind,
        label: label.into(),
        percent: None,
        resets_at: None,
        fetched_at: None,
        state: WindowState::Unknown,
    }
}

/// `stale`: work since the reading leaves it in doubt (matters until the reset).
fn claude_window(
    kind: WindowKind,
    label: &str,
    w: Option<&ClaudeWindow>,
    at: i64,
    now: i64,
    last_work: Option<i64>,
    stale: bool,
) -> LimitWindow {
    let Some(w) = w else {
        return LimitWindow {
            fetched_at: Some(at),
            ..unknown(kind, label)
        };
    };
    if let Some(reset) = w.resets_at.filter(|r| now >= *r) {
        if last_work.is_none_or(|t| t < reset) {
            // Rolled over and nothing used since: empty. The weekly window
            // keeps its fixed schedule; the 5h one starts with the next message.
            let weekly = matches!(kind, WindowKind::Week | WindowKind::WeekModel);
            let next = weekly.then(|| reset + ((now - reset) / WEEK + 1) * WEEK);
            return LimitWindow {
                kind,
                label: label.into(),
                percent: Some(0.0),
                resets_at: next,
                fetched_at: Some(at),
                state: WindowState::Known,
            };
        }
        return LimitWindow {
            kind,
            label: label.into(),
            percent: None,
            resets_at: Some(reset),
            fetched_at: Some(at),
            state: WindowState::AfterReset,
        };
    }
    LimitWindow {
        kind,
        label: label.into(),
        percent: Some(w.percent),
        resets_at: w.resets_at,
        fetched_at: Some(at),
        state: if stale { WindowState::Stale } else { WindowState::Known },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 1_793_200_000;
    const T3_ONLY: Sources = Sources { t3: true, code: false };

    /// Newest work was outside T3 Code (a terminal, Claude Desktop, …).
    fn elsewhere(t: i64) -> Work {
        Work { last: Some(t), outside_t3: Some(t), fable: None }
    }

    /// Newest work was in T3 Code, none anywhere else.
    fn in_t3(t: i64) -> Work {
        Work { last: Some(t), ..Work::default() }
    }

    fn reading(at: i64, five: f64, reset5: i64, week: f64, reset7: i64) -> ClaudeReading {
        ClaudeReading {
            at,
            five_hour: Some(ClaudeWindow {
                percent: five,
                resets_at: Some(reset5),
            }),
            seven_day: Some(ClaudeWindow {
                percent: week,
                resets_at: Some(reset7),
            }),
            fable: None,
        }
    }

    fn view(available: Sources, r: ClaudeReading) -> ClaudeLimitsView {
        ClaudeLimitsView {
            available,
            reading: Some(r),
            fable: None,
        }
    }

    #[test]
    fn known_until_unreported_work_then_stale() {
        let v = view(T3_ONLY, reading(T, 42.0, T + 3600, 12.0, T + 86_400));
        let l = v.provider_limits(T + 600, elsewhere(T + 60));
        assert_eq!(l.state, LimitsState::Known);
        assert_eq!(l.governing, Some(42.0));
        assert_eq!(l.note, None);
        // Hours later with no Claude work at all: still known (passive source).
        assert_eq!(v.provider_limits(T + 3000, elsewhere(T)).state, LimitsState::Known);
        // Work 20 min after the reading that no source reported.
        let l = v.provider_limits(T + 1500, elsewhere(T + 1200));
        assert_eq!(l.state, LimitsState::Stale);
        assert_eq!(l.windows[0].state, WindowState::Stale);
        assert_eq!(l.note.as_deref(), Some("Claude od té doby běžel mimo T3 Code"));
        let both = view(Sources { t3: true, code: true }, reading(T, 42.0, T + 3600, 12.0, T + 86_400));
        assert_eq!(
            both.provider_limits(T + 1500, elsewhere(T + 1200)).note.as_deref(),
            Some("Claude od té doby běžel mimo terminál i T3 Code")
        );
    }

    #[test]
    fn work_in_t3_code_keeps_a_reading_it_did_not_change() {
        // 1 % at T, then an hour of light work in T3 Code: the SDK sends an
        // event only when the numbers change, so no event means still 1 %.
        let both = Sources { t3: true, code: true };
        let v = view(both, reading(T, 1.0, T + 4 * 3600, 0.0, T + 86_400));
        let l = v.provider_limits(T + 3700, in_t3(T + 3600));
        assert_eq!((l.state, l.governing, l.note.as_deref()), (LimitsState::Known, Some(1.0), None));
        assert!(l.windows.iter().all(|w| w.state == WindowState::Known));

        // Claude Desktop joined in 20 min after the reading: that one counts,
        // also with newer work in T3 Code.
        let mixed = Work { last: Some(T + 3600), outside_t3: Some(T + 1200), fable: None };
        let l = v.provider_limits(T + 3700, mixed);
        assert_eq!(l.state, LimitsState::Stale);
        assert_eq!(l.note.as_deref(), Some("Claude od té doby běžel mimo terminál i T3 Code"));
        // Desktop work from before the reading is already in it.
        let before = Work { last: Some(T + 3600), outside_t3: Some(T - 60), fable: None };
        assert_eq!(v.provider_limits(T + 3700, before).state, LimitsState::Known);

        // Without T3 Code's logs nobody reports that work.
        let gone = view(Sources { t3: false, code: true }, reading(T, 1.0, T + 4 * 3600, 0.0, T + 86_400));
        let l = gone.provider_limits(T + 3700, in_t3(T + 3600));
        assert_eq!(l.state, LimitsState::Stale);
        assert_eq!(l.note.as_deref(), Some("Claude od té doby běžel mimo terminál"));
    }

    #[test]
    fn t3_code_silent_past_a_whole_5h_window_no_longer_vouches() {
        let v = view(T3_ONLY, reading(T, 60.0, T + 3 * 3600, 30.0, T + 3 * 86_400));
        // Work after the 5h reset without an event: 5h unknown, the week holds.
        let l = v.provider_limits(T + 4 * 3600, in_t3(T + 4 * 3600 - 60));
        assert_eq!(l.windows[0].state, WindowState::AfterReset);
        assert_eq!((l.windows[1].state, l.state), (WindowState::Known, LimitsState::Known));
        // Beyond 5 h the numbers must have changed: T3 Code stopped reporting.
        let l = v.provider_limits(T + 6 * 3600, in_t3(T + 6 * 3600 - 60));
        assert_eq!((l.windows[1].state, l.state), (WindowState::Stale, LimitsState::Stale));
        assert_eq!(l.note.as_deref(), Some("T3 Code přestal hlásit limity Claude"));
    }

    #[test]
    fn only_t3_codes_own_sessions_are_its_work() {
        assert!(is_t3_work("t3-code"));
        for other in ["cli", "claude-desktop", "sdk-ts", "sdk-cli", "unknown", ""] {
            assert!(!is_t3_work(other), "{other}");
        }
    }

    #[test]
    fn after_reset_is_empty_without_work_and_unknown_with_it() {
        let v = view(T3_ONLY, reading(T, 80.0, T + 3600, 30.0, T + 86_400));
        let quiet = v.provider_limits(T + 4000, elsewhere(T));
        assert_eq!(quiet.windows[0].state, WindowState::Known);
        assert_eq!(quiet.windows[0].percent, Some(0.0));
        assert_eq!(quiet.windows[0].resets_at, None, "5h starts with the next message");
        assert_eq!(quiet.governing, Some(30.0));

        let busy = v.provider_limits(T + 4000, elsewhere(T + 3700));
        assert_eq!(busy.windows[0].state, WindowState::AfterReset);
        assert_eq!(busy.windows[0].percent, None);

        // The weekly window keeps its schedule.
        let later = v.provider_limits(T + 86_400 + 10, elsewhere(T));
        assert_eq!(later.windows[1].percent, Some(0.0));
        assert_eq!(later.windows[1].resets_at, Some(T + 86_400 + WEEK));
    }

    #[test]
    fn no_source_is_off_and_waiting_names_the_sources() {
        let none = ClaudeLimitsView::default().provider_limits(T, Work::default());
        assert_eq!(none.state, LimitsState::Off);
        assert_eq!(none.note.as_deref(), Some(NOTE_OFF));
        assert!(none.windows.is_empty());

        let waiting = |available| {
            ClaudeLimitsView {
                available,
                reading: None,
                fable: None,
            }
            .provider_limits(T, Work::default())
        };
        let t3 = waiting(T3_ONLY);
        assert_eq!(t3.state, LimitsState::Unknown);
        assert_eq!(t3.windows.len(), 2);
        assert_eq!(t3.note.as_deref(), Some("limity Claude se ukážou po další zprávě v T3 Code"));
        let code = waiting(Sources { t3: false, code: true });
        assert_eq!(code.state, LimitsState::Unknown);
        assert_eq!(code.note.as_deref(), Some("limity Claude se ukážou po další odpovědi v Claude Code"));
    }

    fn fable(percent: f64, resets_at: i64) -> Option<ClaudeWindow> {
        Some(ClaudeWindow {
            percent,
            resets_at: Some(resets_at),
        })
    }

    #[test]
    fn fable_stays_from_an_older_source_while_a_newer_one_brings_5h_and_week() {
        let mut v = ClaudeLimitsView::default();
        // Claude Code's cache at T knows Fable; the status line at T + 60 does not.
        let cache = ClaudeReading {
            fable: fable(12.0, T + 86_400),
            ..reading(T, 30.0, T + 3600, 20.0, T + 86_400)
        };
        assert_eq!(v.take(cache), (true, true));
        assert_eq!(v.take(reading(T + 60, 31.0, T + 3600, 21.0, T + 86_400)), (true, false));
        // An older reading changes nothing; a Fable-only one (SDK event) only Fable.
        assert_eq!(v.take(reading(T + 30, 1.0, T + 3600, 1.0, T + 86_400)), (false, false));
        let only_fable = ClaudeReading {
            at: T + 90,
            five_hour: None,
            seven_day: None,
            fable: fable(14.0, T + 86_400),
        };
        assert_eq!(v.take(only_fable), (false, true));

        let l = v.provider_limits(T + 120, elsewhere(T + 100));
        assert_eq!(l.windows.len(), 3);
        assert_eq!(l.windows[1].percent, Some(21.0));
        let f = &l.windows[2];
        assert_eq!((f.kind, f.label.as_str(), f.percent, f.fetched_at), (WindowKind::WeekModel, "Fable", Some(14.0), Some(T + 90)));
        assert_eq!(l.governing, Some(31.0), "Fable never governs");
    }

    #[test]
    fn fable_goes_stale_and_resets_only_with_fable_work() {
        let v = ClaudeLimitsView {
            available: T3_ONLY,
            reading: Some(reading(T, 10.0, T + 3600, 10.0, T + 86_400)),
            fable: Some((T, ClaudeWindow { percent: 95.0, resets_at: Some(T + 86_400) })),
        };
        // Opus work an hour later does not age Fable, Fable work does.
        let fable_of = |now, fable| v.provider_limits(now, Work { fable, ..in_t3(T + 3000) }).windows[2].clone();
        assert_eq!(fable_of(T + 3600, Some(T + 60)).state, WindowState::Known);
        assert_eq!(fable_of(T + 3600, Some(T + 1200)).state, WindowState::Stale);
        // Past the reset: empty and on schedule without Fable work, unknown with it.
        let quiet = fable_of(T + 86_400 + 10, Some(T));
        assert_eq!((quiet.state, quiet.percent, quiet.resets_at), (WindowState::Known, Some(0.0), Some(T + 86_400 + WEEK)));
        assert_eq!(fable_of(T + 86_400 + 10, Some(T + 86_400 + 5)).state, WindowState::AfterReset);
    }
}
