//! Checks a FAISS `.index` file before the engine may open it.
//!
//! The engine adds up the list sizes without looking for an overflow, so a crafted file could make
//! it write outside its memory. This reader follows the same layout and only does checked sums.
use crate::error::{message, Result};
use std::{
    fs::File,
    io::{BufReader, Read},
    path::Path,
};

pub(super) const MAX_BYTES: u64 = 1024 * 1024 * 1024;
const FLOAT: u64 = 4;
const NUMBER: u64 = 8;

/// Width of the speech features in the index.
pub(super) fn check(path: &Path) -> Result<u32> {
    let file = File::open(path)?;
    let remaining = file.metadata()?.len();
    let index = Index {
        reader: BufReader::new(file),
        remaining,
    };
    (remaining <= MAX_BYTES)
        .then(|| index.width())
        .flatten()
        .ok_or_else(|| message("stem_voice_index"))
}

struct Index {
    reader: BufReader<File>,
    remaining: u64,
}

impl Index {
    /// Walk an `IndexIVFFlat` whose lists have to fill the rest of the file exactly.
    fn width(mut self) -> Option<u32> {
        self.tag(b"IwFl")?;
        let (width, vectors) = self.header()?;
        if !matches!(width, 256 | 768) || vectors == 0 {
            return None;
        }
        let vector = u64::from(width) * FLOAT;
        let lists = self.number()?;
        let probes = self.number()?;
        if lists == 0 || probes == 0 {
            return None;
        }
        self.tag(b"IxF2")?;
        self.expect((width, lists), Self::header)?;
        self.expect(lists.checked_mul(width.into())?, Self::number)?;
        self.skip(lists.checked_mul(vector)?)?;
        self.direct_map()?;
        self.tag(b"ilar")?;
        self.expect(lists, Self::number)?;
        self.expect(vector, Self::number)?;
        self.tag(b"full")?;
        self.expect(lists, Self::number)?;
        let mut stored = 0_u64;
        for _ in 0..lists {
            stored = stored.checked_add(self.number()?)?;
        }
        let bytes = stored.checked_mul(vector + NUMBER)?;
        (stored == vectors && bytes == self.remaining).then_some(width)
    }

    /// Feature width and vector count of a trained index that measures plain distances.
    fn header(&mut self) -> Option<(u32, u64)> {
        let width = self.word()?;
        let vectors = self.number()?;
        self.skip(2 * NUMBER)?;
        let trained = self.bytes::<1>()?[0] != 0;
        let metric = self.word()?;
        (trained && metric == 1).then_some((width, vectors))
    }

    fn direct_map(&mut self) -> Option<()> {
        let kind = self.bytes::<1>()?[0];
        let entries = self.number()?;
        self.skip(entries.checked_mul(NUMBER)?)?;
        match kind {
            0 | 1 => Some(()),
            2 => {
                let pairs = self.number()?;
                self.skip(pairs.checked_mul(2 * NUMBER)?)
            }
            _ => None,
        }
    }

    fn expect<T: PartialEq>(
        &mut self,
        expected: T,
        read: impl FnOnce(&mut Self) -> Option<T>,
    ) -> Option<()> {
        (read(self)? == expected).then_some(())
    }

    fn tag(&mut self, expected: &[u8; 4]) -> Option<()> {
        self.expect(*expected, Self::bytes)
    }

    fn word(&mut self) -> Option<u32> {
        self.bytes().map(u32::from_le_bytes)
    }

    fn number(&mut self) -> Option<u64> {
        self.bytes().map(u64::from_le_bytes)
    }

    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.remaining = self.remaining.checked_sub(N as u64)?;
        let mut bytes = [0; N];
        self.reader.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }

    fn skip(&mut self, count: u64) -> Option<()> {
        self.remaining = self.remaining.checked_sub(count)?;
        self.reader.seek_relative(count.try_into().ok()?).ok()
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    fn header(bytes: &mut Vec<u8>, width: u32, vectors: u64) {
        bytes.extend_from_slice(&width.to_le_bytes());
        bytes.extend_from_slice(&vectors.to_le_bytes());
        bytes.extend_from_slice(&[0; 16]);
        bytes.push(1);
        bytes.extend_from_slice(&1_u32.to_le_bytes());
    }

    /// An index with one centroid per list size and room for exactly `stored` vectors.
    pub(in crate::stems::voice) fn index(
        width: u32,
        vectors: u64,
        sizes: &[u64],
        stored: usize,
    ) -> Vec<u8> {
        let vector = width as usize * 4;
        let lists = sizes.len() as u64;
        let mut bytes = b"IwFl".to_vec();
        header(&mut bytes, width, vectors);
        bytes.extend_from_slice(&lists.to_le_bytes());
        bytes.extend_from_slice(&1_u64.to_le_bytes());
        bytes.extend_from_slice(b"IxF2");
        header(&mut bytes, width, lists);
        bytes.extend_from_slice(&(lists * u64::from(width)).to_le_bytes());
        bytes.resize(bytes.len() + sizes.len() * vector, 0);
        bytes.extend_from_slice(&[0; 9]);
        bytes.extend_from_slice(b"ilar");
        bytes.extend_from_slice(&lists.to_le_bytes());
        bytes.extend_from_slice(&(vector as u64).to_le_bytes());
        bytes.extend_from_slice(b"full");
        bytes.extend_from_slice(&lists.to_le_bytes());
        for size in sizes {
            bytes.extend_from_slice(&size.to_le_bytes());
        }
        bytes.resize(bytes.len() + stored * (vector + 8), 0);
        bytes
    }

    fn checked(bytes: &[u8]) -> Result<u32> {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), bytes).unwrap();
        check(file.path())
    }

    #[test]
    fn accepts_an_index_whose_lists_fill_the_file() {
        assert_eq!(checked(&index(256, 3, &[1, 2], 3)).unwrap(), 256);
        assert_eq!(checked(&index(768, 2, &[2], 2)).unwrap(), 768);
    }

    #[test]
    fn refuses_list_sizes_that_overflow_or_do_not_fit() {
        for bytes in [
            index(256, 1, &[u64::MAX, 2], 1),
            index(256, 1, &[1 << 54, 0], 1),
            index(256, 4, &[1, 2], 3),
            index(256, 3, &[1, 2], 4),
            index(256, 3, &[1, 2], 2),
            index(192, 3, &[1, 2], 3),
            index(256, 0, &[0], 0),
        ] {
            assert_eq!(checked(&bytes).unwrap_err().to_string(), "stem_voice_index");
        }
    }

    #[test]
    fn refuses_every_shortened_file() {
        let bytes = index(256, 1, &[1], 1);
        for length in (0..bytes.len()).step_by(7) {
            assert!(checked(&bytes[..length]).is_err(), "{length}");
        }
    }
}
