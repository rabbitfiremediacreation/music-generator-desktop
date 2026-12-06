use crate::{
    catalog::hugging_face::gguf,
    error::{message, Result},
};
use serde::Deserialize;
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

#[derive(Deserialize)]
struct Tensor {
    dtype: String,
    shape: [u64; 2],
    data_offsets: [u64; 2],
}

fn invalid() -> crate::error::Error {
    message("lora_invalid_weights")
}

/// Validate a plain PEFT payload and report the input and output dimensions of each pair.
pub(super) fn read_pairs(path: &Path) -> Result<BTreeMap<String, [u64; 2]>> {
    let mut file = File::open(path)?;
    let mut size = [0; 8];
    file.read_exact(&mut size)?;
    let size = u64::from_le_bytes(size);
    if !(2..=1024 * 1024).contains(&size) {
        return Err(invalid());
    }
    let body_bytes = file
        .metadata()?
        .len()
        .checked_sub(8 + size)
        .ok_or_else(invalid)?;
    let mut header = vec![0; size as usize];
    file.read_exact(&mut header)?;
    let mut contents: BTreeMap<String, serde_json::Value> =
        serde_json::from_slice(&header).map_err(|_| invalid())?;
    contents.remove("__metadata__");
    let tensors: BTreeMap<_, Tensor> = contents
        .into_iter()
        .map(|(name, tensor)| {
            serde_json::from_value::<Tensor>(tensor)
                .map(|tensor| (name, tensor))
                .map_err(|_| invalid())
        })
        .collect::<Result<_>>()?;
    let mut ranges = Vec::new();
    let mut pairs = BTreeMap::new();
    for (name, tensor) in &tensors {
        let [rows, cols] = tensor.shape;
        let width = match tensor.dtype.as_str() {
            "F32" => 4,
            "F16" | "BF16" => 2,
            _ => return Err(invalid()),
        };
        let [first, end] = tensor.data_offsets;
        if !(1..=32_768).contains(&rows)
            || !(1..=32_768).contains(&cols)
            || end > body_bytes
            || end.checked_sub(first) != Some(rows * cols * width)
        {
            return Err(invalid());
        }
        ranges.push((first, end));
        let Some((module, suffix)) = name.rsplit_once(".lora_") else {
            return Err(invalid());
        };
        match suffix {
            "B.weight" | "B.default.weight" => (),
            "A.weight" | "A.default.weight" => {
                let b = format!("{module}.lora_B{}", &suffix[1..]);
                let [out, rank] = tensors.get(&b).ok_or_else(invalid)?.shape;
                if rank != rows
                    || rank > 1024
                    || pairs.insert(module.to_owned(), [cols, out]).is_some()
                {
                    return Err(invalid());
                }
            }
            _ => return Err(invalid()),
        }
    }
    ranges.sort_unstable();
    let mut offset = 0;
    for (start, end) in ranges {
        if start != offset {
            return Err(invalid());
        }
        offset = end;
    }
    if pairs.is_empty() || pairs.len() * 2 != tensors.len() || offset != body_bytes {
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
