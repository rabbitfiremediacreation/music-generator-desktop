# Start the installed app the way Windows Installer does, under Redirection Guard, and check that
# the desktop starts it again without the guard. Ends the app processes it started.
param([Parameter(Mandatory)][string]$Executable)
$ErrorActionPreference = "Stop"
Add-Type @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
public static class RedirectionGuard {
    const int Policy = 16;
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetProcessMitigationPolicy(int policy, ref uint flags, UIntPtr size);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetProcessMitigationPolicy(IntPtr process, int policy, out uint flags, UIntPtr size);
    public static void Enforce() {
        uint flags = 1;
        if (!SetProcessMitigationPolicy(Policy, ref flags, (UIntPtr)4)) throw new Win32Exception();
    }
    public static bool Enforced(IntPtr process) {
        uint flags;
        if (!GetProcessMitigationPolicy(process, Policy, out flags, (UIntPtr)4)) throw new Win32Exception();
        return (flags & 1) != 0;
    }
}
'@
$name = Split-Path -Leaf $Executable
$mark = "--restarted-by-desktop"
$argument = '"My Songs\a b.wav"'
# The app also runs helpers from its own executable, so the mark identifies the restarted app.
function Get-Restarted {
    Get-CimInstance Win32_Process -Filter "Name = '$name'" |
        Where-Object { $_.ExecutablePath -eq $Executable -and "$($_.CommandLine)".Contains($mark) }
}

[RedirectionGuard]::Enforce()
if (![RedirectionGuard]::Enforced((Get-Process -Id $PID).Handle)) {
    throw "This Windows does not enforce Redirection Guard, so the restart was NOT tested"
}
$guarded = $null
try {
    $probe = & $Executable --cuda-runtime-check | Out-String
    if ($LASTEXITCODE -ne 0) { throw "The helper mode failed under the guard with $LASTEXITCODE" }
    $null = $probe | ConvertFrom-Json
    if (Get-Restarted) { throw "A helper mode started the app" }
    Write-Output "Helper mode under the guard: $($probe.Trim())"

    $guarded = Start-Process -FilePath $Executable -ArgumentList $argument -PassThru
    if (![RedirectionGuard]::Enforced($guarded.Handle)) { throw "The app did not inherit the guard, so the restart was NOT tested" }
    if (!$guarded.WaitForExit(60000)) { throw "The guarded app did not hand over to the desktop" }
    for ($attempt = 0; $attempt -lt 60 -and !(Get-Restarted); $attempt++) { Start-Sleep -Milliseconds 500 }
    $first = @(Get-Restarted)
    if ($first.Count -ne 1) { throw "Expected one restarted app, found $($first.Count)" }
    Start-Sleep -Seconds 5
    $last = @(Get-Restarted)
    if ($last.Count -ne 1 -or $last[0].ProcessId -ne $first[0].ProcessId) { throw "The restarted app did not keep running alone" }
    $app = $last[0]
    Write-Output "Restarted: $($app.CommandLine)"
    if (!$app.CommandLine.TrimEnd().EndsWith("$mark $argument")) { throw "The arguments changed" }
    $parent = (Get-Process -Id $app.ParentProcessId).ProcessName
    if ($parent -ne "explorer") { throw "Started by $parent instead of the desktop" }
    if ([RedirectionGuard]::Enforced((Get-Process -Id $app.ProcessId).Handle)) { throw "The guard is still active" }
    Write-Output "The desktop restarted the app once, without the guard and with its arguments."
} finally {
    if ($guarded -and !$guarded.HasExited) { & taskkill.exe /T /F /PID $guarded.Id | Out-Null }
    Get-Restarted | ForEach-Object { & taskkill.exe /T /F /PID $_.ProcessId | Out-Null }
    # The uninstaller cannot remove browser files that are still in use.
    Wait-Process -Name msedgewebview2 -Timeout 30 -ErrorAction SilentlyContinue
}
