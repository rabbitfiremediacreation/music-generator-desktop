use crate::{audio, home};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};
use vst3_host_client::{
    edit, render, scan, Edit, Effect, Failure, Found, PluginId, Problem, Render, Scan, State,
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
            "ok  the search found {} effects and went on after two bad bundles",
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
                hidden: true,
                patience: PATIENCE,
            };
            let mut last = None;
            edit(&job, &AtomicBool::new(true), |state| last = Some(state)).unwrap();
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
                hidden: true,
                patience: Duration::from_secs(2),
            };
            edit(&job, &close, |_| {}).unwrap();
        });
        println!("ok  an idle window is not taken for a hang");
    }

    fn a_crash_is_reported(&self, crashing: &PluginId) {
        let failure = self.render(crashing, None, PATIENCE, &RUNNING).unwrap_err();
        assert!(matches!(failure, Failure::Crashed) && !self.output.exists());
        println!("ok  a crash is reported: {failure}");
    }

    fn a_hang_is_reported(&self, hanging: &PluginId) {
        let failure = self
            .render(hanging, None, Duration::from_secs(2), &RUNNING)
            .unwrap_err();
        assert!(matches!(failure, Failure::Hung) && !self.output.exists());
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
