//! Why Play stopped, how long it took to start, and why RushStudio closed
//! while a game was running. All three are said in the Output, so nobody has to
//! guess, and an AI app gets them from `check_progress`.
//!
//! While a game runs, a small file says so. It is deleted when Play stops. If
//! it is still there at the next start, RushStudio was closed in between, and
//! on Android 11 and later the system says why (memory, a crash, a swipe).

use std::path::PathBuf;
use std::time::{Duration as StdDuration, SystemTime, UNIX_EPOCH};

use rustudio_core::load_trace;
use rustudio_core::time::{Duration, Instant};
use serde_json::{json, Value};

use crate::app::Editor;

/// Starts quicker than this need no report.
const SLOW_START: f32 = 5.0;
/// How long the card about a failed start stays.
pub const FAILED_SHOWS: Duration = Duration::from_secs(60);

/// What ended a session. The player's own reasons come as these words too
/// (`Game::stop_why`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    You,
    /// Over MCP.
    AiApp,
    /// Leave in the game's own menu.
    Left,
    /// `StudioTestService:EndTest`.
    TestEnded,
    Crashed,
    /// Another place, or back to Home.
    PlaceChanged,
}

impl Why {
    pub fn words(self) -> &'static str {
        match self {
            Why::You => "you pressed Stop",
            Why::AiApp => "an AI app stopped it over MCP",
            Why::Left => "someone pressed Leave in the game's menu",
            Why::TestEnded => "a script ended the test (StudioTestService:EndTest)",
            Why::Crashed => "the running game crashed. RushStudio kept your project",
            Why::PlaceChanged => "the project was closed or another one was opened",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Why::You => "person",
            Why::AiApp => "ai_app",
            Why::Left => "left_in_game",
            Why::TestEnded => "test_ended",
            Why::Crashed => "crash",
            Why::PlaceChanged => "place_changed",
        }
    }
    fn of_player(k: &str) -> Option<Why> {
        Some(match k {
            "left" => Why::Left,
            "test_ended" => Why::TestEnded,
            "crashed" => Why::Crashed,
            _ => return None,
        })
    }
}

#[derive(Default)]
pub struct PlayWatch {
    /// Set by whoever is about to stop Play.
    pub why: Option<Why>,
    running: Option<(Instant, u64)>,
    starting: bool,
    /// Cancelled by the person: no failure.
    pub cancelled: bool,
    pub failed: Option<Instant>,
    /// The bar without a start behind it (`rush::show`).
    pub show_bar: bool,
    last: Option<Value>,
    looked: bool,
}

impl PlayWatch {
    pub fn told(&self) -> Option<Value> {
        self.last.clone()
    }
}

fn span(d: Duration) -> String {
    let s = d.as_secs();
    match s {
        0..=59 => format!("{s} s"),
        60..=3599 => format!("{} min {} s", s / 60, s % 60),
        _ => format!("{} h {} min", s / 3600, s % 3600 / 60),
    }
}

