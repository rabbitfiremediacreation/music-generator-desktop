use crate::{
    audio_facts::{is_reference_wav, to_pcm16},
    audio_import::{
        read_selection, read_selection_with_limit, AudioPermissionPrompt, AudioSelection,
    },
    db::Database,
    engine::ace::Extension,
    error::{message, Error, Result},
    remix_origin::RemixOrigin,
    state::AppState,
    types::{GenerateRequest, RemixMode},
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

pub(crate) const MAX_REMIX_BYTES: usize = 120 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct ReferenceAudio {
    id: String,
    name: String,
}

pub(crate) fn valid_id(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(crate) fn resolve(root: &Path, id: &str) -> Result<PathBuf> {
    if !valid_id(id) {
        return Err(message("mulacover_reference_invalid"));
    }
    let path = root.join("reference-audio").join(format!("{id}.wav"));
    if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
        return Err(message("mulacover_reference_missing"));
    }
    Ok(path)
}

/// Keep a content-addressed local copy for queued jobs and retries.
fn stage(root: &Path, name: String, data: &[u8]) -> Result<ReferenceAudio> {
    if !is_reference_wav(data) {
        return Err(message("mulacover_reference_format"));
    }
    let id = format!("{:x}", Sha256::digest(data));
    let folder = root.join("reference-audio");
    std::fs::create_dir_all(&folder)?;
    if resolve(root, &id).is_err() {
        let mut file = tempfile::NamedTempFile::new_in(&folder)?;
        file.write_all(data)?;
        file.as_file().sync_all()?;
        if let Err(error) = file.persist_noclobber(folder.join(format!("{id}.wav"))) {
            if error.error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(error.error.into());
            }
        }
        resolve(root, &id)?;
    }
    Ok(ReferenceAudio { id, name })
}

/// Snapshot the source before queueing so that deleting the original cannot break a retry.
/// The origin is stored for the same reason. It belongs to the recording that is used, whatever
/// source song the request names, and is read first because the source can disappear meanwhile.
/// The kept part of an extension comes from this snapshot, so 24-bit recordings are dithered.
pub(crate) fn prepare_remix(
    db: &Database,
    request: &mut GenerateRequest,
    codec: Option<&Path>,
) -> Result<()> {
    let remix = request.remix.as_mut().expect("remix options are required");
    remix.origin = match (&request.reference_audio, &remix.source_song_id) {
        (Some(recording), _) => RemixOrigin::of_recording(&db.lock(), recording)?,
        (None, Some(source)) => RemixOrigin::of_song(&db.lock(), source)?,
        (None, None) => None,
    };
    let extend = remix.mode == RemixMode::Extend;
    let (id, duration) = if let Some(id) = &request.reference_audio {
        let path = resolve(&db.root, id)?;
        let duration = if extend {
            Extension::read(&mut std::fs::File::open(path)?, remix.extension)?.output_duration()
        } else {
            remix_duration(crate::audio_facts::file_duration(&path)?)?
        };
        (id.clone(), duration)
    } else {
        let source = remix
            .source_song_id
            .as_deref()
            .ok_or_else(|| message("mulacover_reference_required"))?;
        let song = db.song(source)?;
        let path = song
            .audio_path()
            .filter(|_| song.status == "done")
            .ok_or_else(|| message("mulacover_reference_missing"))?;
        let (audio, duration) = match codec {
            _ if extend => {
                let mut audio = read_remix_file(Path::new(path), 2 * MAX_REMIX_BYTES)?;
                audio.data = to_pcm16(audio.data)?;
                if audio.data.len() > MAX_REMIX_BYTES {
                    return Err(message("remix_source_size"));
                }
                let source =
                    Extension::read(&mut std::io::Cursor::new(&audio.data), remix.extension)?;
                (audio, source.output_duration())
            }
            Some(codec) => read_library_remix_source(&db.root, Path::new(path), codec)?,
            None => read_remix_source(Path::new(path))?,
        };
        (stage(&db.root, audio.name, &audio.data)?.id, duration)
    };
    request.reference_audio = Some(id);
    request.duration = crate::engine::ace::edited_duration(
        remix.mode,
        request.inference_options.ace.as_ref(),
        duration,
    )?;
    request.ignore_recommended_duration = false;
    Ok(())
}

fn read_remix_source(path: &Path) -> Result<(AudioSelection, f64)> {
    let audio = read_remix_file(path, MAX_REMIX_BYTES)?;
    let duration = validate_remix_duration(&audio.data)?;
    Ok((audio, duration))
}

fn read_remix_file(path: &Path, bytes: usize) -> Result<AudioSelection> {
    read_selection_with_limit(path, bytes).map_err(|error| match error {
        Error::Message(code) if code == "audio_size" => message("remix_source_size"),
        error => error,
    })
}

