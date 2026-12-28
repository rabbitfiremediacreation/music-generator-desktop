use super::{loudest, source, state, Source};
use crate::{audio_decode, audio_facts, error::message};
use std::{fs, io::Cursor};
use tokio_util::sync::CancellationToken;

const MP3: &[u8] = include_bytes!("../../../../tests/fixtures/analysis/impulse.mp3");

/// Damage the side information of the eighth 192-byte audio packet, before the impulse.
fn damaged_mp3() -> Vec<u8> {
    let mut bytes = MP3.to_vec();
    let side_info = 237 + 7 * 192 + 4;
    bytes[side_info..side_info + 17].fill(0xff);
    bytes
}

#[test]
fn analysis_still_rejects_a_broken_mp3_packet() {
    let error = audio_decode::packets(
        Box::new(Cursor::new(damaged_mp3())),
        symphonia::default::get_codecs(),
        audio_decode::PacketPolicy::Strict,
        |_| message("audio_read"),
        |_, _, _| Ok(()),
    )
    .unwrap_err();
    assert_eq!(error.to_string(), "audio_read");
}

#[tokio::test]
async fn mp3_damage_and_trailing_tags_do_not_move_later_audio() {
    let root = tempfile::tempdir().unwrap();
    let app = state(root.path(), Default::default());
    let path = root.path().join("take.mp3");
    let output = root.path().join("aligned.wav");
    let mut tagged = MP3.to_vec();
    tagged.extend(b"TAG");
    tagged.extend([0; 125]);
    for data in [
        damaged_mp3(),
        tagged,
        [MP3, &b"garbage".repeat(50)].concat(),
    ] {
        fs::write(&path, data).unwrap();
        let target = source::Alignment {
            output: output.clone(),
            frames: 17640,
        };
        let item = source::prepare(
            &app,
            &path,
            "Take",
            None,
            Some(target),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        assert_eq!(item.audio.frames, 19200);
        let aligned = Source::read_all(&output).unwrap();
        assert_eq!(aligned.len(), 17640);
        assert_eq!(loudest(&aligned), 11025);
    }
    let cut = MP3[..MP3.len() - 96].to_vec();
    assert!(source::upload(&app, "cut.mp3", cut).await.is_err());
}

/// A single stereo frame in a classic or extensible studio WAV.
fn studio_wave(tag: u16, bits: u16, extended: bool, samples: &[u8]) -> Vec<u8> {
    let align = bits / 4;
    let mut fmt = Vec::new();
    fmt.extend(if extended { 0xfffe } else { tag }.to_le_bytes());
    fmt.extend(2u16.to_le_bytes());
    fmt.extend(44100u32.to_le_bytes());
    fmt.extend((44100 * u32::from(align)).to_le_bytes());
    fmt.extend(align.to_le_bytes());
    fmt.extend(bits.to_le_bytes());
    if extended {
        fmt.extend(22u16.to_le_bytes());
        fmt.extend(bits.to_le_bytes());
        fmt.extend(3u32.to_le_bytes());
        fmt.extend(u32::from(tag).to_le_bytes());
        fmt.extend(b"\0\0\x10\0\x80\0\0\xaa\0\x38\x9b\x71");
    }
    let size = (20 + fmt.len() + samples.len()) as u32;
    [
        b"RIFF".as_slice(),
        &size.to_le_bytes(),
        b"WAVEfmt ",
        &(fmt.len() as u32).to_le_bytes(),
        &fmt,
        b"data",
        &(samples.len() as u32).to_le_bytes(),
        samples,
    ]
    .concat()
}

#[tokio::test]
async fn studio_waves_keep_their_channels_and_float64_is_only_an_input_format() {
    let root = tempfile::tempdir().unwrap();
    let app = state(root.path(), Default::default());
    let path = root.path().join("take.wav");
    let float = [0.5_f32, -0.25].map(f32::to_le_bytes).concat();
    let double = [0.5_f64, -0.25].map(f64::to_le_bytes).concat();
    for data in [
        studio_wave(1, 24, true, &[0, 0, 0x40, 0, 0, 0xe0]),
        studio_wave(3, 32, true, &float),
        studio_wave(3, 64, false, &double),
        studio_wave(3, 64, true, &double),
    ] {
        fs::write(&path, &data).unwrap();
        assert_eq!(Source::read_all(&path).unwrap(), [[0.5, -0.25]]);
        let source = source::upload(&app, "take.wav", data).await.unwrap();
        assert_eq!(source.audio.peaks[159], 0.5);
    }
    let wave = studio_wave(3, 64, true, &double);
    assert!(audio_facts::float_data(&mut Cursor::new(wave)).is_err());
    for sample in [f64::NAN, f64::INFINITY, f64::MAX] {
        let data = [0.0, sample].map(f64::to_le_bytes).concat();
        let wave = studio_wave(3, 64, true, &data);
        assert!(source::upload(&app, "bad.wav", wave).await.is_err());
    }
}
