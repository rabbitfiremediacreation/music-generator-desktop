import { createContext, useCallback, useContext, useEffect, useMemo, useRef, type ReactNode } from "react";
import { CatchBoundary, useRouter, type ErrorComponentProps } from "@tanstack/react-router";
import { useQueryClient } from "@tanstack/react-query";
import { invoke } from "@tauri-apps/api/core";
import { startupErrorMessage } from "../startup-errors";
import { startupAttempt } from "./data";
import { useI18n } from "./i18n";
import { ErrorState } from "./ui";

type Area = "workspace" | "setup" | "mixer" | "library" | "training" | "settings" | "unhandled-rejection";
const areaTitles = { mixer: "workspace_mix", library: "library", training: "workspace_training", settings: "settings_title" } as const;
type Region = keyof typeof areaTitles;
const FailureContext = createContext<{
  report: (area: Area, error: unknown) => void;
  markStarted: () => void;
  isStarted: () => boolean;
} | null>(null);

/** Startup readiness belongs to the app and survives a route error or remount. */
export function AppFailureProvider({ children, initiallyStarted = false }: { children: ReactNode; initiallyStarted?: boolean }) {
  const client = useQueryClient();
  const started = useRef(initiallyStarted);
  const report = useCallback((area: Area, error: unknown) => {
    const message = startupErrorMessage(error);
    if (started.current) {
      void invoke("runtime_error", { area, error: message }).catch(console.error);
    } else if (message !== "startup_attempt_expired") {
      void invoke("startup_error", { attempt: startupAttempt(client), error: message }).catch(console.error);
    }
  }, [client]);
  useEffect(() => {
    const onRejection = (event: PromiseRejectionEvent) => {
      if (started.current) report("unhandled-rejection", event.reason);
    };
    window.addEventListener("unhandledrejection", onRejection);
    return () => window.removeEventListener("unhandledrejection", onRejection);
  }, [report]);
  const value = useMemo(() => ({
    report, isStarted: () => started.current, markStarted: () => { started.current = true; },
  }), [report]);
  return <FailureContext.Provider value={value}>{children}</FailureContext.Provider>;
}

export function useAppFailures() {
  return useContext(FailureContext)!;
}

export function RouteFailure({ error, reset }: ErrorComponentProps) {
  const { report } = useAppFailures();
  const router = useRouter();
  // The fallback is also used when a route loader rejects.
  const reported = useRef<{ error: unknown }>(undefined);
  useEffect(() => {
    if (reported.current && Object.is(reported.current.error, error)) return;
    reported.current = { error };
    report("workspace", error);
  }, [report, error]);
  return <div className="card"><ErrorState error={error} retry={() => {
    void router.invalidate({ sync: true }).then(reset).catch(console.error);
  }}/></div>;
}

interface Recovery {
  area: Region;
  onDismiss?: () => void;
  onRetry?: () => void;
}
const RecoveryContext = createContext<Recovery | null>(null);

function RegionFailure({ error, reset }: ErrorComponentProps) {
  const { area, onDismiss, onRetry } = useContext(RecoveryContext)!;
  const { t } = useI18n();
  return <section className="card region-failure" aria-label={t(areaTitles[area])}>
    <h2>{t(areaTitles[area])}</h2>
    <ErrorState error={error} retry={() => { onRetry?.(); reset(); }}/>
    {onDismiss && <button type="button" className="sek" onClick={onDismiss}>{t("cancel")}</button>}
  </section>;
}

export function RegionBoundary({ area, children, resetKey, onError, onDismiss, onRetry }: Recovery & {
  children: ReactNode;
  resetKey?: unknown;
  onError?: () => void;
}) {
  const { report } = useAppFailures();
  return <RecoveryContext.Provider value={{ area, onDismiss, onRetry }}>
    <CatchBoundary getResetKey={() => resetKey} onCatch={error => {
      report(area, error);
      onError?.();
    }} errorComponent={RegionFailure}>
      {children}
    </CatchBoundary>
  </RecoveryContext.Provider>;
}
