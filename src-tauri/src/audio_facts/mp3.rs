use crate::error::{message, Result};
use std::io::{Read, Seek, SeekFrom};

/// Measure a Layer III stream from its complete frames, excluding ID3 tags.
pub(super) fn duration(input: &mut (impl Read + Seek)) -> Result<f64> {
    let invalid = || message("Engine returned invalid MP3 audio");
    let mut end = input.seek(SeekFrom::End(0))?;
    if end < 10 {
        return Err(invalid());
    }
    if end >= 128 {
        input.seek(SeekFrom::End(-128))?;
        let mut tag = [0; 3];
        input.read_exact(&mut tag)?;
        if &tag == b"TAG" {
            end -= 128;
        }
    }
    input.seek(SeekFrom::Start(0))?;
    let mut id3 = [0; 10];
    input.read_exact(&mut id3)?;
    let mut at = if &id3[..3] == b"ID3" {
        if id3[6..].iter().any(|byte| byte & 0x80 != 0) {
            return Err(invalid());
        }
        let size = id3[6..]
            .iter()
            .fold(0u64, |size, &byte| size << 7 | u64::from(byte));
        10 + size
            + if id3[3] == 4 && id3[5] & 0x10 != 0 {
                10
            } else {
                0
            }
    } else {
        0
    };
    input.seek(SeekFrom::Start(at))?;
    let mut seconds = 0.0;
    while at < end {
        let mut header = [0; 4];
        input.read_exact(&mut header).map_err(|_| invalid())?;
        let (frame_bytes, frame_seconds) = frame(header).ok_or_else(invalid)?;
        at += u64::from(frame_bytes);
        if at > end {
            return Err(invalid());
        }
        input.seek_relative(i64::from(frame_bytes) - 4)?;
        seconds += frame_seconds;
    }
    if seconds > 0.0 {
        Ok(seconds)
    } else {
        Err(invalid())
    }
}

fn frame(header: [u8; 4]) -> Option<(u32, f64)> {
    let [sync, flags, info, _] = header;
    let version = (flags >> 3) & 3;
    if sync != 0xff || flags & 0xe0 != 0xe0 || flags & 0x06 != 0x02 || version == 1 {
        return None;
    }
    let mpeg1 = version == 3;
    let rates = if mpeg1 {
        [
            0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
        ]
    } else {
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160]
    };
    let bitrate = *rates
        .get(usize::from(info >> 4))
        .filter(|&&rate| rate != 0)?;
    let samples_per_second = *[44_100, 48_000, 32_000].get(usize::from((info >> 2) & 3))?
        / if mpeg1 {
            1
        } else if version == 2 {
            2
        } else {
            4
        };
    let samples = if mpeg1 { 1152 } else { 576 };
    let bytes = (samples / 8) * 1000 * bitrate / samples_per_second + u32::from((info >> 1) & 1);
    Some((bytes, f64::from(samples) / f64::from(samples_per_second)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn measures_frames_and_skips_both_id3_tags() {
        let mut data = b"ID3\x03\0\0\0\0\0\x02xx".to_vec();
        for _ in 0..2 {
            data.extend([0xff, 0xfb, 0x94, 0]); // 128 kbps, MPEG1, 48 kHz.
            data.extend([0; 380]);
        }
        let without_tag = data.len();
        data.extend(b"TAG");
        data.extend([0; 125]);
        assert!((duration(&mut Cursor::new(&data)).unwrap() - 0.048).abs() < 1e-6);
        assert!(duration(&mut Cursor::new(&data[..without_tag - 1])).is_err());
    }
}
