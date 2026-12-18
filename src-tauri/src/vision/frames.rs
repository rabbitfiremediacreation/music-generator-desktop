use super::{Request, MAX_FRAMES, MAX_FRAME_CHARS};
use crate::error::{message, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{codecs::jpeg::JpegDecoder, DynamicImage, ImageDecoder, RgbImage};
use std::io::Cursor;

impl Request {
    pub(super) fn validate(&self) -> Result<()> {
        if !(1..=MAX_FRAMES).contains(&self.frames.len())
            || self
                .frames
                .iter()
                .any(|frame| !(4..=MAX_FRAME_CHARS).contains(&frame.len()))
            || self.duration.is_some_and(|s| {
                !s.is_finite()
                    || s <= 0.0
                    || s > f64::from(crate::generation_limits::MAX_EXTENDED_DURATION)
            })
        {
            return Err(message("vision_invalid_request"));
        }
        Ok(())
    }
}

/// Read dimensions before allocating the raster. No EXIF or encoded data reaches llama.cpp.
pub(super) fn decode(frame: String) -> Result<RgbImage> {
    let invalid = || message("vision_invalid_frame");
    let bytes = STANDARD.decode(frame).map_err(|_| invalid())?;
    let decoder = JpegDecoder::new(Cursor::new(bytes)).map_err(|_| invalid())?;
    let (width, height) = decoder.dimensions();
    if width.max(height) > 512 || width.min(height) < 16 {
        return Err(invalid());
    }
    Ok(DynamicImage::from_decoder(decoder)
        .map_err(|_| invalid())?
        .into_rgb8())
}
