import { decodePairs } from "../react/audio/ab-loop";
import { MASTER_TRACKS } from "./types";

const METER_MARKER = 0xffffffff;
const PEAKS_PER_SECOND = 25;
const PEAKS_PER_WINDOW = MASTER_TRACKS.length * 2;

/** Split the stereo A/B audio from the peak windows for the separated inputs. */
export function decodeMasterPreview(context: AudioContext, bytes: ArrayBuffer) {
  const view = new DataView(bytes);
  const rate = view.getUint32(0, true);
  const hasPeaks = bytes.byteLength >= 12 && view.getUint32(4, true) === METER_MARKER;
  const start = hasPeaks ? 12 : 4;
  const end = hasPeaks ? start + view.getUint32(8, true) : bytes.byteLength;
  if (end > bytes.byteLength) throw new Error("master_preview_failed");
  const buffers = decodePairs(context, bytes.slice(start, end), rate);
  if (!buffers) throw new Error("master_preview_failed");
  const duration = (end - start) / (16 * rate);
  const meterBytes = PEAKS_PER_WINDOW * Float32Array.BYTES_PER_ELEMENT;
  const windows = (bytes.byteLength - end) / meterBytes;
  const peaks = windows > 0 && Number.isInteger(windows) ? (elapsed: number) => {
    const index = Math.min(windows - 1, Math.floor((elapsed % duration) * PEAKS_PER_SECOND));
    const offset = end + index * meterBytes;
    return Array.from({ length: PEAKS_PER_WINDOW }, (_, channel) => view.getFloat32(offset + channel * 4, true));
  } : undefined;
  return { buffers, peaks };
}
