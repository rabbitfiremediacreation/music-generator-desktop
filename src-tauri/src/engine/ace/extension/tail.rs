use super::{FRAME_BYTES, LATENT_FRAMES, RATE};
use std::io::{Read, Seek, SeekFrom};

const QUIET_WINDOWS: usize = 6;
const MAX_DECAY_WINDOWS: usize = 38;

/// Look for at least 240 ms of trailing audio 18 dB below the local mean.
/// Follow a fading note back up to 1.5 s to resume near the last active beat.
pub(super) fn cut(
    input: &mut (impl Read + Seek),
    offset: u64,
    frames: u64,
) -> std::io::Result<u64> {
    let count = frames.min(u64::from(RATE) * 12);
    let mut tail = vec![0; count as usize * FRAME_BYTES];
    input.seek(SeekFrom::Start(
        offset + (frames - count) * FRAME_BYTES as u64,
    ))?;
    input.read_exact(&mut tail)?;
    let levels: Vec<_> = tail
        .rchunks_exact(LATENT_FRAMES as usize * FRAME_BYTES)
        .map(energy)
        .collect();
    if levels.len() <= QUIET_WINDOWS {
        return Ok(frames);
    }
    let mean = levels.iter().sum::<u64>() / levels.len() as u64;
    let quiet = levels
        .iter()
        .take_while(|&&level| level * 64 < mean)
        .count();
    if quiet < QUIET_WINDOWS {
        return Ok(frames);
    }
    let decay = levels[quiet..]
        .iter()
        .take(MAX_DECAY_WINDOWS)
        .position(|&level| level * 5 >= mean * 2)
        .unwrap_or(0);
    Ok(frames - (quiet + decay) as u64 * LATENT_FRAMES)
}

fn energy(window: &[u8]) -> u64 {
    window
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&bytes| {
            let value = i32::from(i16::from_le_bytes(bytes));
            (value * value) as u64
        })
        .sum()
}
