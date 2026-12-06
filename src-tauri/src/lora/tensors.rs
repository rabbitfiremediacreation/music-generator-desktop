use crate::{
    catalog::hugging_face::gguf,
    error::{message, Result},
};
use serde::Deserialize;
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

#[derive(Deserialize)]
pub(super) struct Tensor {
    pub dtype: String,
    pub shape: Vec<u64>,
    pub data_offsets: [u64; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Format {
    Peft,
    Yue,
    MusicGen,
}

pub(super) fn invalid() -> crate::error::Error {
    message("lora_invalid_weights")
}

/// Validate a plain PEFT payload and report the input and output dimensions of each pair.
pub(super) fn read_pairs(path: &Path) -> Result<BTreeMap<String, [u64; 2]>> {
    load_pairs(path, Format::Peft)
}

pub(super) fn load_pairs(path: &Path, format: Format) -> Result<BTreeMap<String, [u64; 2]>> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    let mut prefix = Vec::new();
    file.take(HEADER_LIMIT).read_to_end(&mut prefix)?;
    prefix_pairs(&prefix, length, format)
}

pub(super) const HEADER_LIMIT: u64 = 8 + 1024 * 1024;

pub(super) fn header(
    prefix: &[u8],
    length: u64,
) -> Result<(BTreeMap<String, Tensor>, u64, serde_json::Value)> {
    let size = u64::from_le_bytes(
        prefix
            .get(..8)
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(invalid)?,
    );
    if !(2..=1024 * 1024).contains(&size) {
        return Err(invalid());
    }
    let body_bytes = length.checked_sub(8 + size).ok_or_else(invalid)?;
    let header = prefix.get(8..8 + size as usize).ok_or_else(invalid)?;
    let mut contents: BTreeMap<String, serde_json::Value> =
        serde_json::from_slice(header).map_err(|_| invalid())?;
    let metadata = contents.remove("__metadata__").unwrap_or_default();
    let tensors: BTreeMap<_, Tensor> = contents
        .into_iter()
        .map(|(name, tensor)| {
            serde_json::from_value::<Tensor>(tensor)
                .map(|tensor| (name, tensor))
                .map_err(|_| invalid())
        })
        .collect::<Result<_>>()?;
    let mut ranges = Vec::new();
    for tensor in tensors.values() {
        let width = match tensor.dtype.as_str() {
            "F32" => 4,
            "F16" | "BF16" => 2,
            _ => return Err(invalid()),
        };
        let [first, end] = tensor.data_offsets;
        if !(1..=2).contains(&tensor.shape.len())
            || tensor.shape.iter().any(|dim| !(1..=32_768).contains(dim))
            || end > body_bytes
            || end.checked_sub(first) != Some(tensor.shape.iter().product::<u64>() * width)
        {
            return Err(invalid());
        }
        ranges.push((first, end));
    }
    ranges.sort_unstable();
    let mut offset = 0;
    for (start, end) in ranges {
        if start != offset {
            return Err(invalid());
        }
        offset = end;
    }
    if tensors.is_empty() || offset != body_bytes {
        return Err(invalid());
    }
    Ok((tensors, 8 + size, metadata))
}

pub(super) fn prefix_pairs(
    prefix: &[u8],
    length: u64,
    format: Format,
) -> Result<BTreeMap<String, [u64; 2]>> {
    let (tensors, _, _) = header(prefix, length)?;
    let mut pairs = BTreeMap::new();
    for (name, tensor) in &tensors {
        let [rows, cols] = tensor.shape.as_slice() else {
            return Err(invalid());
        };
        let Some((module, suffix)) = name.rsplit_once(".lora_") else {
            return Err(invalid());
        };
        let opposite = match (suffix, format) {
            ("B.weight" | "B.default.weight", _) => continue,
            ("B" | "up.weight", Format::Yue) | ("embedding_B", Format::MusicGen) => continue,
            ("A.weight", _) => "B.weight",
            ("A.default.weight", Format::Peft | Format::MusicGen) => "B.default.weight",
            ("A", Format::Yue) => "B",
            ("down.weight", Format::Yue) => "up.weight",
            ("embedding_A", Format::MusicGen) => "embedding_B",
            _ => return Err(invalid()),
        };
        let counterpart = format!("{module}.lora_{opposite}");
        let [out, rank] = tensors
            .get(&counterpart)
            .ok_or_else(invalid)?
            .shape
            .as_slice()
        else {
            return Err(invalid());
        };
        if format == Format::MusicGen
            && (suffix == "embedding_A")
                != module.starts_with("base_model.model.decoder.model.decoder.embed_tokens.")
        {
            return Err(invalid());
        }
        let shape = if suffix == "embedding_A" {
            [*out, *cols]
        } else {
            [*cols, *out]
        };
        if rank != rows || *rank > 1024 || pairs.insert(module.to_owned(), shape).is_some() {
            return Err(invalid());
        }
    }
    if pairs.is_empty() || pairs.len() * 2 != tensors.len() {
        return Err(invalid());
    }
    Ok(pairs)
}

pub(super) fn verify_ace_dimensions(adapter: &Path, base: &Path) -> Result<()> {
    let mut header = Vec::new();
    File::open(base)?
        .take(8 * 1024 * 1024)
        .read_to_end(&mut header)?;
    let matrices = gguf::matrix_shapes(&header).ok_or_else(|| message("lora_incompatible"))?;
    for (module, shape) in read_pairs(adapter)? {
        let name = module.strip_prefix("base_model.model.").unwrap_or(&module);
        let prefix = if name.starts_with("decoder.") {
            ""
        } else {
            "decoder."
        };
        if matrices.get(format!("{prefix}{name}.weight").as_str()) != Some(&shape) {
            return Err(message("lora_incompatible"));
        }
    }
    Ok(())
}

pub(super) fn verify_pytorch_dimensions(adapter: &Path, base: &Path, prefix: &str) -> Result<()> {
    let mut buffer = Vec::new();
    File::open(base)?
        .take(HEADER_LIMIT)
        .read_to_end(&mut buffer)?;
    let incompatible = || message("lora_incompatible");
    let length = u64::from_le_bytes(
        buffer
            .get(..8)
            .and_then(|bytes| bytes.try_into().ok())
            .ok_or_else(incompatible)?,
    );
    let length = usize::try_from(length).map_err(|_| incompatible())?;
    let end = length.checked_add(8).ok_or_else(incompatible)?;
    let header = buffer.get(8..end).ok_or_else(incompatible)?;
    let matrices: BTreeMap<String, serde_json::Value> = serde_json::from_slice(header)?;
    for (name, [input, output]) in read_pairs(adapter)? {
        let name = name
            .strip_prefix("base_model.model.")
            .ok_or_else(incompatible)?;
        if matrices
            .get(&format!("{prefix}{name}.weight"))
            .map(|entry| &entry["shape"])
            != Some(&serde_json::json!([output, input]))
        {
            return Err(incompatible());
        }
    }
    Ok(())
}
