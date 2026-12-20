use std::ffi::OsStr;
use windows::{
    core::{Interface, Result, BSTR, HSTRING},
    Win32::{
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, IServiceProvider,
                CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED,
            },
            Environment::GetCommandLineW,
            Threading::{
                GetCurrentProcess, GetProcessMitigationPolicy, ProcessRedirectionTrustPolicy,
            },
            Variant::VARIANT,
        },
        UI::{
            Shell::{
                IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows, PathGetArgsW,
                SID_STopLevelBrowser, ShellWindows, SVGIO_BACKGROUND, SWC_DESKTOP,
                SWFO_NEEDDISPATCH,
            },
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
};

/// First bit of `PROCESS_MITIGATION_REDIRECTION_TRUST_POLICY`; the second one only audits.
const ENFORCED: u32 = 1;

/// Whether Windows enforces the guard for this process. Versions without it report an error.
pub(super) fn guarded() -> bool {
    let mut flags = 0u32;
    // SAFETY: The buffer is the policy's single 32-bit field and outlives the call.
    unsafe {
        GetProcessMitigationPolicy(
            GetCurrentProcess(),
            ProcessRedirectionTrustPolicy,
            (&raw mut flags).cast(),
            size_of_val(&flags),
        )
    }
    .is_ok_and(|()| flags & ENFORCED != 0)
}

/// Keeps COM available on the current thread. Declare it before any COM object.
struct Apartment;

impl Apartment {
    fn enter() -> Result<Self> {
        // SAFETY: A successful call is balanced by `drop` on the same thread.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.ok()?;
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: `enter` initialized COM on this thread.
        unsafe { CoUninitialize() }
    }
}

/// Let the running desktop start this program again with the same arguments and folder.
/// The new process is a child of the desktop and has the rights of the signed-in user.
pub(super) fn restart() -> Result<()> {
    let program = text(std::env::current_exe()?.as_os_str());
    let folder = text(std::env::current_dir()?.as_os_str());
    let _apartment = Apartment::enter()?;
    // SAFETY: COM is initialized, and the shell object is dropped before the apartment.
    // The command line is a valid string for the whole lifetime of the process.
    unsafe {
        let arguments = PathGetArgsW(GetCommandLineW()).to_string()?;
        let shell = desktop()?;
        shell.ShellExecute(
            &program,
            &BSTR::from(super::restart_arguments(&arguments)).into(),
            &folder.into(),
            &VARIANT::default(),
            &SW_SHOWNORMAL.0.into(),
        )
    }
}

/// Reach the automation object of the desktop window, which runs commands inside Explorer.
///
/// # Safety
/// COM must be initialized on this thread.
unsafe fn desktop() -> Result<IShellDispatch2> {
    let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
    let nowhere = VARIANT::default();
    let mut window = 0;
    windows
        .FindWindowSW(
            &nowhere,
            &nowhere,
            SWC_DESKTOP,
            &mut window,
            SWFO_NEEDDISPATCH,
        )?
        .cast::<IServiceProvider>()?
        .QueryService::<IShellBrowser>(&SID_STopLevelBrowser)?
        .QueryActiveShellView()?
        .GetItemObject::<IDispatch>(SVGIO_BACKGROUND)?
        .cast::<IShellFolderViewDual>()?
        .Application()?
        .cast()
}

fn text(value: &OsStr) -> BSTR {
    BSTR::from_wide(&HSTRING::from(value))
}
