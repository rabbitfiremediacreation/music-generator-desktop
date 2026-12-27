/** Binary insert packets are planar Float32. The first 16 bytes are for the desktop bridge. */
export const HEADER = 16;
export interface InsertSpec { request: number; latency: number }
export interface InsertBlock { request: number; epoch: number; frame: number; audio: ArrayBuffer }
export interface Transport { at: number; offset: number; loopStart: number; loopEnd: number }
export type InsertMessage = InsertBlock | { late: boolean };
export type InsertCommand = { insert: InsertSpec | null } | { transport: Transport } | InsertBlock;

const slots = 4;
/** One native processing block at 44.1/48 kHz. Keep the same time budget at higher rates. */
const blockSize = (rate: number) => rate > 128000 ? 2048 : rate > 64000 ? 1024 : 512;
export const insertDelay = (rate: number, spec: InsertSpec) => slots * blockSize(rate) + spec.latency;

/**
 * The worklet never waits for the host. A returned block already contains the plug-in delay.
 * Hold the original and the fallback mix for that delay plus the same four transport blocks.
 * A late block expires at its own deadline and can never shift the rest of the song.
 */
export class InsertBuffer {
  private readonly size: number;
  private readonly delay: number;
  private readonly history: Float32Array;
  private readonly returns: (Float32Array | undefined)[] = new Array(slots);
  private readonly fade: number;
  private input: Float32Array;
  private frame = 0;
  private pending = 0;
  private restart = true;
  private bypassUntil = 0;
  private late = false;
  private wet = 1;

  constructor(rate: number, private spec: InsertSpec, private epoch: number, private send: (block: InsertMessage) => void) {
    this.size = blockSize(rate);
    this.delay = insertDelay(rate, spec);
    this.history = new Float32Array(this.delay * 4);
    this.input = this.packet();
    this.fade = Math.min(this.size, Math.round(rate * .002));
  }

  receive(block: InsertBlock) {
    if (block.request !== this.spec.request || block.epoch !== this.epoch) return;
    this.pending--;
    if (this.frame > block.frame + slots * this.size || block.audio.byteLength !== this.size * 8) return;
    this.returns[block.frame / this.size % slots] = new Float32Array(block.audio);
  }

  process(mix: Float64Array, dry: Float64Array, position: number) {
    const index = this.frame % this.size, slot = Math.floor(this.frame / this.size) % slots;
    const start = this.frame % this.delay * 4, history = this.history;
    this.input[index] = mix[0];
    this.input[this.size + index] = mix[1];
    if (!index) new DataView(this.input.buffer).setUint32(8, position, true);
    const result = this.returns[slot];
    const late = !result || this.frame < this.bypassUntil;
    if ((!index || this.frame === this.delay) && this.frame >= this.delay && this.late !== late) {
      this.late = late;
      this.send({ late: this.late });
    }
    if (this.frame < this.delay) this.wet = 1;
    else if (late) this.wet = 0;
    else if (index >= this.size - this.fade && !this.returns[(slot + 1) % slots]) this.wet = (this.size - index - 1) / this.fade;
    else this.wet = Math.min(1, this.wet + 1 / this.fade);
    for (let channel = 0; channel < 2; channel++) {
      const original = history[start + channel], bypass = history[start + 2 + channel];
      history[start + channel] = dry[channel];
      history[start + 2 + channel] = mix[channel];
      dry[channel] = original;
      mix[channel] = result && this.wet && this.frame >= this.delay
        ? bypass + (result[channel * this.size + index] - bypass) * this.wet : bypass;
    }
    this.frame++;
    if (index === this.size - 1) {
      this.returns[slot] = undefined;
      this.submit();
    }
  }

  private packet() {
    return new Float32Array(new ArrayBuffer(HEADER + this.size * 8), HEADER);
  }

  private submit() {
    if (this.pending >= slots) {
      this.bypassUntil = this.frame + this.delay;
      this.restart = true;
      return;
    }
    const audio = this.input.buffer as ArrayBuffer;
    const header = new DataView(audio);
    header.setBigUint64(0, BigInt(this.spec.request), true);
    header.setUint8(12, Number(this.restart));
    this.pending++;
    this.restart = false;
    this.input = this.packet();
    this.send({ request: this.spec.request, epoch: this.epoch, frame: this.frame - this.size, audio });
  }
}
