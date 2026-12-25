use crate::{audio, home};
use std::{path::PathBuf, sync::atomic::AtomicBool, time::Duration};
use vst3_host_client::{render, scan, Failure, Render, Scan, Timing};

/// Start a job that never ends and wait until the script has ended the service. Then try again.
pub fn run(plugins: PathBuf) {
    let running = AtomicBool::new(false);
    let search = || {
        let folders = [plugins.join("test-effects.vst3")];
        let limit = Duration::from_secs(10);
        scan(
            &Scan {
                folders: &folders,
                limit,
            },
            &running,
        )
        .unwrap()
        .effects
    };
    let effects = search();
    let hanging = effects.iter().find(|effect| effect.name == "Hang").unwrap();
    let (input, output) = (home().join("input.wav"), home().join("output.wav"));
    audio::write(&input, &audio::noise(1000)).unwrap();
    println!("waiting");
    let job = Render {
        plugin: &hanging.id,
        state: None,
        input: &input,
        output: &output,
        timing: Timing {
            tempo: 120.0,
            start: 0,
        },
        patience: Duration::from_secs(20),
    };
    let failure = render(&job, &running, |_| {}).unwrap_err();
    assert!(matches!(failure, Failure::ServiceLost));
    println!("ok  a lost service is reported: {failure}");
    assert_eq!(search().len(), effects.len());
    println!("all checks passed");
}
