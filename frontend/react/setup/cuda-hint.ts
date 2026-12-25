import type { Bootstrap, CudaStatus, GenerationPolicy } from "../../types";

type Hardware = Bootstrap["hardware"];

/** nvidia-smi answers only with a driver, and the check reports a cuInit code only after loading the driver library. */
function driverInstalled(status: CudaStatus, hardware: Hardware) {
  return Boolean(hardware.nvidia) || Boolean(status.details?.startsWith("cuInit: "));
}

/** Message for a finished check. Without ACE-Step, the CUDA backend itself is missing and says nothing about the driver. */
export function cudaMessage(status: CudaStatus, hardware: Hardware, policy?: GenerationPolicy) {
  if (status.state === "driver_error") return driverInstalled(status, hardware) ? "start_failed" : "driver_missing";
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
