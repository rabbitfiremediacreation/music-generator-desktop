//! Reads the GGUF files the app keeps in its models folder.

use anyhow::{bail, ensure, Context, Result};
use half::{bf16, f16};
use mlx_rs::Array;
use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read, Seek},
    os::unix::fs::FileExt,
    path::Path,
};

const MAGIC: [u8; 4] = *b"GGUF";
const VERSION: u32 = 3;
/// Every tensor starts at a multiple of this many bytes, as no file of the app says otherwise.
const ALIGNMENT: u64 = 32;
/// Kinds of values the trainer reads or has to tell apart.
const NUMBER: u32 = 4;
const TEXT: u32 = 8;
const LIST: u32 = 9;
/// Numbers of a Q8_0 block, which share a scale in front of them.
const BLOCK: usize = 32;
const SCALE_BYTES: usize = size_of::<f16>();

/// How the numbers of a tensor are stored.
#[derive(Clone, Copy)]
enum Format {
    F32,
    Bf16,
    Q8,
}

struct Place {
    shape: Vec<i32>,
    format: Format,
    /// Bytes behind the header.
    start: u64,
}

pub struct Gguf {
    file: File,
    tensors: HashMap<String, Place>,
    lists: HashMap<String, Vec<String>>,
    numbers: HashMap<String, u32>,
    /// Where the tensors start.
    data: u64,
}

/// A value of the header that somebody may need.
enum Value {
    Number(u32),
    Texts(Vec<String>),
}

/// The numbers and texts of the header, in the order of the file.
struct Header(BufReader<File>);

impl Header {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut bytes = [0; N];
        self.0.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    fn number(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.bytes()?))
    }

    fn size(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.bytes()?))
    }

    fn text(&mut self) -> Result<String> {
        let length = self.size()?;
        let mut text = String::new();
        let read = self.0.by_ref().take(length).read_to_string(&mut text)?;
        ensure!(read as u64 == length, "The header of the model ends early");
        Ok(text)
    }

    /// Pass over a value that nobody needs.
    fn skip(&mut self, kind: u32) -> Result<()> {
        let bytes = match kind {
            0 | 1 | 7 => 1,
            2 | 3 => 2,
            4..=6 => 4,
            10..=12 => 8,
            TEXT => self.size()?,
            _ => bail!("The model has a value of the unknown kind {kind}"),
        };
        Ok(self.0.seek_relative(bytes as i64)?)
    }

    /// Read a value and return it if it is a whole number or a list of texts.
    fn value(&mut self) -> Result<Option<Value>> {
        let kind = self.number()?;
        if kind == NUMBER {
            return self.number().map(Value::Number).map(Some);
        }
        if kind != LIST {
            return self.skip(kind).map(|()| None);
        }
        let (kind, length) = (self.number()?, self.size()?);
        if kind == TEXT {
            let texts = (0..length).map(|_| self.text());
            return Ok(Some(Value::Texts(texts.collect::<Result<_>>()?)));
        }
        (0..length).try_for_each(|_| self.skip(kind))?;
        Ok(None)
    }

    fn place(&mut self) -> Result<Place> {
        let sizes = (0..self.number()?).map(|_| Ok(i32::try_from(self.size()?)?));
        let mut shape = sizes.collect::<Result<Vec<i32>>>()?;
        shape.reverse();
        let format = match self.number()? {
            0 => Format::F32,
            8 => Format::Q8,
            30 => Format::Bf16,
            other => bail!("The model has numbers of the unknown format {other}"),
        };
        Ok(Place {
            shape,
            format,
            start: self.size()?,
        })
    }
}

impl Format {
    /// The bytes of `count` numbers.
    fn bytes(self, count: usize) -> usize {
        match self {
            Self::F32 => count * size_of::<f32>(),
            Self::Bf16 => count * size_of::<bf16>(),
            Self::Q8 => count / BLOCK * (SCALE_BYTES + BLOCK),
        }
    }

    /// The numbers behind `bytes`. Shortened ones become FP32.
    fn decode(self, bytes: &[u8], shape: &[i32]) -> Array {
        match self {
            Self::F32 => {
                let numbers = bytes.as_chunks().0.iter().copied();
                Array::from_iter(numbers.map(f32::from_le_bytes), shape)
            }
            Self::Bf16 => {
                let numbers = bytes.as_chunks().0.iter().copied();
                Array::from_iter(numbers.map(bf16::from_le_bytes), shape)
            }
            Self::Q8 => {
                let blocks = bytes.as_chunks::<{ SCALE_BYTES + BLOCK }>().0.iter();
                Array::from_iter(blocks.flat_map(unpack), shape)
            }
        }
    }
}

/// The numbers of one Q8_0 block.
fn unpack(block: &[u8; SCALE_BYTES + BLOCK]) -> impl Iterator<Item = f32> + '_ {
    let (scale, numbers) = block.split_at(SCALE_BYTES);
    let scale = f16::from_le_bytes([scale[0], scale[1]]).to_f32();
    numbers
        .iter()
        .map(move |number| scale * f32::from(number.cast_signed()))
}

impl Gguf {
    pub fn open(path: &Path) -> Result<Self> {
        Self::read_header(File::open(path)?)
            .with_context(|| format!("Could not read {}", path.display()))
    }

