use super::{ModelRun, Outcome};
use crate::{catalog::Selection, hardware::Hardware};

const REPORTED_RUNS: usize = 5;

/// Write the report from named fields only, so new hardware or run data never joins it unnoticed.
pub(super) fn text(selection: &Selection, hardware: &Hardware, runs: &[ModelRun]) -> String {
    let mut lines = vec![
        format!("App: {}", crate::updates::installed_version()),
        format!("System: {} {}", hardware.platform, std::env::consts::ARCH),
        format!("GPU: {}", graphics(hardware)),
        format!("RAM: {}", gib(hardware.ram_bytes)),
    ];
    if let Some(bytes) = hardware.vram_bytes {
        lines.push(format!("VRAM: {}", gib(bytes)));
    }
    if let Some(driver) = hardware
        .nvidia
        .as_ref()
        .and_then(|gpu| gpu.driver_version.as_ref())
    {
        lines.push(format!("NVIDIA driver: {driver}"));
    }
    lines.push(format!(
        "Model: {} / {}",
        selection.provider, selection.synthesis
    ));
    if !selection.language.is_empty() {
        lines.push(format!("Language model: {}", selection.language));
    }
    lines.push(String::new());
    lines.push("Latest runs, newest first:".into());
    lines.extend(
        runs.iter()
            .rev()
            .filter(|run| run.selection == *selection)
            .take(REPORTED_RUNS)
            .map(|run| format!("- {}", attempt(run))),
    );
    lines.join("\n")
}

fn graphics(hardware: &Hardware) -> String {
    if hardware.integrated_gpu {
        format!("{} (integrated)", hardware.gpu)
    } else {
        hardware.gpu.clone()
    }
}

fn attempt(run: &ModelRun) -> String {
    let mut facts = vec![run.outcome.as_str().replace('_', " ")];
    if run.outcome != Outcome::Completed {
        facts.extend(run.phase.as_ref().map(|phase| format!("phase {phase}")));
    }
    facts.extend(
        run.duration_seconds
            .map(|seconds| format!("{seconds:.0} s song")),
    );
    facts.extend(run.steps.map(|steps| format!("{steps} steps")));
    facts.extend(run.lora.then(|| "with LoRA".to_owned()));
    facts.extend(run.backend.clone());
    facts.extend(
        run.render_seconds
            .map(|seconds| format!("ran for {seconds:.0} s")),
    );
    facts.push(format!("app {}", run.app_version));
    facts.join(", ")
}

fn gib(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / (1u64 << 30) as f64)
}
