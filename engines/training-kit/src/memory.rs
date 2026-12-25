//! The memory a training needed.

use anyhow::{ensure, Result};
use std::mem::MaybeUninit;

/// The peak of what Activity Monitor calls memory, with the buffers of the GPU.
pub fn peak() -> Result<u64> {
    let mut usage = MaybeUninit::<libc::rusage_info_v4>::zeroed();
    // SAFETY: `usage` is the structure of this flavor, for which zeros are valid.
    let (code, usage) = unsafe {
        let code = libc::proc_pid_rusage(
            libc::getpid(),
            libc::RUSAGE_INFO_V4,
            usage.as_mut_ptr().cast(),
        );
        (code, usage.assume_init())
    };
    ensure!(code == 0, "The kernel did not tell the used memory");
    Ok(usage.ri_lifetime_max_phys_footprint)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_peak_has_a_plausible_size() {
        let peak = super::peak().unwrap();
        assert!((1 << 20..1 << 40).contains(&peak), "{peak}");
    }
}
