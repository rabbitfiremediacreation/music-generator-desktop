import type { Bootstrap, CudaStatus, GenerationPolicy } from "../../types";

type Hardware = Bootstrap["hardware"];

/**
 * Message for a finished check. An answer from nvidia-smi proves an installed driver even if its CUDA library does not load.
 * Without ACE-Step, the CUDA backend itself is missing and says nothing about the driver.
 */
export function cudaMessage(status: CudaStatus, hardware: Hardware, policy?: GenerationPolicy) {
  if (status.state === "driver_missing") return hardware.nvidia ? "start_failed" : "driver_missing";
  if (status.state === "driver_error") return "start_failed";
  if (status.state === "cuda_failed") return policy?.available === false ? "engine_missing" : "start_failed";
  return status.state;
}

/** Facts a support request needs, one per line. */
export function cudaDiagnostics(reasons: unknown[], hardware: Hardware, t: (key: string) => string) {
  return [
    ...reasons.filter(Boolean).map(String),
    `${t("backend_driver")}: ${hardware.nvidia?.driver_version ?? t("backend_unknown")}`,
    `${t("cuda_graphics_card")}: ${hardware.gpu}`,
  ].join("\n");
}