/// Convert a managed copy of the library original to the remix input format.
fn read_library_remix_source(
    root: &Path,
    path: &Path,
    codec: &Path,
) -> Result<(AudioSelection, f64)> {
    let mut audio = read_remix_file(path, 2 * MAX_REMIX_BYTES)?;
    if !is_reference_wav(&audio.data) {
        let ext = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");
        let input_ext = if ext.eq_ignore_ascii_case("wav") {
            crate::audio_facts::duration(&audio.data)?;
            "wav"
        } else if ext.eq_ignore_ascii_case("mp3") {
            crate::audio_facts::mp3_duration(&audio.data)?;
            "mp3"
        } else {
            return Err(message("mulacover_reference_format"));
        };
        let staging = crate::work_folder::create(root)?;
        let input = staging.path().join(format!("input.{input_ext}"));
        let output = staging.path().join("reference.wav");
        std::fs::write(&input, &audio.data)?;
        let logs = root.join("logs");
        std::fs::create_dir_all(&logs)?;
        let mut child = crate::engine::process::OwnedProcess::spawn(
            codec,
            &[
                "-i".into(),
                input.to_string_lossy().into(),
                "-o".into(),
                output.to_string_lossy().into(),
            ],
            false,
            &logs.join("remix-reference.log"),
        )?;
        let started = std::time::Instant::now();
        loop {
            if let Some(status) = child.status()? {
                if !status.success() {
                    return Err(message("mulacover_reference_format"));
                }
                break;
            }
            if started.elapsed() > std::time::Duration::from_secs(30) {
                return Err(message("mulacover_reference_format"));
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        audio.data = read_remix_file(&output, MAX_REMIX_BYTES)?.data;
    }
    let duration = validate_remix_duration(&audio.data)?;
    Ok((audio, duration))
}

fn validate_remix_duration(data: &[u8]) -> Result<f64> {
    remix_duration(
        crate::audio_facts::duration(data).map_err(|_| message("mulacover_reference_format"))?,
    )
}

pub(crate) fn stage_remix_upload(root: &Path, name: String, data: &[u8]) -> Result<ReferenceAudio> {
    validate_remix_duration(data)?;
    stage(root, name, data)
}

fn remix_duration(seconds: f64) -> Result<f64> {
    if seconds > 0.0 && seconds <= 600.0 {
        Ok(seconds)
    } else {
        Err(message("remix_source_duration"))
    }
}

#[tauri::command]
pub async fn pick_reference_audio(
    app: tauri::AppHandle,
    state: State<'_, Arc<AppState>>,
    title: String,
    remix: Option<bool>,
    permission: Option<AudioPermissionPrompt>,
) -> Result<Option<ReferenceAudio>> {
    let root = state.db.root.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app
            .dialog()
            .file()
            .set_title(title)
            .add_filter("WAV", &["wav"]);
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        let Some(chosen) = dialog.blocking_pick_file() else {
            return Ok(None);
        };
        let path = chosen.into_path().map_err(|_| message("audio_read"))?;
        let audio = if remix.unwrap_or(false) {
            let permission = permission.ok_or_else(|| message("dialog_failed"))?;
            if !permission.allows(&app, &path)? {
                return Ok(None);
            }
            read_remix_source(&path)?.0
        } else {
            read_selection(&path)?
        };
        stage(&root, audio.name, &audio.data).map(Some)
    })
    .await
    .map_err(|_| message("dialog_failed"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav() -> Vec<u8> {
        let mut data = b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0".to_vec();
        data.extend(16000u32.to_le_bytes());
        data.extend(32000u32.to_le_bytes());
        data.extend(b"\x02\0\x10\0data\x04\0\0\0\0\0\x01\0");
        data
    }

    #[test]
    fn stages_one_verified_copy_and_resolves_it_without_its_source_path() {
        let root = tempfile::tempdir().unwrap();
        let first = stage(root.path(), "original.wav".into(), &wav()).unwrap();
        let second = stage(root.path(), "another.wav".into(), &wav()).unwrap();
        assert_eq!(first.id, second.id);
        assert_eq!(
            std::fs::read(resolve(root.path(), &first.id).unwrap()).unwrap(),
            wav()
        );
        assert_eq!(
            std::fs::read_dir(root.path().join("reference-audio"))
                .unwrap()
                .count(),
            1
        );
    }

    #[test]
    fn rejects_external_paths_missing_references_and_invalid_wavs() {
        let root = tempfile::tempdir().unwrap();
        assert!(resolve(root.path(), "../external.wav").is_err());
        assert!(resolve(root.path(), &"a".repeat(64)).is_err());
        assert!(stage(root.path(), "wrong.wav".into(), b"RIFF").is_err());
        let mut wrong = wav();
        wrong[20] = 3;
        assert!(stage(root.path(), "float.wav".into(), &wrong).is_err());
    }

    #[test]
    fn dropped_remix_uses_the_same_duration_and_wav_checks_as_native_selection() {
        let root = tempfile::tempdir().unwrap();
        let mut long = wav();
        let bytes = 600 * 16_000 * 2 + 2u32;
        long[4..8].copy_from_slice(&(bytes + 36).to_le_bytes());
        long[40..44].copy_from_slice(&bytes.to_le_bytes());
        long.resize(bytes as usize + 44, 0);
        assert_eq!(
            stage_remix_upload(root.path(), "long.wav".into(), &long)
                .unwrap_err()
                .to_string(),
            "remix_source_duration"
        );
        assert!(!root.path().join("reference-audio").exists());
        let audio = stage_remix_upload(root.path(), "雨.wav".into(), &wav()).unwrap();
        assert_eq!(audio.name, "雨.wav");
        assert_eq!(
            std::fs::read(resolve(root.path(), &audio.id).unwrap()).unwrap(),
            wav()
        );
    }

    fn write_ten_minute_wav(path: &Path) -> u64 {
        let bytes = 600 * 192_000_u32;
        let mut wave = std::fs::File::create(path).unwrap();
        wave.write_all(b"RIFF").unwrap();
        wave.write_all(&(bytes + 36).to_le_bytes()).unwrap();
        wave.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x02\0").unwrap();
        wave.write_all(&48_000_u32.to_le_bytes()).unwrap();
        wave.write_all(&192_000_u32.to_le_bytes()).unwrap();
        wave.write_all(b"\x04\0\x10\0data").unwrap();
        wave.write_all(&bytes.to_le_bytes()).unwrap();
        wave.set_len(u64::from(bytes) + 44).unwrap();
        u64::from(bytes) + 44
    }

    #[test]
    fn rejects_extensions_over_ten_minutes_even_with_extended_generation_enabled() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let folder = root.path().join("reference-audio");
        std::fs::create_dir_all(&folder).unwrap();
        let id = "a".repeat(64);
        write_ten_minute_wav(&folder.join(format!("{id}.wav")));
        let request = serde_json::from_value(serde_json::json!({
            "remix":{"mode":"extend"}, "reference_audio":id, "prompt":"Funk",
            "ignore_recommended_duration":true
        }))
        .unwrap();
        assert_eq!(
            db.enqueue(&request).unwrap_err().to_string(),
            "extend_source_duration"
        );
    }

    #[test]
    fn an_extension_still_refuses_snapshots_over_the_remix_limit() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let songs = PathBuf::from(db.settings().unwrap().songs_dir);
        std::fs::create_dir_all(&songs).unwrap();
        let input = GenerateRequest {
            prompt: "Original".into(),
            ..Default::default()
        };
        let source = db.enqueue(&input).unwrap().remove(0);
        db.claim_next().unwrap().unwrap();
        let file = songs.join("original.wav");
        write_ten_minute_wav(&file);
        let sparse = std::fs::File::options().write(true).open(&file).unwrap();
        sparse.set_len(MAX_REMIX_BYTES as u64 + 1).unwrap();
        assert!(db
            .finish(&source, "original.wav", &serde_json::json!({}))
            .unwrap());
        let request = serde_json::from_value(serde_json::json!({
            "remix": {"mode": "extend", "source_song_id": source}, "prompt": "Funk"
        }))
        .unwrap();
        assert_eq!(
            db.enqueue(&request).unwrap_err().to_string(),
            "remix_source_size"
        );
    }

    #[test]
    fn queued_remix_keeps_a_ten_minute_wav_after_removing_the_library_source() {
        use crate::types::{RemixMode, RemixOptions};
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let songs = PathBuf::from(db.settings().unwrap().songs_dir);
        std::fs::create_dir_all(&songs).unwrap();
        let input = GenerateRequest {
            prompt: "Original".into(),
            ..Default::default()
        };
        let source = db.enqueue(&input).unwrap().remove(0);
        db.claim_next().unwrap().unwrap();
        let file = songs.join("original.wav");
        let bytes = write_ten_minute_wav(&file);
        assert_eq!(read_selection(&file).unwrap_err().to_string(), "audio_size");
        assert!(db
            .finish(&source, "original.wav", &serde_json::json!({}))
            .unwrap());

        let ids = db
            .enqueue(&GenerateRequest {
                prompt: "Acoustic arrangement".into(),
                remix: Some(RemixOptions {
                    origin: None,
                    extension: None,
                    mode: RemixMode::Cover,
                    source_song_id: Some(source.clone()),
                }),
                ..Default::default()
            })
            .unwrap();
        std::fs::remove_file(file).unwrap();
        let params = db.song(&ids[0]).unwrap().params;
        assert_eq!(params["remix"]["source_song_id"], source);
        assert_eq!(params["duration"], 600.0);
        let snapshot = resolve(root.path(), params["reference_audio"].as_str().unwrap()).unwrap();
        assert_eq!(snapshot.metadata().unwrap().len(), bytes);
        assert_eq!(crate::audio_facts::file_duration(&snapshot).unwrap(), 600.0);
    }
}
