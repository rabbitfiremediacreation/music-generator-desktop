import { queryOptions } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { Bootstrap } from "../../types";

type Hardware = Bootstrap["hardware"];

/** Whether CUDA is an option on this computer at all. Every CUDA check and download in the interface depends on it. */
export function supportsCuda({ platform, gpu, cuda }: Hardware): boolean {
  return platform === "windows" && gpu.toLowerCase().includes("nvidia") && cuda?.architecture_supported !== false;
}

export const cudaStatusKey = ["cuda", "status"] as const;

export const cudaStatusQuery = (hardware: Hardware) => queryOptions({
  queryKey: [...cudaStatusKey, hardware] as const, queryFn: backend.cudaStatus,
  enabled: supportsCuda(hardware), retry: false, networkMode: "always",
});
