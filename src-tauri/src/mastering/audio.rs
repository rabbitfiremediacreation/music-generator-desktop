//! Block access to finished songs and to the float files between two mastering passes.
use crate::{
    audio_facts::audio_data,
    error::{message, Result},
    stems::wave::{header, WaveFormat},
};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::Path,
};

pub(crate) type Block = Vec<[f64; 2]>;
pub(crate) const BLOCK: usize = 4096;

/// A mono or stereo WAV file of any supported encoding, read as stereo.
pub(crate) struct Source {
    file: BufReader<File>,
    pub frames: u64,
    pub rate: u32,
    pub channels: u16,
    float: bool,
    sample_bytes: usize,
    start: u64,
    remaining: u64,
    bytes: Vec<u8>,
}

impl Source {
    pub fn open(path: &Path) -> Result<Self> {
        let mut file = BufReader::new(File::open(path)?);
        let (facts, float, start) = audio_data(&mut file)?;
        if facts.channels > 2 || !(8_000..=192_000).contains(&facts.sample_rate_hz) {
            return Err(message("master_format"));
        }
        file.seek(SeekFrom::Start(start))?;
        Ok(Self {
            file,
            frames: facts.frames,
            rate: facts.sample_rate_hz,
            channels: facts.channels as u16,
            float,
            sample_bytes: facts.bits_per_sample as usize / 8,
            start,
            remaining: facts.frames,
            bytes: Vec::new(),
        })
    }

    /// Every frame of a file that fits into memory.
    pub fn read_all(path: &Path) -> Result<Block> {
        let mut source = Self::open(path)?;
        let (mut all, mut block) = (Block::new(), Block::new());
        loop {
            source.read(&mut block)?;
            if block.is_empty() {
                return Ok(all);
            }
            all.extend(&block);
        }
    }

    /// Read only the frames in `range` from now on, fewer at the end of the file.
    pub fn select(&mut self, range: Range<u64>) -> Result<()> {
        let first = range.start.min(self.frames);
        let frame_bytes = self.sample_bytes as u64 * u64::from(self.channels);
        self.file
            .seek(SeekFrom::Start(self.start + first * frame_bytes))?;
        self.remaining = range.end.clamp(first, self.frames) - first;
        Ok(())
    }

    /// Replace the block with the next frames. An empty block marks the end.
    pub fn read(&mut self, block: &mut Block) -> Result<()> {
        let frames = self.remaining.min(BLOCK as u64) as usize;
        let frame_bytes = self.sample_bytes * usize::from(self.channels);
        self.bytes.resize(frames * frame_bytes, 0);
        self.file.read_exact(&mut self.bytes)?;
        self.remaining -= frames as u64;
        block.clear();
        for frame in self.bytes.chunks_exact(frame_bytes) {
            let left = self.sample(&frame[..self.sample_bytes]);
            let right = self.sample(&frame[frame_bytes - self.sample_bytes..]);
            if !left.is_finite() || !right.is_finite() {
                return Err(message("master_format"));
            }
            block.push([left, right]);
        }
        Ok(())
    }

    fn sample(&self, bytes: &[u8]) -> f64 {
        match *bytes {
            [a, b, c, d, e, f, g, h] if self.float => f64::from_le_bytes([a, b, c, d, e, f, g, h]),
            [a, b, c, d] if self.float => f64::from(f32::from_le_bytes([a, b, c, d])),
            [a, b, c, d] => f64::from(i32::from_le_bytes([a, b, c, d])) / 2_147_483_648.0,
            [a, b, c] => f64::from(i32::from_le_bytes([0, a, b, c])) / 2_147_483_648.0,
            [a, b] => f64::from(i16::from_le_bytes([a, b])) / 32_768.0,
            [a] => (f64::from(a) - 128.0) / 128.0,
            _ => f64::NAN,
        }
    }
}

/// Write a WAV file whose length is known before its first frame.
pub(crate) struct Sink {
    file: BufWriter<File>,
    format: WaveFormat,
    channels: u16,
    size: u64,
}

impl Sink {
    pub fn create(
        path: &Path,
        format: WaveFormat,
        frames: u64,
        rate: u32,
        channels: u16,
    ) -> Result<Self> {
        let mut file = BufWriter::new(File::create(path)?);
        header(&mut file, format, frames, rate, channels)?;
        let size = frames * u64::from(channels) * u64::from(format.encoding().1 / 8);
        Ok(Self {
            file,
            format,
            channels,
            size,
        })
    }

    pub fn write(&mut self, block: &[[f64; 2]]) -> Result<()> {
        for pair in block {
            for sample in &pair[..usize::from(self.channels)] {
                self.format.write_sample(&mut self.file, *sample as f32)?;
            }
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<()> {
        if self.size % 2 == 1 {
            self.file.write_all(&[0])?;
        }
        self.file.flush()?;
        Ok(self.file.get_ref().sync_all()?)
    }
}
