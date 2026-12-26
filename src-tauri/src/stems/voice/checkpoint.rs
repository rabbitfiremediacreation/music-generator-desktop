//! Checks a `.pth` voice before the engine may open it. Nothing in the file is ever executed.
//!
//! The archive has to be intact, and its pickle may only use the instructions and names that the
//! engine's own reader knows. That reader neither compares checksums nor limits memo numbers.
use crate::error::{message, Result};
use std::{fs::File, io::Read, path::Path};
use zip::{CompressionMethod, ZipArchive};

pub(super) const MAX_BYTES: u64 = 512 * 1024 * 1024;
const MAX_PICKLE_BYTES: u64 = 1024 * 1024;
const MAX_MEMO: u32 = 1 << 16;
const GLOBALS: [(&str, &str); 5] = [
    ("collections", "OrderedDict"),
    ("torch._utils", "_rebuild_tensor_v2"),
    ("torch", "FloatStorage"),
    ("torch", "HalfStorage"),
    ("torch", "BFloat16Storage"),
];

/// Width of the speech features the voice was trained on, if the file states its version.
pub(super) fn check(path: &Path) -> Result<Option<u32>> {
    let invalid = || message("stem_voice_checkpoint");
    let file = File::open(path)?;
    if file.metadata()?.len() > MAX_BYTES {
        return Err(invalid());
    }
    let pickle = read_archive(file).ok_or_else(invalid)?;
    let facts = Pickle(&pickle).facts().ok_or_else(invalid)?;
    if !facts.weight || !facts.pitch {
        return Err(invalid());
    }
    Ok(facts.width)
}

/// Read every entry to its end, which compares its checksum, and return the only `data.pkl`.
fn read_archive(file: File) -> Option<Vec<u8>> {
    let mut archive = ZipArchive::new(file).ok()?;
    let mut pickle = None;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).ok()?;
        if entry.compression() != CompressionMethod::Stored {
            return None;
        }
        if entry.name().ok()?.rsplit('/').next() != Some("data.pkl") {
            std::io::copy(&mut entry, &mut std::io::sink()).ok()?;
            continue;
        }
        if pickle.is_some() || entry.size() > MAX_PICKLE_BYTES {
            return None;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).ok()?;
        pickle = Some(bytes);
    }
    pickle
}

#[derive(Default)]
struct Facts {
    weight: bool,
    pitch: bool,
    width: Option<u32>,
}

impl Facts {
    /// Remember the entries a finished voice has and a training checkpoint lacks.
    fn note(&mut self, previous: &str, text: &str) {
        match (previous, text) {
            ("version", "v1") => self.width = Some(256),
            ("version", "v2") => self.width = Some(768),
            (_, "weight") => self.weight = true,
            (_, "f0") => self.pitch = true,
            _ => {}
        }
    }
}

struct Pickle<'a>(&'a [u8]);

