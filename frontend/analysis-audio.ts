/** File picker filter for audio ideas; the engine decodes only WAV and MP3. */
export const analysisAccept = ".wav,.mp3,audio/wav,audio/mpeg";

/** Whether the engine can analyze a file with this name. */
export function isAnalysisFile(name: string): boolean {
  return /\.(wav|mp3)$/i.test(name);
}

/** Name an upload for analysis; recordings without an extension are WAV. */
export function analysisFilename(name: string): string {
  return /\.[^./\\]+$/.test(name) ? name : `${name}.wav`;
}
