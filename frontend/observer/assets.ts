const files = import.meta.glob<string>("../../assets/observer/*.{webp,glb}", {
  query: "?url", import: "default", eager: true,
});

export function artwork(name: string) {
  return files[`../../assets/observer/${name}`];
}

/** Offer the theme only when the complete set of artwork was present at build time. */
export const hasObserver = [
  "observer.glb", "rain.webp", "morning.webp", "rain-still.webp", "morning-still.webp", "banks.webp",
].every(name => artwork(name));
