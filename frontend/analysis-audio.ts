/** File picker filter for audio ideas; the app converts FLAC, M4A, Ogg Vorbis and AIFF for the engine. */
export const analysisAccept = ".wav,.mp3,.flac,.m4a,.ogg,.aif,.aiff,audio/wav,audio/mpeg,audio/flac,audio/mp4,audio/x-m4a,audio/ogg,audio/aiff,audio/x-aiff";

/** Whether a file with this name can be analyzed; the desktop app checks the codec after the upload. */
export function isAnalysisFile(name: string): boolean {
  return /\.(wav|mp3|flac|m4a|ogg|aiff?)$/i.test(name);
}

/** Name an upload for analysis; recordings without an extension are WAV. */
export function analysisFilename(name: string): string {
  return /\.[^./\\]+$/.test(name) ? name : `${name}.wav`;
}