    fn read_header(file: File) -> Result<Self> {
        let mut header = Header(BufReader::new(file.try_clone()?));
        ensure!(
            header.bytes()? == MAGIC && header.number()? == VERSION,
            "The model is not a GGUF file of version {VERSION}"
        );
        let (tensor_count, value_count) = (header.size()?, header.size()?);
        let (mut lists, mut numbers) = (HashMap::new(), HashMap::new());
        for _ in 0..value_count {
            let name = header.text()?;
            match header.value()? {
                Some(Value::Number(number)) => {
                    numbers.insert(name, number);
                }
                Some(Value::Texts(list)) => {
                    lists.insert(name, list);
                }
                None => {}
            }
        }
        let tensors = (0..tensor_count).map(|_| Ok((header.text()?, header.place()?)));
        Ok(Self {
            tensors: tensors.collect::<Result<_>>()?,
            data: header.0.stream_position()?.next_multiple_of(ALIGNMENT),
            lists,
            numbers,
            file,
        })
    }

    /// Take a list of texts out of the description of the model.
    pub fn take_list(&mut self, name: &str) -> Result<Vec<String>> {
        let list = self.lists.remove(name);
        list.with_context(|| format!("The model file lacks {name}"))
    }

    /// A whole number of the description of the model, if it has one of this name.
    pub fn number(&self, name: &str) -> Option<u32> {
        self.numbers.get(name).copied()
    }

    /// Read one tensor. The others cost nothing.
    pub fn tensor(&self, name: &str) -> Result<Array> {
        let place = self.tensors.get(name);
        let place = place.with_context(|| format!("The model file lacks {name}"))?;
        let count = place.shape.iter().product::<i32>() as usize;
        let mut bytes = vec![0; place.format.bytes(count)];
        self.file
            .read_exact_at(&mut bytes, self.data + place.start)?;
        Ok(place.format.decode(&bytes, &place.shape))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mlx_rs::Dtype;

    fn text(text: &str) -> Vec<u8> {
        [&(text.len() as u64).to_le_bytes(), text.as_bytes()].concat()
    }

    fn numbers(numbers: &[u32]) -> Vec<u8> {
        numbers.iter().copied().flat_map(u32::to_le_bytes).collect()
    }

    fn sizes(sizes: &[u64]) -> Vec<u8> {
        sizes.iter().copied().flat_map(u64::to_le_bytes).collect()
    }

    /// Three tensors behind values of several kinds.
    fn file() -> Vec<u8> {
        let mut file = [
            [&MAGIC[..], &numbers(&[VERSION]), &sizes(&[3, 4])].concat(),
            [text("name"), numbers(&[TEXT]), text("test")].concat(),
            [text("depth"), numbers(&[4, 7])].concat(),
            [
                text("levels"),
                numbers(&[LIST, 5]),
                sizes(&[2]),
                numbers(&[8, 5]),
            ]
            .concat(),
            [
                text("words"),
                numbers(&[LIST, TEXT]),
                sizes(&[2]),
                text("a"),
                text("é"),
            ]
            .concat(),
            [
                text("plain"),
                numbers(&[2]),
                sizes(&[1, 2]),
                numbers(&[0]),
                sizes(&[0]),
            ]
            .concat(),
            [
                text("short"),
                numbers(&[1]),
                sizes(&[2]),
                numbers(&[30]),
                sizes(&[32]),
            ]
            .concat(),
            [
                text("small"),
                numbers(&[1]),
                sizes(&[32]),
                numbers(&[8]),
                sizes(&[64]),
            ]
            .concat(),
        ]
        .concat();
        let mut place = |bytes: &[u8]| {
            file.resize(file.len().next_multiple_of(ALIGNMENT as usize), 0);
            file.extend(bytes);
        };
        place(&[1.5_f32, -2.0].map(f32::to_le_bytes).concat());
        place(&[bf16::ONE, bf16::NEG_ONE].map(bf16::to_le_bytes).concat());
        let scaled: Vec<u8> = (0..32)
            .map(|number: i8| (number - 16).cast_unsigned())
            .collect();
        place(&[&f16::from_f32(0.5).to_le_bytes()[..], &scaled].concat());
        file
    }

    #[test]
    fn tensors_and_lists_are_found_behind_other_values() {
        let path = std::env::temp_dir().join(format!("ace-gguf-{}", std::process::id()));
        std::fs::write(&path, file()).unwrap();
        let mut model = Gguf::open(&path).unwrap();
        assert_eq!(model.take_list("words").unwrap(), ["a", "é"]);
        assert!(model.take_list("levels").is_err());
        assert_eq!(
            (model.number("depth"), model.number("name")),
            (Some(7), None)
        );
        let plain = model.tensor("plain").unwrap();
        assert_eq!(
            (plain.shape(), plain.as_slice::<f32>()),
            (&[2, 1][..], &[1.5, -2.0][..])
        );
        let short = model.tensor("short").unwrap();
        assert_eq!(short.dtype(), Dtype::Bfloat16);
        assert_eq!(short.as_slice::<bf16>(), [bf16::ONE, bf16::NEG_ONE]);
        let small = model.tensor("small").unwrap();
        assert_eq!(small.as_slice::<f32>()[..3], [-8.0, -7.5, -7.0]);
        assert!(model.tensor("other").is_err());
        std::fs::remove_file(path).unwrap();
    }
}