/// "Play took 48 s to start in a game of 18,252 objects. Longest: …"
fn start_report(took: f32, steps: &[(&'static str, f32)], objects: usize) -> String {
    let mut long: Vec<_> = steps.iter().filter(|s| s.1 >= 0.5).collect();
    long.sort_by(|a, b| b.1.total_cmp(&a.1));
    let objects = if objects > 999 { format!("{},{:03}", objects / 1000, objects % 1000) } else { objects.to_string() };
    let longest = long.iter().take(3).map(|(s, t)| format!("{} {t:.1} s", s.to_lowercase())).collect::<Vec<_>>().join(", ");
    let longest = if longest.is_empty() { String::new() } else { format!(" The longest steps: {longest}.") };
    format!("Play took {took:.1} s to start, with {objects} objects in the game.{longest}")
}

fn marker() -> PathBuf {
    rustudio_core::paths::state().join("play-running.txt")
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(StdDuration::ZERO).as_secs()
}

/// What Android says ended the app: its reason number, the signal or exit code,
/// and how much memory it used last. The numbers are ApplicationExitInfo's.
fn closed_words(reason: i32, status: i32, crash_report: bool) -> (&'static str, &'static str) {
    match reason {
        3 => ("low_memory", "the phone ran out of memory. Closing other apps helps, and so does a smaller map or lower graphics in Settings"),
        // Phones that can't tell a memory kill apart say "killed by signal 9".
        2 if status == 9 => ("low_memory", "Android closed it, most often because the phone ran out of memory. Closing other apps helps, and so does a smaller map"),
        4 | 5 => ("crash", "RushStudio crashed"),
        2 => ("crash", "RushStudio crashed"),
        6 => ("not_responding", "RushStudio stopped answering and was closed"),
        9 => ("low_memory", "Android closed it because it used too much of the phone"),
        10 | 11 => ("person", "it was closed from outside the app, for example swiped away"),
        _ if crash_report => ("crash", "RushStudio crashed"),
        _ => ("unknown", "the phone doesn't say why. Most often it's memory, a flat battery or a restart"),
    }
}

#[cfg(target_os = "android")]
fn last_exit(since: u64) -> Option<(i32, i32)> {
    let s = rustudio_core::android_ffi::last_exit(since)?;
    let mut p = s.split('|').map(|v| v.parse::<i32>());
    Some((p.next()?.ok()?, p.next()?.ok()?))
}
#[cfg(not(target_os = "android"))]
fn last_exit(_since: u64) -> Option<(i32, i32)> {
    None
}

impl Editor {
    /// Play was asked for while the place still loads.
    pub(crate) fn play_waits_for_place(&self) -> bool {
        self.cloud.play_when_loaded.is_some()
    }

    /// Every frame, and in the background too.
    pub(crate) fn play_watch_tick(&mut self) {
        // (a test run's Output is compared with Studio's)
        if self.harness.plain() {
            self.play_watch_look();
        }
    }

    fn play_watch_look(&mut self) {
        if !self.rush.play_watch.looked {
            self.rush.play_watch.looked = true;
            self.play_closed_last_time();
        }
        let (starting, playing) = (self.game.is_play_starting(), self.game.play.is_some());
        let w = &mut self.rush.play_watch;
        if starting && !w.starting {
            (w.starting, w.cancelled, w.failed, w.why) = (true, false, None, None);
            self.game.stop_why = None;
        }
        if playing && w.running.is_none() {
            w.running = Some((Instant::now(), self.game.doc.id));
            (w.why, w.starting, w.failed) = (None, false, None);
            self.game.stop_why = None;
            let _ = std::fs::create_dir_all(rustudio_core::paths::state());
            let _ = std::fs::write(marker(), format!("{}\n{}", now(), self.game.doc.title.split(" (Play").next().unwrap_or("")));
            if let Some((took, steps)) = load_trace::last_start().filter(|l| l.0 >= SLOW_START) {
                let text = start_report(took, &steps, self.game.doc.dom.len());
                self.info(text);
            }
            return;
        }
        if !starting && !playing && w.starting {
            w.starting = false;
            if !std::mem::take(&mut w.cancelled) {
                let text = "Play couldn't start: the game crashed while it was loading. The lines above say more. Try again, and if it keeps happening, undo your last change.".to_string();
                w.failed = Some(Instant::now());
                self.error(text);
            }
            return;
        }
        if playing {
            return;
        }
        let Some((since, _)) = self.rush.play_watch.running.take() else { return };
        let _ = std::fs::remove_file(marker());
        // (a teleport ends one session to start the next)
        if self.game.teleport_to.is_some() || starting {
            return;
        }
        let player = self.game.stop_why.take().and_then(Why::of_player);
        let why = player.or(self.rush.play_watch.why.take()).unwrap_or(Why::PlaceChanged);
        let ran = since.elapsed();
        let text = format!("Play stopped after {}: {}.", span(ran), why.words());
        self.rush.play_watch.last = Some(json!({ "why": why.key(), "text": text, "ran_seconds": ran.as_secs() }));
        if why == Why::Crashed {
            self.error(text);
        } else {
            self.info(text);
        }
    }

    /// Play didn't start: what happened, on the screen, not only in the Output.
    pub(crate) fn play_failed_card(&mut self, ctx: &egui::Context) {
        let Some(at) = self.rush.play_watch.failed else { return };
        if at.elapsed() > FAILED_SHOWS {
            self.rush.play_watch.failed = None;
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        let picked = super::kit::ask(
            ctx,
            "play_failed",
            "Play couldn't start",
            |ui| {
                ui.label("The game crashed while it was loading. Your project is safe.");
                ui.add_space(6.0);
                ui.label(egui::RichText::new("Try Play again. If it keeps happening, undo your last change. The Output says more.").color(super::tokens::text_dim()));
            },
            &[("OK", super::kit::Kind::Primary)],
        );
        if picked.is_some() {
            self.rush.play_watch.failed = None;
        }
    }

    fn play_closed_last_time(&mut self) {
        let Ok(s) = std::fs::read_to_string(marker()) else { return };
        let _ = std::fs::remove_file(marker());
        let (at, title) = s.split_once('\n').unwrap_or((&s, ""));
        let Ok(at) = at.trim().parse::<u64>() else { return };
        let (reason, status) = last_exit(at).unwrap_or((-1, 0));
        let crash = std::fs::read_dir(rustudio_core::crash::dir()).into_iter().flatten().flatten().any(|f| {
            f.metadata().is_ok_and(|m| m.len() > 0 && m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).is_some_and(|t| t.as_secs() >= at))
                && f.path().extension().is_some_and(|x| x == "txt")
        });
        let (key, words) = closed_words(reason, status, crash);
        let title: String = title.chars().filter(|c| !c.is_control()).take(60).collect();
        let text = format!("RushStudio closed while \"{title}\" was running: {words}.");
        self.rush.play_watch.last = Some(json!({ "why": key, "text": text, "app_closed": true }));
        if key == "person" {
            self.info(text);
        } else {
            self.warn(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_android_says() {
        assert_eq!(closed_words(3, 0, false).0, "low_memory");
        assert_eq!(closed_words(2, 9, false).0, "low_memory");
        assert_eq!(closed_words(2, 11, false).0, "crash");
        assert_eq!(closed_words(5, 0, false).0, "crash");
        assert_eq!(closed_words(10, 0, false).0, "person");
        assert_eq!(closed_words(-1, 0, true).0, "crash");
        assert_eq!(closed_words(-1, 0, false).0, "unknown");
    }

    #[test]
    fn a_slow_start_is_told_with_its_longest_steps() {
        let t = start_report(48.2, &[("Copying the game", 0.2), ("Making the player's copy", 30.0), ("Starting the scripts", 9.5)], 18_252);
        assert_eq!(t, "Play took 48.2 s to start, with 18,252 objects in the game. The longest steps: making the player's copy 30.0 s, starting the scripts 9.5 s.");
        assert_eq!(span(Duration::from_secs(125)), "2 min 5 s");
    }

    fn play(ed: &mut Editor) {
        ed.play_watch_look();
        ed.start_play(rustudio_engine::runtime::RunMode::Run);
        let t = Instant::now();
        while ed.game.play.is_none() {
            assert!(t.elapsed() < Duration::from_secs(20), "Play didn't start");
            ed.poll_play_start();
            ed.play_watch_look();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        ed.play_watch_look();
        assert!(marker().exists(), "a kill from here on would be noticed");
    }
    fn stopped(ed: &mut Editor) -> String {
        let t = Instant::now();
        while ed.game.play.is_some() {
            assert!(t.elapsed() < Duration::from_secs(20), "Play didn't stop");
            ed.play_tick(&egui::Context::default(), 1.0 / 60.0);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        ed.play_watch_look();
        assert!(!marker().exists());
        ed.rush.play_watch.told().unwrap()["why"].as_str().unwrap().to_string()
    }

    /// (one test: the marker is one file)
    #[test]
    fn every_stop_has_its_reason() {
        let mut app = crate::app::RustudioApp::new_in(&egui::Context::default(), None, None, None, crate::app::Harness::test_empty(), false);
        let ed = &mut app.ed;
        play(ed);
        ed.request_stop();
        assert_eq!(stopped(ed), "person");
        play(ed);
        assert!(matches!(ed.mcp_call("stop", &json!({})), crate::mcp::Step::Wait(..)));
        assert_eq!(stopped(ed), "ai_app");
        // The game's own thread dies: said, and the project is still there.
        play(ed);
        let _ = ed.game.on_play_worker(|_| -> () { panic!("test: the game crashed") });
        assert_eq!(stopped(ed), "crash");
        assert!(ed.game.doc.workspace().is_some());
        play(ed);
        ed.stop_play();
        assert_eq!(stopped(ed), "place_changed");
        // Killed while it ran: the next start says so.
        std::fs::write(marker(), format!("{}\nMy city", now() - 60)).unwrap();
        ed.rush.play_watch = Default::default();
        ed.play_watch_look();
        let told = ed.rush.play_watch.told().unwrap();
        assert!(told["app_closed"] == true && told["text"].as_str().unwrap().contains("\"My city\""), "{told}");
        assert!(!marker().exists());
    }
}
