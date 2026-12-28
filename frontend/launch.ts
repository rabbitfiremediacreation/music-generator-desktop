import { invoke } from "@tauri-apps/api/core";
import { restoreObserver } from "./observer/settings";
import { restoreCyberSettings } from "./cybertek/settings";
import { restoreTheme } from "./desktop-theme";
import { applyBuildBranding } from "./build-branding";
import { restoreTitlebarDesign } from "./titlebar-design";
import { startupErrorMessage } from "./startup-errors";

let attempt = 1;
let alreadyStarted = false;
// Catch module-loading failures as well as backend and interface initialization errors.
async function launch(): Promise<void> {
  applyBuildBranding();
  restoreCyberSettings();
  restoreObserver();
  restoreTheme();
  restoreTitlebarDesign();
  if (import.meta.env.DEV && import.meta.env.MODE === "development" && !("__TAURI_INTERNALS__" in window)) {
    const { installBrowserPreview } = await import("./browser-preview");
    installBrowserPreview();
  }
  const status = await invoke<{ attempt: number; phase: string }>("startup_status");
  attempt = status.attempt;
  alreadyStarted = status.phase === "ready";
  if (!await invoke<boolean>("startup_allowed", { attempt })) return;
  const { startApp } = await import("./main");
  await startApp(attempt, alreadyStarted);
}

void launch().catch(async (error) => {
  const message = startupErrorMessage(error);
  if (message === "startup_attempt_expired") return;
  try {
    if (alreadyStarted) await invoke("runtime_error", { area: "workspace", error: message });
    else await invoke("startup_error", { attempt, error: message });
  }
  catch { /* Diagnostics must not cause an unhandled rejection. */ }
});
