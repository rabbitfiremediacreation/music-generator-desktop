/** The rate at which WaveSurfer decodes a waveform by default. */
const WAVEFORM_RATE = 8000;

/**
 * Decode the channels of a waveform and use up `bytes`. Without them, WaveSurfer reads the whole blob again,
 * which WebKit on macOS 27 refuses above 100 MiB.
 */
export async function decodeWaveform(bytes: ArrayBuffer): Promise<Float32Array[]> {
  const audio = await new OfflineAudioContext(1, 1, WAVEFORM_RATE).decodeAudioData(bytes);
  return Array.from({ length: audio.numberOfChannels }, (_, channel) => audio.getChannelData(channel));
}
