export type Mode = "before" | "after";
export type Buffers = [AudioBuffer, AudioBuffer];
export type Loop = ReturnType<typeof startLoop>;

/** Decode paired, interleaved float32 stereo frames: before and after for every frame. Null if the bytes hold no whole frame. */
export function decodePairs(context: AudioContext, bytes: ArrayBuffer, rate: number): Buffers | null {
  const length = bytes.byteLength / 16;
  if (!Number.isInteger(length) || length < 1) return null;
  const before = context.createBuffer(2, length, rate);
  const after = context.createBuffer(2, length, rate);
  const channels = [before.getChannelData(0), before.getChannelData(1), after.getChannelData(0), after.getChannelData(1)];
  const samples = new DataView(bytes);
  const fade = Math.max(1, Math.min(Math.round(.005 * rate), Math.floor(length / 4)));
  for (let frame = 0; frame < length; frame++) {
    const gain = Math.min(1, Math.min(frame, length - 1 - frame) / fade);
    for (let channel = 0; channel < channels.length; channel++) {
      channels[channel][frame] = gain * samples.getFloat32((frame * 4 + channel) * 4, true);
    }
  }
  return [before, after];
}

/** Run both versions on the same sample clock so A/B switches keep their position. `volume` scales both alike. */
export function startLoop(context: AudioContext, buffers: Buffers, mode: Mode, volume = 1) {
  const start = context.currentTime + .020;
  const output = context.createGain();
  output.gain.value = volume;
  output.connect(context.destination);
  const nodes = buffers.map((buffer, index) => {
    const source = context.createBufferSource();
    const gain = context.createGain();
    const side = index === 0 ? "before" : "after";
    source.buffer = buffer;
    source.loop = true;
    gain.gain.value = mode === side ? 1 : 0;
    source.connect(gain);
    gain.connect(output);
    source.start(start);
    return { source, gain, side };
  });
  return {
    elapsed: () => Math.max(0, context.currentTime - start),
    select(next: Mode) {
      for (const { gain, side } of nodes) gain.gain.setTargetAtTime(next === side ? 1 : 0, context.currentTime, .004);
    },
    stop() {
      for (const { source, gain } of nodes) {
        source.stop();
        source.disconnect();
        gain.disconnect();
      }
      output.disconnect();
    },
  };
}
