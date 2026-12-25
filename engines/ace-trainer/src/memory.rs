//! The memory `ace-train` needs at most, counted like in the Activity Monitor.

/// The highest footprint of a process so far. It has to be alive.
#[cfg(target_os = "macos")]
pub fn peak(process: u32) -> Option<u64> {
    let process = libc::c_int::try_from(process).ok()?;
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    let result =
        unsafe { libc::proc_pid_rusage(process, libc::RUSAGE_INFO_V4, usage.as_mut_ptr().cast()) };
    (result == 0).then(|| unsafe { usage.assume_init() }.ri_lifetime_max_phys_footprint)
}

#[cfg(not(target_os = "macos"))]
pub fn peak(_process: u32) -> Option<u64> {
    None
}
