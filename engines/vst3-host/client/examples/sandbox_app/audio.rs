use std::{fs, io, path::Path};

const RATE: u32 = 48_000;

/// Write stereo samples as a Float32 WAV file.
pub fn write(path: &Path, frames: &[[f32; 2]]) -> io::Result<()> {
    let size = frames.len() as u32 * 8;
    let mut file = Vec::with_capacity(size as usize + 44);
    file.extend(b"RIFF");
    file.extend((size + 36).to_le_bytes());
    file.extend(b"WAVEfmt \x10\0\0\0\x03\0\x02\0");
    file.extend(RATE.to_le_bytes());
    file.extend((RATE * 8).to_le_bytes());
    file.extend(b"\x08\0\x20\0data");
    file.extend(size.to_le_bytes());
    file.extend(
        frames
            .iter()
            .flatten()
            .flat_map(|sample| sample.to_le_bytes()),
    );
    fs::write(path, file)
}

/// The samples of a Float32 WAV file as they are stored.
pub fn samples(path: &Path) -> io::Result<Vec<u8>> {
    let file = fs::read(path)?;
    let data = file
        .windows(4)
        .position(|name| name == b"data")
        .unwrap_or(0);
    Ok(file[data + 8..].to_vec())
}

/// Reproducible noise.
pub fn noise(frames: usize) -> Vec<[f32; 2]> {
    let mut seed = 376u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / (1 << 24) as f32 - 0.5
    };
    (0..frames).map(|_| [next(), next()]).collect()
}

/// Two bars with a kick, a hi-hat and a bass, so that changes are easy to hear.
pub fn groove() -> Vec<[f32; 2]> {
    const BEAT: usize = RATE as usize / 2;
    const BASS: [f32; 8] = [55.0, 55.0, 82.4, 55.0, 65.4, 65.4, 49.0, 73.4];
    let hiss = noise(BEAT * BASS.len());
    let sine = |phase: f32| (phase * std::f32::consts::TAU).sin();
    (0..hiss.len())
        .map(|frame| {
            let time = |start: usize| (frame % start) as f32 / RATE as f32;
            let (beat, half) = (time(BEAT), time(BEAT / 2));
            let kick = sine(50.0 * beat + 6.0 * (1.0 - (-beat * 30.0).exp())) * (-beat * 9.0).exp();
            let hat = hiss[frame].map(|sample| sample * (-half * 60.0).exp() * 0.3);
            let tone = BASS[frame / BEAT] * 2.0 * half;
            let bass = (2.0 * tone.fract() - 1.0) * (-half * 6.0).exp() * 0.2;
            hat.map(|hat| kick * 0.5 + bass + hat)
        })
        .collect()
}
