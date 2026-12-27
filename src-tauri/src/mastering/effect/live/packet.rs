use super::{host, Command, Reply};
use crate::error::{message, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use tauri::ipc::InvokeBody;
use vst3_host_client::Stream;

const MAX_PACKET: usize = 16 + 2048 * 8;

/// Tauri uses postMessage and a JSON array when binary IPC is unavailable.
pub(super) fn decode(body: &InvokeBody, reply: Reply<Vec<u8>>) -> Result<(u64, Command)> {
    match body {
        InvokeBody::Raw(bytes) => packet(bytes, reply),
        InvokeBody::Json(value)
            if value
                .as_array()
                .is_some_and(|values| values.len() <= MAX_PACKET) =>
        {
            let bytes = Vec::<u8>::deserialize(value).map_err(|_| message("effect_processing"))?;
            packet(&bytes, reply)
        }
        _ => Err(message("effect_processing")),
    }
}

pub(super) fn process(
    stream: &mut Stream<'_>,
    position: u32,
    reset: bool,
    data: &[u8],
) -> Result<Vec<u8>> {
    let samples = stream
        .process(position.into(), reset, &STANDARD.encode(data))
        .map_err(host::error)?;
    STANDARD
        .decode(samples)
        .ok()
        .filter(|bytes| bytes.len() == data.len())
        .ok_or_else(|| message("effect_processing"))
}

/// Little endian request ID, song frame and reset flag, followed by two Float32 planes.
/// Keep audio binary at the webview boundary. Only the private host pipe uses JSON lines.
fn packet(bytes: &[u8], reply: Reply<Vec<u8>>) -> Result<(u64, Command)> {
    if !(24..=MAX_PACKET).contains(&bytes.len()) || !bytes.len().is_multiple_of(8) {
        return Err(message("effect_processing"));
    }
    let id = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let position = u32::from_le_bytes(bytes[8..12].try_into().unwrap());
    let reset = bytes[12] != 0;
    Ok((
        id,
        Command::Audio {
            position,
            reset,
            data: bytes[16..].to_vec(),
            reply,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;
    #[test]
    fn packets_are_bounded_and_keep_their_request_and_song_position() {
        let mut bytes = vec![0; 16 + 1024 * 8];
        bytes[..8].copy_from_slice(&1234567890123_u64.to_le_bytes());
        bytes[8..12].copy_from_slice(&96000_u32.to_le_bytes());
        bytes[12] = 1;
        bytes[23] = 7;
        let (id, command) = packet(&bytes, oneshot::channel().0).unwrap();
        let Command::Audio {
            position,
            reset,
            data,
            ..
        } = command
        else {
            panic!()
        };
        assert_eq!(id, 1234567890123);
        assert_eq!(position, 96000);
        assert!(reset);
        assert_eq!(data, bytes[16..]);
        for length in [0, 16, 23, 25, 16 + 2049 * 8] {
            assert!(packet(&vec![0; length], oneshot::channel().0).is_err());
        }
    }

    #[test]
    fn accepts_both_tauri_transports_and_rejects_non_bytes() {
        let bytes = vec![0_u8; 24];
        for body in [
            InvokeBody::Raw(bytes.clone()),
            InvokeBody::Json(serde_json::json!(bytes)),
        ] {
            assert!(decode(&body, oneshot::channel().0).is_ok());
        }
        let invalid = InvokeBody::Json(serde_json::json!(vec![256; 24]));
        assert!(decode(&invalid, oneshot::channel().0).is_err());
    }
}
