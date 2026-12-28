import { lazy, Suspense, useSyncExternalStore } from "react";
import { currentTheme, subscribeTheme } from "../../desktop-theme";

const ObserverCanvas = lazy(() => import("./ObserverCanvas"));

export function ObserverScene() {
  const theme = useSyncExternalStore(subscribeTheme, currentTheme);
  return theme === "observer" && <Suspense fallback={null}><ObserverCanvas /></Suspense>;
}
