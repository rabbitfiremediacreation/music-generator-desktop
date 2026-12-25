use crate::{audio, home};
use std::{fs, path::PathBuf, sync::atomic::AtomicBool, time::Duration};
use vst3_host_client::{edit, render, scan, Change, Edit, Failure, Render, Scan, State, Timing};

/// The tempo of the groove.
const TIMING: Timing = Timing {
    tempo: 120.0,
    start: 0,
};
const PATIENCE: Duration = Duration::from_secs(60);

/// Open the window of the first effect in a bundle, play a groove through it, and render the
/// groove with the chosen settings. The next run starts with these settings.
pub fn run(bundle: PathBuf) {
    if let Err(failure) = show(bundle) {
        println!("{failure}");
    }
}

fn show(bundle: PathBuf) -> Result<(), Failure> {
    let running = AtomicBool::new(false);
    let found = scan(
        &Scan {
            folders: std::slice::from_ref(&bundle),
            limit: PATIENCE,
        },
        &running,
    )?;
    let Some(effect) = found
        .effects
        .iter()
        .find(|effect| effect.id.bundle == bundle)
    else {
        println!(
            "No usable effect in {}: {:?}",
            bundle.display(),
            found.broken
        );
        return Ok(());
    };
    let (groove, result) = (home().join("groove.wav"), home().join("result.wav"));
    audio::write(&groove, &audio::groove())?;
    let settings = home().join(format!("{}.state", effect.id.class_id));
    let saved = fs::read_to_string(&settings).ok().map(State);
    let mut state = saved.clone();

    println!(
        "{} by {}, version {}",
        effect.name, effect.vendor, effect.version
    );
    println!("Its window is open. Close it to go on.");
    let job = Edit {
        plugin: &effect.id,
        state: saved.as_ref(),
        excerpt: &groove,
        title: &effect.name,
        timing: TIMING,
        hidden: false,
        patience: PATIENCE,
    };
    let session = edit(&job, &running, |change| {
        if let Change::Settings(changed) = change {
            state = Some(changed);
        }
    });
    if let Some(State(text)) = &state {
        fs::write(&settings, text)?;
        println!("Settings saved.");
    }
    session?;
    let job = Render {
        plugin: &effect.id,
        state: state.as_ref(),
        input: &groove,
        output: &result,
        timing: TIMING,
        patience: PATIENCE,
    };
    render(&job, &running, |_| {})?;
    println!("Rendered with these settings: {}", result.display());
    Ok(())
}
