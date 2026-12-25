use crate::{audio, home};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use vst3_host_client::{
    check, edit, render, scan, Change, Check, Edit, Effect, Failure, Found, PluginId, Problem,
    Render, Scan, State, Timing,
};

extern "C" {
    fn sandbox_check(
        process: libc::pid_t,
        operation: *const libc::c_char,
        kind: libc::c_int,
        ...
    ) -> libc::c_int;
}

const PATIENCE: Duration = Duration::from_secs(20);
const TIMING: Timing = Timing {
    tempo: 120.0,
    start: 0,
};
static RUNNING: AtomicBool = AtomicBool::new(false);

struct Checks {
    plugins: PathBuf,
    input: PathBuf,
    output: PathBuf,
}

/// Print one line per check. The script looks for the last one, as `open` hides the exit code.
pub fn run(plugins: PathBuf) {
    let checks = Checks {
        plugins,
        input: home().join("input.wav"),
        output: home().join("output.wav"),
    };
    audio::write(&checks.input, &audio::noise(200_000)).unwrap();
    checks.this_app_is_sandboxed();
    let found = checks.the_search_survives_bad_plugins();
    let effect = |name: &str| {
        found
            .effects
            .iter()
            .find(|one| one.name == name)
            .unwrap()
            .id
            .clone()
    };
    let delayed = effect("Delayed Gain");
    checks.a_file_of_the_container_is_rendered(&delayed);
    checks.the_same_job_gives_the_same_file(&effect("mda Dynamics"));
    checks.a_window_session_keeps_the_settings(&delayed);
    checks.an_open_window_is_not_taken_for_a_hang(&delayed);
    let slow = checks.a_single_bundle_can_be_checked_again();
    checks.a_dialog_while_loading_is_not_taken_for_a_hang(&slow);
    checks.a_window_can_be_cancelled_while_loading(&slow);
    checks.a_crash_is_reported(&effect("Crash"));
    checks.a_hang_is_reported(&effect("Hang"));
    checks.a_job_can_be_cancelled(&effect("Hang"));
    checks.a_search_can_be_cancelled();
    checks.a_file_of_the_container_is_rendered(&delayed);
    for file in [&checks.input, &checks.output] {
        let _ = fs::remove_file(file);
    }
    println!("all checks passed");
}

impl Checks {
    fn render(
        &self,
        plugin: &PluginId,
        state: Option<&State>,
        patience: Duration,
        stop: &AtomicBool,
    ) -> Result<(), Failure> {
        let job = Render {
            plugin,
            state,
            input: &self.input,
            output: &self.output,
            timing: TIMING,
            patience,
        };
        render(&job, stop, |_| {})
    }

    fn this_app_is_sandboxed(&self) {
        let sandboxed = unsafe { sandbox_check(libc::getpid(), std::ptr::null(), 0) };
        assert_eq!(sandboxed, 1);
        let denied = fs::read_dir(&self.plugins).unwrap_err();
        println!("ok  this app is sandboxed and cannot read the plug-ins itself: {denied}");
    }

    fn the_search_survives_bad_plugins(&self) -> Found {
        let job = Scan {
            folders: std::slice::from_ref(&self.plugins),
            limit: Duration::from_secs(3),
        };
        let found = scan(&job, &RUNNING).unwrap();
        let has = |name: &str| found.effects.iter().any(|effect| effect.name == name);
        assert!(has("Delayed Gain") && has("mda Dynamics") && has("AGain VST3"));
        assert!(!has("Mono Only") && !has("mda JX10") && !has("mda Piano"));
        let problem = |name: &str| {
            let broken = found
                .broken
                .iter()
                .find(|broken| broken.bundle.ends_with(name));
            broken.unwrap().problem
        };
        assert_eq!(problem("crash-on-load.vst3"), Problem::Crashed);
        assert_eq!(problem("hang-on-load.vst3"), Problem::Hung);
        assert_eq!(problem("slow-on-load.vst3"), Problem::Hung);
        for Effect {
            id,
            name,
            vendor,
            version,
        } in &found.effects
        {
            println!("    {name} | {vendor} | {version} | {}", id.class_id);
        }
        for broken in &found.broken {
            let name = broken.bundle.file_name().unwrap().display();
            println!("    {:?}: {name} {}", broken.problem, broken.detail);
        }
        println!(
            "ok  the search found {} effects and went on after three bad bundles",
            found.effects.len()
        );
        found
    }

    fn a_file_of_the_container_is_rendered(&self, delayed: &PluginId) {
        self.render(delayed, None, PATIENCE, &RUNNING).unwrap();
        assert_eq!(
            audio::samples(&self.output).unwrap(),
            audio::samples(&self.input).unwrap()
        );
        println!("ok  a file in the container is rendered with its start and length");
    }

    fn the_same_job_gives_the_same_file(&self, effect: &PluginId) {
        let mut files = (0..2).map(|_| {
            self.render(effect, None, PATIENCE, &RUNNING).unwrap();
            fs::read(&self.output).unwrap()
        });
        assert_eq!(files.next(), files.next());
        println!("ok  the same job gives the same file twice");
    }

