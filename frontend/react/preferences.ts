/** Display choices of this device. They stay usable for the session when storage is unavailable. */
export function readPreference(key: string, fallback: string): string {
  try { return localStorage.getItem(key) || fallback; } catch { return fallback; }
}

export function storePreference(key: string, value: string): void {
  try { localStorage.setItem(key, value); } catch { /* Session choices remain usable. */ }
}
