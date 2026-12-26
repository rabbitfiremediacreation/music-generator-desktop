//! A small app with the sandbox of the real one. `scripts/desktop/test-vst3-host.mjs` builds its
//! bundle and runs it.

mod audio;
mod checks;
mod demo;
mod lost_service;

use std::path::PathBuf;

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["check", plugins] => checks::run(plugins.into()),
        ["lost-service", plugins] => lost_service::run(plugins.into()),
        ["demo", bundle] => demo::run(bundle.into()),
        _ => eprintln!("Usage: sandbox_app check|lost-service <plug-in folder> | demo <bundle>"),
    }
}

/// The folder of this app in its container.
fn home() -> PathBuf {
    std::env::var_os("HOME")
        .expect("macOS sets the home folder")
        .into()
}
