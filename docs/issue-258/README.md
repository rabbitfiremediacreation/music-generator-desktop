# Generation parameter inventories (#258)

These files record how each model's parameters were researched in November 2026, before the shared editor existed. They are kept as background for the chosen ranges and defaults, not as a description of the current code.

Several inventories name per-model modules, tests and `.cache` patches that are no longer in the repository. Today the code lives here:

| Topic | Location |
| --- | --- |
| ACE-Step transport and options | `src-tauri/src/engine/ace.rs`, `src-tauri/src/inference_options.rs` |
| Stable Audio 3 | `src-tauri/src/engine/stable_audio.rs` |
| Editor options and defaults | `frontend/react/generation/model-inference.ts` |
| Behavior of every ACE-Step family | `src-tauri/tests/ace_families.rs`, `frontend/react/generation/model-inference.test.ts` |
