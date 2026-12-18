use super::Weights;
use crate::error::{Error, Result};
use crate::lora::tensors::{invalid, Tensor};
use half::{bf16, f16};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;

#[cfg(target_os = "macos")]
#[link(name = "Accelerate", kind = "framework")]
unsafe extern "C" {
    fn cblas_sgemm(
        layout: i32,
        trans_a: i32,
        trans_b: i32,
        rows: i32,
        cols: i32,
        rank: i32,
        alpha: f32,
        up: *const f32,
        up_stride: i32,
        down: *const f32,
        down_stride: i32,
        beta: f32,
        result: *mut f32,
        result_stride: i32,
    );
}

/// Build a private GGUF for this job and keep the catalog checkpoint immutable.
pub(in crate::lora) fn apply(
    base: &Path,
    root: &Path,
    weights: Weights,
    strength: f32,
    cancel: &CancellationToken,
) -> Result<(TempDir, PathBuf)> {
    let filename = base.file_name().ok_or_else(invalid)?;
    let base = base.canonicalize()?;
    let original = File::open(&base)?;
    let matrices = weights.bind(&original)?;
    let directory = tempfile::Builder::new()
        .prefix("music-job-")
        .tempdir_in(root)?;
    let target = directory.path().join(filename);
    copy_checkpoint(&base, &target, cancel)?;
    let mut output = OpenOptions::new().write(true).open(&target)?;
    for (name, layer) in &weights.layers {
        check_cancel(cancel)?;
        let matrix = matrices.get(name).ok_or_else(invalid)?;
        let down = read_adapter(&weights, &layer.down)?;
        let up = read_adapter(&weights, &layer.up)?;
        let mut raw =
            vec![0; usize::try_from(matrix.bytes().ok_or_else(invalid)?).map_err(|_| invalid())?];
        read_at(&original, &mut raw, matrix.offset)?;
        let mut base_values = unpack(&raw, matrix.storage);
        let rank = i32::try_from(layer.down.shape[0]).map_err(|_| invalid())?;
        let [cols, rows] = matrix.shape.map(|dim| dim as i32);
        if let Some(magnitude) = &layer.magnitude {
            let magnitude = read_adapter(&weights, magnitude)?;
            let mut merged = base_values.clone();
            product(&mut merged, &up, &down, rows, cols, rank, weights.scaling);
            for ((original, merged), magnitude) in base_values
                .chunks_exact_mut(cols as usize)
                .zip(merged.chunks_exact(cols as usize))
                .zip(magnitude)
            {
                let norm = merged
                    .iter()
                    .map(|value| value * value)
                    .sum::<f32>()
                    .sqrt()
                    .max(1.0e-8);
                for (value, adapted) in original.iter_mut().zip(merged) {
                    *value += strength * (*adapted * magnitude / norm - *value);
                }
            }
        } else {
            product(
                &mut base_values,
                &up,
                &down,
                rows,
                cols,
                rank,
                strength * weights.scaling,
            );
        }
        let limit = match matrix.storage {
            1 => 65_504.0,
            2 => 65_504.0 * 8.0,
            8 => 65_504.0 * 127.0,
            30 => bf16::MAX.to_f32(),
            _ => f32::MAX,
        };
        if base_values
            .iter()
            .any(|value| !value.is_finite() || value.abs() > limit)
        {
            return Err(invalid());
        }
        pack(&base_values, &mut raw, matrix.storage);
        output.seek(SeekFrom::Start(matrix.offset))?;
        output.write_all(&raw)?;
    }
    check_cancel(cancel)?;
    Ok((directory, target))
}

fn copy_checkpoint(source: &Path, target: &Path, cancel: &CancellationToken) -> Result<()> {
    check_cancel(cancel)?;
    #[cfg(target_os = "macos")]
    if clone_checkpoint(source, target)? {
        return Ok(());
    }
    let mut source = File::open(source)?;
    let mut destination = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)?;
    let mut buf = vec![0; 1024 * 1024];
    loop {
        check_cancel(cancel)?;
        let bytes = source.read(&mut buf)?;
        if bytes == 0 {
            return Ok(());
        }
        destination.write_all(&buf[..bytes])?;
    }
}

#[cfg(target_os = "macos")]
fn clone_checkpoint(source: &Path, target: &Path) -> Result<bool> {
    use std::{
        ffi::CString,
        os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    };
    let from = CString::new(source.as_os_str().as_bytes()).map_err(|_| invalid())?;
    let to = CString::new(target.as_os_str().as_bytes()).map_err(|_| invalid())?;
    // Both paths are NUL-terminated, and the destination is inside our private directory.
    if unsafe { libc::clonefile(from.as_ptr(), to.as_ptr(), 0) } != 0 {
        return Ok(false);
    }
    if !target.symlink_metadata()?.is_file() {
        return Err(invalid());
    }
    std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o600))?;
    Ok(true)
}

fn check_cancel(cancel: &CancellationToken) -> Result<()> {
    if cancel.is_cancelled() {
        Err(Error::Cancelled)
    } else {
        Ok(())
    }
}

fn read_at(mut file: &File, bytes: &mut [u8], offset: u64) -> Result<()> {
    file.seek(SeekFrom::Start(offset))?;
    Ok(file.read_exact(bytes)?)
}

