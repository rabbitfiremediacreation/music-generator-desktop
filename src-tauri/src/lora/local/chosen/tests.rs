use super::{super::super::flash::tests::pair, *};
use std::time::Duration;

/// A PEFT folder with one adapter.
fn peft() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join(WEIGHTS), pair(Value::Null)).unwrap();
    std::fs::write(folder.path().join(CONFIG), r#"{"lora_alpha": 8}"#).unwrap();
    folder
}

fn refusal<T>(result: Result<T>) -> String {
    result.err().unwrap().to_string()
}

/// Training may write the same number of bytes again, so the time counts as well.
#[test]
fn files_written_to_since_they_were_opened_are_noticed() {
    for name in [WEIGHTS, CONFIG] {
        let folder = peft();
        let chosen = Chosen::open(folder.path()).unwrap();
        chosen.ensure_unchanged().unwrap();
        let file = File::options()
            .write(true)
            .open(folder.path().join(name))
            .unwrap();
        let later = file.metadata().unwrap().modified().unwrap() + Duration::from_secs(1);
        file.set_modified(later).unwrap();
        assert_eq!(refusal(chosen.ensure_unchanged()), "flash_lora_changing");
    }
    let folder = peft();
    let chosen = Chosen::open(folder.path()).unwrap();
    std::fs::remove_file(folder.path().join(CONFIG)).unwrap();
    assert_eq!(refusal(chosen.ensure_unchanged()), "flash_lora_changing");
}

#[cfg(unix)]
#[test]
fn links_are_followed_but_must_end_at_a_regular_file() {
    use std::os::unix::fs::symlink;
    let (folder, cache) = (peft(), tempfile::tempdir().unwrap());
    for name in [WEIGHTS, CONFIG] {
        symlink(folder.path().join(name), cache.path().join(name)).unwrap();
    }
    Chosen::open(cache.path()).unwrap();
    for (name, error) in [
        (WEIGHTS, "lora_invalid_weights"),
        (CONFIG, "flash_lora_config_missing"),
    ] {
        let link = cache.path().join(name);
        std::fs::remove_file(&link).unwrap();
        symlink("/dev/zero", &link).unwrap();
        assert_eq!(refusal(Chosen::open(cache.path())), error);
        std::fs::remove_file(&link).unwrap();
        symlink(folder.path().join(name), &link).unwrap();
    }
}
