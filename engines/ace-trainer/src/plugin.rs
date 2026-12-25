//! Entry point of the app's engine plug-ins, see `src-tauri/src/engine/process/plugin.rs`.
use crate::Engine;
use std::{
    ffi::{c_char, c_int, CStr, OsStr, OsString},
    os::unix::ffi::OsStrExt,
    path::Path,
};

/// # Safety
/// `argv` holds `argc` valid C strings, the first of which is the path of the plug-in.
#[no_mangle]
pub unsafe extern "C" fn music_generator_engine_main_v1(
    argc: c_int,
    argv: *const *const c_char,
) -> c_int {
    let count = usize::try_from(argc).unwrap_or_default();
    let values = std::slice::from_raw_parts(argv, count);
    let mut values = values
        .iter()
        .map(|value| OsStr::from_bytes(CStr::from_ptr(*value).to_bytes()).to_owned());
    let plugin = values.next().unwrap_or_else(OsString::new);
    match Engine::hosted(Path::new(&plugin)) {
        Ok(engine) => crate::cli(&engine, values),
        Err(error) => {
            eprintln!("Training plug-in: {error}");
            1
        }
    }
}
