use super::layout::Layout;
use crate::engine::process::PYTHON_PLUGIN;
use std::{ffi::OsStr, path::Path, process::Command};

/// Settings of other installations that would redirect downloads, models or the interpreter.
/// `__PYVENV_LAUNCHER__` replaces `sys.executable` on macOS, even in an isolated Python.
const FOREIGN: [&str; 12] = [
    "__PYVENV_LAUNCHER__",
    "ACEMUSIC_",
    "CONDA_",
    "HF_",
    "HUGGING",
    "PIP_",
    "PYTHON",
    "TRANSFORMERS_",
    "UV_",
    "VIRTUAL_ENV",
    "VLLM_",
    "XDG_CONFIG_HOME",
];

const OFFLINE: [(&str, &str); 6] = [
    ("HF_HUB_OFFLINE", "1"),
    ("TRANSFORMERS_OFFLINE", "1"),
    ("HF_DATASETS_OFFLINE", "1"),
    ("HF_HUB_DISABLE_TELEMETRY", "1"),
    ("VLLM_NO_USAGE_STATS", "1"),
    ("DO_NOT_TRACK", "1"),
];

fn is_foreign(name: &OsStr) -> bool {
    let name = name.to_string_lossy().to_ascii_uppercase();
    FOREIGN.iter().any(|prefix| name.starts_with(prefix))
}

/// Keep configuration and caches inside the app's folder and the user's own installations out.
fn isolate(command: &mut Command, layout: &Layout) {
    for (name, _) in std::env::vars_os().filter(|(name, _)| is_foreign(name)) {
        command.env_remove(name);
    }
    let cache = layout.cache();
    command
        .current_dir(layout.work())
        .env("XDG_CONFIG_HOME", layout.config())
        .env("XDG_CACHE_HOME", &cache)
        .env("HF_HOME", cache.join("huggingface"))
        .env("TORCH_HOME", cache.join("torch"))
        .env("VLLM_CACHE_ROOT", cache.join("vllm"))
        .env("ACEMUSIC_RUNTIME_DIR", layout.environment())
        // Without this the setup would look on PATH and then run a downloaded shell script.
        .env("ACEMUSIC_UV", layout.uv());
}

/// Environment of the one-time setup, which downloads the locked Python packages.
pub(super) fn for_setup(command: &mut Command, layout: &Layout) {
    isolate(command, layout);
    command
        .env("UV_NO_CONFIG", "1")
        .env("UV_CACHE_DIR", layout.runtime().join("uv-cache"));
}

/// Environment of the resident service, which must work without any network access.
/// Below errors the Python processes it starts would log song descriptions and written tokens.
/// The service itself ignores the level and still reports its start and every loaded model.
pub(super) fn for_service(command: &mut Command, layout: &Layout) {
    isolate(command, layout);
    command.envs(OFFLINE).env("ACEMUSIC_LOG_LEVEL", "ERROR");
}

/// Let the service start the packaged Python through `host`, the signed helper of this app.
pub(super) fn for_package(command: &mut Command, host: &Path, python: &Path) {
    command
        .env("ACEMUSIC_PYTHON", host)
        .env(PYTHON_PLUGIN, python);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn values(command: &Command) -> HashMap<String, Option<String>> {
        command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect()
    }

    #[test]
    fn service_environment_is_offline_and_app_owned() {
        let layout = Layout::new(Path::new("/data"));
        let mut command = Command::new("service");
        for_service(&mut command, &layout);
        let values = values(&command);
        assert_eq!(values["HF_HUB_OFFLINE"].as_deref(), Some("1"));
        assert_eq!(values["VLLM_NO_USAGE_STATS"].as_deref(), Some("1"));
        for name in [
            "XDG_CONFIG_HOME",
            "XDG_CACHE_HOME",
            "HF_HOME",
            "ACEMUSIC_RUNTIME_DIR",
        ] {
            assert!(Path::new(values[name].as_ref().unwrap()).starts_with(layout.root()));
        }
    }

    #[test]
    fn the_setup_works_in_the_short_folder_and_keeps_its_settings_in_the_data_directory() {
        let layout = Layout::with_short(Path::new("/data"), Some("/mg-flash".into()));
        let mut command = Command::new("service");
        for_setup(&mut command, &layout);
        let values = values(&command);
        let path = |name: &str| Path::new(values[name].as_ref().unwrap()).to_owned();
        for name in ["ACEMUSIC_RUNTIME_DIR", "ACEMUSIC_UV", "UV_CACHE_DIR"] {
            assert!(path(name).starts_with("/mg-flash"), "{name}");
        }
        for name in ["XDG_CONFIG_HOME", "XDG_CACHE_HOME", "HF_HOME"] {
            assert!(path(name).starts_with(layout.root()), "{name}");
        }
    }

    #[test]
    fn the_python_processes_log_only_errors() {
        let mut command = Command::new("service");
        command.env("ACEMUSIC_LOG_LEVEL", "DEBUG");
        for_service(&mut command, &Layout::new(Path::new("/data")));
        let values = values(&command);
        assert_eq!(values["ACEMUSIC_LOG_LEVEL"].as_deref(), Some("ERROR"));
    }

    #[test]
    fn the_packaged_python_runs_inside_the_signed_helper() {
        let mut command = Command::new("helper");
        for_service(&mut command, &Layout::new(Path::new("/data")));
        for_package(
            &mut command,
            Path::new("/app/helper"),
            Path::new("/p/flash-python"),
        );
        let values = values(&command);
        assert_eq!(values["ACEMUSIC_PYTHON"].as_deref(), Some("/app/helper"));
        assert_eq!(values[PYTHON_PLUGIN].as_deref(), Some("/p/flash-python"));
        assert_eq!(values["HF_HUB_OFFLINE"].as_deref(), Some("1"));
    }

    #[test]
    fn foreign_installations_cannot_redirect_the_engine() {
        for name in [
            "ACEMUSIC_HOST",
            "ACEMUSIC_UPDATE_URL",
            "HF_ENDPOINT",
            "UV_DEFAULT_INDEX",
            "PYTHONPATH",
            "__PYVENV_LAUNCHER__",
            "CONDA_PREFIX",
        ] {
            assert!(is_foreign(OsStr::new(name)), "{name}");
        }
        for name in ["PATH", "HOME", "SystemRoot", "CUDA_VISIBLE_DEVICES"] {
            assert!(!is_foreign(OsStr::new(name)), "{name}");
        }
    }
}
