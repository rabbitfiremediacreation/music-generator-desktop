//! The graphics processors whose gradients were compared with the CPU: only Metal so far.
use crate::failure::{Code, Failure};

/// The name of the usable device.
pub fn find() -> Result<&'static str, Failure> {
    if metal() {
        return Ok("metal");
    }
    Err(Failure::new(Code::AcceleratorMissing))
}

#[cfg(target_os = "macos")]
fn metal() -> bool {
    #[link(name = "Metal", kind = "framework")]
    extern "C" {
        fn MTLCreateSystemDefaultDevice() -> *mut std::ffi::c_void;
    }
    // The device lives as long as this program, which asks for it once.
    unsafe { !MTLCreateSystemDefaultDevice().is_null() }
}

#[cfg(not(target_os = "macos"))]
fn metal() -> bool {
    false
}
