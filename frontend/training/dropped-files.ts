/** The formats the backend imports. */
const EXTENSIONS = ["wav", "mp3", "flac", "m4a", "ogg"];

const isRecording = ({ name }: File) => EXTENSIONS.some(extension => name.toLowerCase().endsWith(`.${extension}`));
const isVisible = ({ name }: { name: string }) => !name.startsWith(".");

/** The browser gives the entries of a folder in portions, and an empty one at the end. */
async function entriesOf(folder: FileSystemDirectoryEntry) {
  const reader = folder.createReader(), entries: FileSystemEntry[] = [];
  for (;;) {
    const portion = await new Promise<FileSystemEntry[]>((resolve, reject) => reader.readEntries(resolve, reject));
    if (!portion.length) return entries;
    entries.push(...portion);
  }
}

async function recordingsIn(entry: FileSystemEntry): Promise<File[]> {
  if (!isVisible(entry)) return [];
  if (entry.isDirectory) {
    const entries = await entriesOf(entry as FileSystemDirectoryEntry);
    entries.sort((one, other) => one.name.localeCompare(other.name));
    return (await Promise.all(entries.map(recordingsIn))).flat();
  }
  const file = await new Promise<File>((resolve, reject) => (entry as FileSystemFileEntry).file(resolve, reject));
  return isRecording(file) ? [file] : [];
}

/** Dropped files as they are, so that a wrong format is reported, and all recordings in dropped folders. */
export async function droppedFiles(data: DataTransfer): Promise<File[]> {
  const items = Array.from(data.items).filter(item => item.kind === "file");
  // Both have to be read before the first pause, because the browser clears the list then.
  const dropped = items.map(item => ({ folder: item.webkitGetAsEntry?.(), file: item.getAsFile() }));
  const found = dropped.map(({ folder, file }) => folder?.isDirectory ? recordingsIn(folder) : file ? [file] : []);
  return (await Promise.all(found)).flat();
}