impl<'a> Pickle<'a> {
    /// Walk all instructions up to the end marker and refuse everything the engine does not know.
    fn facts(mut self) -> Option<Facts> {
        let mut facts = Facts::default();
        let mut previous = "";
        loop {
            match self.byte()? {
                b'.' => return Some(facts),
                b'('
                | b'0'
                | b'N'
                | b')'
                | b']'
                | b'}'
                | b't'
                | b'R'
                | b'a'
                | b'e'
                | b's'
                | b'u'
                | b'b'
                | b'Q'
                | 0x85..=0x89
                | 0x93 => {}
                0x80 | b'K' | b'q' | b'h' => drop(self.take(1)?),
                b'M' => drop(self.take(2)?),
                b'J' => drop(self.take(4)?),
                0x95 => drop(self.take(8)?),
                b'r' | b'j' => {
                    if self.length()? >= MAX_MEMO {
                        return None;
                    }
                }
                0x8a => {
                    let length = self.byte().filter(|length| *length <= 4)?;
                    self.take(length.into())?;
                }
                code @ (b'X' | 0x8c) => {
                    let length = if code == b'X' {
                        self.length()?
                    } else {
                        self.byte()?.into()
                    };
                    let text = std::str::from_utf8(self.take(length as usize)?).ok()?;
                    facts.note(previous, text);
                    previous = text;
                }
                b'c' => {
                    let global = (self.line()?, self.line()?);
                    if !GLOBALS.contains(&global) {
                        return None;
                    }
                }
                _ => return None,
            }
        }
    }

    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(count)?;
        self.0 = tail;
        Some(head)
    }

    fn byte(&mut self) -> Option<u8> {
        self.take(1).map(|bytes| bytes[0])
    }

    fn length(&mut self) -> Option<u32> {
        self.take(4)?.try_into().ok().map(u32::from_le_bytes)
    }

    fn line(&mut self) -> Option<&'a str> {
        let end = self.0.iter().position(|byte| *byte == b'\n')?;
        let line = std::str::from_utf8(self.take(end)?).ok()?;
        self.take(1)?;
        Some(line)
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::io::Write;
    use zip::{write::SimpleFileOptions, ZipWriter};

    /// `{"weight": {}, "f0": 1, "version": "v2"}`, preceded by further instructions.
    pub(in crate::stems::voice) fn pickle(before: &[u8]) -> Vec<u8> {
        let mut bytes = b"\x80\x02".to_vec();
        bytes.extend_from_slice(before);
        bytes.extend_from_slice(b"}(X\x06\0\0\0weight}X\x02\0\0\0f0K\x01");
        bytes.extend_from_slice(b"X\x07\0\0\0versionX\x02\0\0\0v2u.");
        bytes
    }

    pub(in crate::stems::voice) fn write(
        path: &Path,
        pickle: &[u8],
        compression: CompressionMethod,
    ) {
        let mut archive = ZipWriter::new(File::create(path).unwrap());
        let options = SimpleFileOptions::default().compression_method(compression);
        for (name, bytes) in [("voice/data.pkl", pickle), ("voice/data/0", &[7; 64])] {
            archive.start_file(name, options).unwrap();
            archive.write_all(bytes).unwrap();
        }
        archive.finish().unwrap();
    }

    fn checked(pickle: &[u8]) -> Result<Option<u32>> {
        let file = tempfile::NamedTempFile::new().unwrap();
        write(file.path(), pickle, CompressionMethod::Stored);
        check(file.path())
    }

    #[test]
    fn accepts_a_voice_and_reports_its_feature_width() {
        assert_eq!(checked(&pickle(b"")).unwrap(), Some(768));
        let known = pickle(b"ccollections\nOrderedDict\n)Rq\x01\x8a\x01\x05r\x10\0\0\0");
        assert_eq!(checked(&known).unwrap(), Some(768));
    }

    #[test]
    fn refuses_code_unknown_instructions_and_excessive_numbers() {
        for before in [
            b"cposix\nsystem\nX\x02\0\0\0id\x85R".as_slice(),
            b"cbuiltins\neval\n",
            b"ctorch\nload\n",
            b"i__main__\nrun\n",
            b"P1\n",
            b"r\xf0\xff\xff\xff",
            b"j\0\0\x01\0",
            b"\x8a\x08\xff\xff\xff\xff\xff\xff\xff\x7f",
            b"X\xff\xff\xff\xff",
        ] {
            assert_eq!(
                checked(&pickle(before)).unwrap_err().to_string(),
                "stem_voice_checkpoint",
                "{before:?}"
            );
        }
    }

    #[test]
    fn refuses_training_states_cut_pickles_and_compressed_archives() {
        assert!(checked(b"\x80\x02}(X\x05\0\0\0model}u.").is_err());
        let complete = pickle(b"");
        assert!(checked(&complete[..complete.len() - 1]).is_err());
        let file = tempfile::NamedTempFile::new().unwrap();
        write(file.path(), &complete, CompressionMethod::Deflated);
        assert!(check(file.path()).is_err());
    }

    #[test]
    fn refuses_a_file_with_a_single_flipped_bit_in_its_weights_or_a_missing_end() {
        let file = tempfile::NamedTempFile::new().unwrap();
        write(file.path(), &pickle(b""), CompressionMethod::Stored);
        let intact = std::fs::read(file.path()).unwrap();
        let mut damaged = intact.clone();
        let weights = damaged
            .windows(64)
            .position(|part| part == [7; 64])
            .unwrap();
        damaged[weights + 20] ^= 1;
        for bytes in [&damaged, &intact[..intact.len() / 2], b"no archive"] {
            std::fs::write(file.path(), bytes).unwrap();
            assert!(check(file.path()).is_err());
        }
    }
}
