//! Entry point of the app's engine plug-ins, see `src-tauri/src/engine/process/plugin.rs`.

use std::ffi::{c_char, c_int, CStr};

/// # Safety
/// `argv` holds `argc` valid C strings, the first of which is the path of the plug-in.
#[no_mangle]
pub unsafe extern "C" fn music_generator_engine_main_v1(
    argc: c_int,
    argv: *const *const c_char,
) -> c_int {
    let count = usize::try_from(argc).unwrap_or_default();
    let values = std::slice::from_raw_parts(argv, count);
    crate::cli(
        values
            .iter()
            .skip(1)
            .map(|value| CStr::from_ptr(*value).to_string_lossy().into_owned()),
    )
}