    /// The host has a real window here, which never comes to the screen.
    fn a_window_session_keeps_the_settings(&self, effect: &PluginId) {
        let session = |state: Option<&State>| {
            let job = Edit {
                plugin: effect,
                state,
                excerpt: &self.input,
                title: "Test",
                timing: TIMING,
                hidden: true,
                patience: PATIENCE,
            };
            let mut last = None;
            let close = AtomicBool::new(false);
            edit(&job, &close, |change| match change {
                Change::Settings(state) => last = Some(state),
                _ => close.store(true, Ordering::Relaxed),
            })
            .unwrap();
            last.unwrap()
        };
        let state = session(None);
        assert_eq!(session(Some(&state)), state);
        self.render(effect, Some(&state), PATIENCE, &RUNNING)
            .unwrap();
        println!("ok  a window can be opened and closed, and its settings come back");
    }

    /// Nothing changes in this session, so only the signs of life of the host keep it going.
    fn an_open_window_is_not_taken_for_a_hang(&self, effect: &PluginId) {
        let close = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_secs(4));
                close.store(true, Ordering::Relaxed);
            });
            let job = Edit {
                plugin: effect,
                state: None,
                excerpt: &self.input,
                title: "Test",
                timing: TIMING,
                hidden: true,
                patience: Duration::from_secs(2),
            };
            edit(&job, &close, |_| {}).unwrap();
        });
        println!("ok  an idle window is not taken for a hang");
    }

    fn check(&self, name: &str, stop: &AtomicBool) -> Result<Found, Failure> {
        let job = Check {
            bundle: &self.plugins.join(name),
            hidden: true,
        };
        check(&job, stop)
    }

    /// Returns an effect that loads for four seconds, which the search has given up.
    fn a_single_bundle_can_be_checked_again(&self) -> PluginId {
        let found = self.check("slow-on-load.vst3", &RUNNING).unwrap();
        assert!(found.broken.is_empty());
        let slow = found
            .effects
            .into_iter()
            .find(|one| one.name == "Delayed Gain");
        let crashed = self.check("crash-on-load.vst3", &RUNNING).unwrap();
        assert_eq!(crashed.broken[0].problem, Problem::Crashed);
        let missing = self.check("missing.vst3", &RUNNING).unwrap();
        assert_eq!(missing.broken[0].problem, Problem::Missing);
        cancel_soon(|stop| self.check("hang-on-load.vst3", stop).map(drop));
        println!("ok  a single bundle can be checked again, for as long as the user wants");
        slow.unwrap().id
    }

    fn edit_slow(
        &self,
        slow: &PluginId,
        close: &AtomicBool,
        changes: &mut Vec<Change>,
    ) -> Result<(), Failure> {
        let job = Edit {
            plugin: slow,
            state: None,
            excerpt: &self.input,
            title: "Test",
            timing: TIMING,
            hidden: true,
            patience: Duration::from_secs(2),
        };
        edit(&job, close, |change| {
            close.store(true, Ordering::Relaxed);
            changes.push(change);
        })
    }

    /// The effect loads for twice as long as the patience.
    fn a_dialog_while_loading_is_not_taken_for_a_hang(&self, slow: &PluginId) {
        let (start, mut changes) = (Instant::now(), Vec::new());
        self.edit_slow(slow, &AtomicBool::new(false), &mut changes)
            .unwrap();
        assert!(start.elapsed() > Duration::from_secs(4));
        assert!(matches!(changes[..], [Change::Opened, Change::Settings(_)]));
        println!("ok  an effect that waits longer than the patience while loading still opens");
    }

    fn a_window_can_be_cancelled_while_loading(&self, slow: &PluginId) {
        cancel_soon(|stop| self.edit_slow(slow, stop, &mut Vec::new()));
        println!("ok  a window can be cancelled at once while the effect is still loading");
    }

    fn a_crash_is_reported(&self, crashing: &PluginId) {
        let failure = self.render(crashing, None, PATIENCE, &RUNNING).unwrap_err();
        assert!(blames(&failure, Problem::Crashed) && !self.output.exists());
        println!("ok  a crash is reported: {failure}");
    }

    fn a_hang_is_reported(&self, hanging: &PluginId) {
        let failure = self
            .render(hanging, None, Duration::from_secs(2), &RUNNING)
            .unwrap_err();
        assert!(blames(&failure, Problem::Hung) && !self.output.exists());
        println!("ok  a hang is reported: {failure}");
    }

    fn a_job_can_be_cancelled(&self, hanging: &PluginId) {
        cancel_soon(|stop| self.render(hanging, None, PATIENCE, stop));
        println!("ok  even a hanging job can be cancelled at once");
    }

    /// The script later sees whether the process with the hanging bundle has ended, too.
    fn a_search_can_be_cancelled(&self) {
        let folders = [self.plugins.join("hang-on-load.vst3")];
        cancel_soon(|stop| {
            scan(
                &Scan {
                    folders: &folders,
                    limit: PATIENCE,
                },
                stop,
            )
            .map(drop)
        });
        println!("ok  a search can be cancelled while a bundle hangs");
    }
}

/// Whether the effect failed for this reason.
fn blames(failure: &Failure, expected: Problem) -> bool {
    matches!(failure, Failure::Effect { problem, .. } if *problem == expected)
}

/// Run a job that never ends by itself and cancel it after a moment.
fn cancel_soon(job: impl FnOnce(&AtomicBool) -> Result<(), Failure>) {
    let stop = AtomicBool::new(false);
    let start = Instant::now();
    let failure = thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_millis(500));
            stop.store(true, Ordering::Relaxed);
        });
        job(&stop).unwrap_err()
    });
    assert!(matches!(failure, Failure::Cancelled) && start.elapsed() < Duration::from_secs(1));
}
