//! Translate the named float WAVs from audio.cpp to project tracks, one block at a time.
use crate::{
    error::{message, Error, Result},
    stems::{
        model::RATE,
        wave::{header, sample_value, StereoWave, WaveFormat},
    },
};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};
use tokio_util::sync::CancellationToken;

const BLOCK: usize = 8192; // interleaved samples

fn reader(path: &Path, frames: u64) -> Result<StereoWave> {
    let mut wave = StereoWave::open(path, frames)?;
    wave.seek(0)?;
    Ok(wave)
}

fn mean(input: &Path, frames: u64, cancel: &CancellationToken) -> Result<f32> {
    let mut wave = reader(input, frames)?;
    let mut data = vec![0; BLOCK * 4];
    let mut sum = 0.0;
    for start in (0..frames * 2).step_by(BLOCK) {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let count = (frames * 2 - start).min(BLOCK as u64) as usize;
        let bytes = &mut data[..count * 4];
        wave.read(bytes)?;
        for sample in bytes.as_chunks::<4>().0 {
            sum += f64::from(sample_value(sample)?);
        }
    }
    Ok((sum / (frames * 2) as f64) as f32)
}

enum Track {
    Role(usize),
    Without(usize),
    Residual,
}

impl Track {
    fn new(name: &str, roles: &[&str]) -> Result<Self> {
        let index = |role: &str| {
            roles
                .iter()
                .position(|&item| item == role)
                .ok_or_else(|| message("stem_parameters"))
        };
        Ok(match name {
            "residual" => Self::Residual,
            "instrumental" => Self::Without(index("vocals")?),
            _ => match name.strip_prefix("no_") {
                Some(role) => Self::Without(index(role)?),
                None => Self::Role(index(name)?),
            },
        })
    }

    fn sample(&self, original: f32, stems: &[f32]) -> f32 {
        match *self {
            Self::Role(i) => stems[i],
            // Sum in profile order, including for partial selections, like the runner.
            Self::Without(i) => stems[..i].iter().chain(&stems[i + 1..]).sum(),
            Self::Residual => original - stems.iter().sum::<f32>(),
        }
    }
}

pub(super) fn finish(
    work: &Path,
    project: &Path,
    frames: u64,
    roles: &[&str],
    outputs: &[String],
    cancel: &CancellationToken,
) -> Result<()> {
    let input = work.join("input.wav");
    // audio.cpp restores the full global mean to each estimate. Share it once across all roles.
    let mean = mean(&input, frames, cancel)?;
    let correction = mean - mean / roles.len() as f32;
    let mut readers = std::iter::once("input")
        .chain(roles.iter().copied())
        .map(|name| {
            Ok((
                reader(&work.join(format!("{name}.wav")), frames)?,
                vec![0; BLOCK * 4],
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut writers = outputs
        .iter()
        .map(|name| {
            let track = Track::new(name, roles)?;
            let mut writer = BufWriter::new(File::create(project.join(format!("{name}.wav")))?);
            header(&mut writer, WaveFormat::Float32, frames, RATE, 2)?;
            Ok((track, writer))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut samples = vec![0.0; readers.len()];
    for start in (0..frames * 2).step_by(BLOCK) {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let count = (frames * 2 - start).min(BLOCK as u64) as usize;
        for (reader, data) in &mut readers {
            reader.read(&mut data[..count * 4])?;
        }
        for offset in (0..count * 4).step_by(4) {
            for (value, (_, data)) in samples.iter_mut().zip(&readers) {
                *value = sample_value(&data[offset..offset + 4])?;
            }
            let (original, stems) = samples.split_first_mut().unwrap();
            for stem in &mut *stems {
                *stem -= correction;
            }
            for (track, writer) in &mut writers {
                let value = track.sample(*original, stems);
                if !value.is_finite() {
                    return Err(message("stem_output_invalid"));
                }
                WaveFormat::Float32.write_sample(writer, value)?;
            }
        }
    }
    for (_, mut writer) in writers {
        writer.flush()?;
    }
    std::fs::rename(input, project.join("original.wav"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(path: &Path, frames: u64, pair: [f32; 2]) {
        let mut data = Vec::new();
        header(&mut data, WaveFormat::Float32, frames, RATE, 2).unwrap();
        for _ in 0..frames {
            for value in pair {
                data.extend(value.to_le_bytes());
            }
        }
        std::fs::write(path, data).unwrap();
    }

    #[test]
    fn partial_projects_share_one_stereo_mean_across_all_estimates() {
        for id in ["htdemucs", "htdemucs-6s"] {
            let project = tempfile::tempdir().unwrap();
            let work = tempfile::tempdir_in(project.path()).unwrap();
            let roles = crate::stems::model::get(id).unwrap().roles;
            let frames = BLOCK as u64 / 2 + 1;
            wav(&work.path().join("input.wav"), frames, [1.5, -0.75]);
            let mean = 0.375;
            let mut sum = 0.0;
            for (i, role) in roles.iter().enumerate() {
                let signal = (i + 1) as f32 / 16.0;
                sum += signal;
                wav(
                    &work.path().join(format!("{role}.wav")),
                    frames,
                    [mean + signal, mean - signal],
                );
            }
            let target = if roles.len() == 6 { "piano" } else { "bass" };
            let excluded = if target == "piano" {
                6.0 / 16.0
            } else {
                2.0 / 16.0
            };
            let share = mean / roles.len() as f32;
            let outputs = [
                target.into(),
                format!("no_{target}"),
                "instrumental".into(),
                "residual".into(),
            ];
            finish(
                work.path(),
                project.path(),
                frames,
                roles,
                &outputs,
                &CancellationToken::new(),
            )
            .unwrap();
            let expected = [
                [share + excluded, share - excluded],
                [mean - share + sum - excluded, mean - share - sum + excluded],
                [mean - share + sum - 0.25, mean - share - sum + 0.25],
                [1.5 - mean - sum, -0.75 - mean + sum],
                [1.5, -0.75],
            ];
            for (role, pair) in outputs
                .iter()
                .map(String::as_str)
                .chain(["original"])
                .zip(expected)
            {
                let path = project.path().join(format!("{role}.wav"));
                let mut wave = reader(&path, frames).unwrap();
                wave.seek(frames - 1).unwrap();
                let mut data = [0; 8];
                wave.read(&mut data).unwrap();
                assert_eq!(
                    [
                        sample_value(&data[..4]).unwrap(),
                        sample_value(&data[4..]).unwrap()
                    ],
                    pair
                );
            }
            assert!(!project.path().join("drums.wav").exists());
        }
    }

    #[test]
    fn invalid_unselected_roles_and_cancellation_stop_publication() {
        let project = tempfile::tempdir().unwrap();
        let work = tempfile::tempdir_in(project.path()).unwrap();
        let cancel = CancellationToken::new();
        let roles = crate::stems::model::get("htdemucs").unwrap().roles;
        for role in ["input", "vocals", "drums", "bass"] {
            wav(&work.path().join(format!("{role}.wav")), 2, [0.0; 2]);
        }
        let run = || {
            finish(
                work.path(),
                project.path(),
                2,
                roles,
                &["vocals".into()],
                &cancel,
            )
        };
        assert!(run().is_err());
        let other = work.path().join("other.wav");
        wav(&other, 1, [0.0; 2]);
        assert!(run().is_err());
        wav(&other, 2, [0.0, f32::NAN]);
        assert!(run().is_err());
        cancel.cancel();
        assert!(matches!(run(), Err(Error::Cancelled)));
        assert!(!project.path().join("original.wav").exists());
    }
}
