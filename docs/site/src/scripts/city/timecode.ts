/** Seconds as minutes and seconds, such as 3:07. */
export const timecode = (seconds: number) => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;