fn read_adapter(weights: &Weights, tensor: &Tensor) -> Result<Vec<f32>> {
    let [start, end] = tensor.data_offsets;
    let mut raw = vec![0; usize::try_from(end - start).map_err(|_| invalid())?];
    read_at(&weights.file, &mut raw, weights.start + start)?;
    let storage = match tensor.dtype.as_str() {
        "F32" => 0,
        "F16" => 1,
        "BF16" => 30,
        _ => return Err(invalid()),
    };
    let result = unpack(&raw, storage);
    if result.iter().any(|value| !value.is_finite()) {
        return Err(invalid());
    }
    Ok(result)
}

fn product(
    result: &mut [f32],
    up: &[f32],
    down: &[f32],
    rows: i32,
    cols: i32,
    rank: i32,
    scale: f32,
) {
    assert_eq!(result.len(), rows as usize * cols as usize);
    assert_eq!(up.len(), rows as usize * rank as usize);
    assert_eq!(down.len(), rank as usize * cols as usize);
    // Sizes and strides above cover the contiguous row-major arrays passed to BLAS.
    unsafe {
        #[cfg(target_os = "macos")]
        cblas_sgemm(
            101,
            111,
            111,
            rows,
            cols,
            rank,
            scale,
            up.as_ptr(),
            rank,
            down.as_ptr(),
            cols,
            1.0,
            result.as_mut_ptr(),
            cols,
        );
        #[cfg(not(target_os = "macos"))]
        matrixmultiply::sgemm(
            rows as usize,
            rank as usize,
            cols as usize,
            scale,
            up.as_ptr(),
            rank as isize,
            1,
            down.as_ptr(),
            cols as isize,
            1,
            1.0,
            result.as_mut_ptr(),
            cols as isize,
            1,
        );
    }
}

fn unpack(raw: &[u8], storage: u32) -> Vec<f32> {
    match storage {
        0 => raw
            .as_chunks::<4>()
            .0
            .iter()
            .map(|bytes| f32::from_le_bytes(*bytes))
            .collect(),
        1 => raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|bytes| f16::from_le_bytes(*bytes).to_f32())
            .collect(),
        30 => raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|bytes| bf16::from_le_bytes(*bytes).to_f32())
            .collect(),
        2 => raw
            .as_chunks::<18>()
            .0
            .iter()
            .flat_map(|block| {
                let scale = f16::from_le_bytes([block[0], block[1]]).to_f32();
                [0, 4].into_iter().flat_map(move |shift| {
                    block[2..]
                        .iter()
                        .map(move |byte| f32::from(((byte >> shift) & 15) as i8 - 8) * scale)
                })
            })
            .collect(),
        8 => raw
            .as_chunks::<34>()
            .0
            .iter()
            .flat_map(|block| {
                let scale = f16::from_le_bytes([block[0], block[1]]).to_f32();
                block[2..]
                    .iter()
                    .map(move |value| scale * f32::from(*value as i8))
            })
            .collect(),
        _ => unreachable!("checked GGUF storage"),
    }
}

fn pack(values: &[f32], raw: &mut [u8], storage: u32) {
    match storage {
        0 => raw
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(values)
            .for_each(|(bytes, value)| *bytes = value.to_le_bytes()),
        1 => raw
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(values)
            .for_each(|(bytes, value)| *bytes = f16::from_f32(*value).to_le_bytes()),
        30 => raw
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(values)
            .for_each(|(bytes, value)| *bytes = bf16::from_f32(*value).to_le_bytes()),
        2 => {
            for (block, values) in raw
                .as_chunks_mut::<18>()
                .0
                .iter_mut()
                .zip(values.as_chunks::<32>().0)
            {
                let peak = values.iter().copied().fold(0.0_f32, |peak, value| {
                    if value.abs() > peak.abs() {
                        value
                    } else {
                        peak
                    }
                });
                let scale = peak / -8.0;
                let stored = f16::from_f32(scale);
                block[..2].copy_from_slice(&stored.to_le_bytes());
                let reciprocal = if stored == f16::ZERO {
                    0.0
                } else {
                    scale.recip()
                };
                let quantize = |value: f32| (value * reciprocal + 8.5).clamp(0.0, 15.0) as u8;
                for (index, byte) in block[2..].iter_mut().enumerate() {
                    *byte = quantize(values[index]) | (quantize(values[index + 16]) << 4);
                }
            }
        }
        8 => {
            for (block, values) in raw
                .as_chunks_mut::<34>()
                .0
                .iter_mut()
                .zip(values.as_chunks::<32>().0)
            {
                let peak = values.iter().map(|value| value.abs()).fold(0.0, f32::max);
                let scale = peak / 127.0;
                let stored = f16::from_f32(scale);
                block[..2].copy_from_slice(&stored.to_le_bytes());
                let reciprocal = if stored == f16::ZERO {
                    0.0
                } else {
                    scale.recip()
                };
                for (byte, value) in block[2..].iter_mut().zip(values) {
                    *byte = (value * reciprocal).round().clamp(-127.0, 127.0) as i8 as u8;
                }
            }
        }
        _ => unreachable!("checked GGUF storage"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_scaled_low_rank_product_to_the_base() {
        let mut base = vec![1.0; 6];
        product(&mut base, &[1.0, 2.0], &[3.0, 4.0, 5.0], 2, 3, 1, 0.5);
        assert_eq!(base, [2.5, 3.0, 3.5, 4.0, 5.0, 6.0]);
    }

    #[test]
    fn reads_tensors_in_any_order() {
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(b"0123456789").unwrap();
        let mut bytes = [0; 3];
        read_at(&file, &mut bytes, 6).unwrap();
        assert_eq!(&bytes, b"678");
        read_at(&file, &mut bytes, 1).unwrap();
        assert_eq!(&bytes, b"123");
        assert!(read_at(&file, &mut bytes, 8).is_err());
    }
}
