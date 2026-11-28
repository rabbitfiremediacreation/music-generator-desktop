# Stem transport benchmark

Run from the repository root after installing the npm dependencies.

```sh
node scripts/benchmarks/stem-transport.mjs df564fc HEAD
```

Pass `worktree` to measure local changes. Set `STEM_BENCH_BROWSER` to another Chromium executable or `STEM_BENCH_RUNS` to change the default of three fresh browser processes per revision.

The script bundles the production transport from each revision with the same harness. A local HTTP server supplies the original and six stems as deterministic, five-minute stereo float32 WAVs at 44.1 kHz. Each WAV is 105,840,044 bytes. The harness opens the mix, replaces one stem and removes that stem. It times each action until the hook reports ready and samples the total resident memory of the browser's renderers every 40 ms. The browser runs the real Web Audio graph. The HTTP server stands in for Tauri asset delivery.

## Issue #198 results

Medians from three runs per revision on an Apple M5 Pro with 64 GB RAM, macOS 26.6.2, and headless Edge 158.0.4370.45. Memory is renderer RSS above the idle reading for each run. Browser memory allocation and garbage collection affect RSS. Active PCM remains decoded while the mixer is open.

| Action | Ready, before → after | Peak RSS above idle, before → after | Ready RSS above idle, before → after | WAV requests, before → after |
| --- | ---: | ---: | ---: | ---: |
| Open six stems and original | 645 → 705 ms | 1,302 → 1,167 MiB | 1,124 → 1,005 MiB | 7 → 7 |
| Replace one stem | 484 → 86 ms | 1,251 → 1,203 MiB | 1,251 → 1,020 MiB | 7 → 1 |
| Remove the replacement | 449 → 0.4 ms | 1,251 → 1,020 MiB | 1,165 → 1,020 MiB | 6 → 0 |

The instrumented fix created one AudioContext across all three actions. Playback succeeded after opening in a suspended state. Pausing suspended the context again, and unmounting closed it. The hook and app tests also cover hiding, closing, retrying, and restoring an evicted track.
