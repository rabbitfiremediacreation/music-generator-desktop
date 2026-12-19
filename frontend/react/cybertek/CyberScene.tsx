import { lazy, Suspense, useSyncExternalStore } from "react";
import { currentTheme, subscribeTheme } from "../../desktop-theme";

const CyberCanvas = lazy(() => import("./CyberCanvas"));

/** Load the renderer only for people who use the CyberTek theme. */
export function CyberScene() {
  const theme = useSyncExternalStore(subscribeTheme, currentTheme);
  return theme === "cybertek" && <Suspense fallback={null}><CyberCanvas/></Suspense>;
}
