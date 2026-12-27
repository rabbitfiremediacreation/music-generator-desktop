const paths = {
  newSong: "M9 17V5l10-2v10M9 17a3 2 0 1 1-6 0 3 2 0 1 1 6 0Zm6 1h6m-3-3v6",
  version: "M5 8v8m0-8a3 3 0 1 1 0-6a3 3 0 1 1 0 6Zm0 8a3 3 0 1 1 0 6a3 3 0 1 1 0-6Zm3 3h4a5 5 0 0 0 5-5v-2m-4-6h8m-4-4v8",
  rerecord: "M4 12a8 8 0 0 1 14-5l2 2M20 4v5h-5M20 12a8 8 0 0 1-14 5l-2-2M4 20v-5h5",
  lyrics: "M4 5h16M4 10h12M4 15h16M4 20h8",
  score: "M9 17V5l12-2v12M9 9l12-2M9 17a3.5 3 0 1 1-7 0a3.5 3 0 1 1 7 0Zm12-2a3.5 3 0 1 1-7 0a3.5 3 0 1 1 7 0Z",
  chords: "M4 20h16M4 14h16M6 4v5m0 0h3m-3-3h3M14 4v5m0 0h3m-3-3h3",
  notes: "M2 5h20M2 10h20M2 15h20M2 20h20M14 15V3M14 15a3 2.500 0 1 1-6 0a3 2.500 0 1 1 6 0Z",
  master: "M5 20v-6m0-4V4M12 20v-9m0-4V4M19 20v-4m0-4V4M2.5 14h5M9.500 7h5M16.500 16h5",
  info: "M22 12a10 10 0 1 1-20 0a10 10 0 1 1 20 0ZM12 11v6M12 7v.5",
  pick: "M9 11.500l3 3 8-9M20 12v7a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h10",
  check: "M4 12.500 9.500 18 20 6.500",
  download: "M12 3v12m-5-5 5 5 5-5M4 15v4a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-4",
  trash: "M4 6h16M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M6 6l1 14a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1l1-14M10 11v6m4-6v6",
};

export function SongIcon({ name }: { name: keyof typeof paths }) {
  return <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d={paths[name]} />
  </svg>;
}
