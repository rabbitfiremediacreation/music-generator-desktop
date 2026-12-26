import { useIsMutating, useQuery, type QueryClient } from "@tanstack/react-query";
import cudaPin from "../../models/cuda-windows.json";
import { backend } from "../backend";
import { cudaStatusKey, cudaStatusQuery, supportsCuda } from "../react/setup/cuda-status";
import type { Bootstrap, CudaStatus, DownloadProgress } from "../types";
import type { EasyModel } from "./models";

export const cudaInstallKey = ["cuda", "install"] as const;
const progressKey = ["cuda", "progress"] as const;
const stageKey = ["cuda", "stage"] as const;

/**
 * The CUDA runtime this model lacks, or undefined while there is nothing to install.
 * Only the ACE-Step engine contains a CUDA backend. The other engines for Windows use Vulkan.
 */
export function useMissingCuda({ selection }: EasyModel, hardware: Bootstrap["hardware"]): CudaStatus | undefined {
  const wanted = supportsCuda(hardware) && selection.provider === "ace-step";
  const status = useQuery({ ...cudaStatusQuery(hardware), enabled: wanted }).data;
  const installing = useIsMutating({ mutationKey: cudaInstallKey }) > 0;
  return wanted && !installing && status?.state === "runtime_missing" ? status : undefined;
}

/** Space for the archives and the unpacked files, which exist side by side during the installation. */
export function cudaSpace({ download_bytes }: CudaStatus): number {
  return cudaPin.components.reduce((bytes, component) => bytes + component.installed_bytes, download_bytes);
}

/** Install the runtime and share the new check result with every view. */
export async function installCuda(client: QueryClient): Promise<CudaStatus> {
  client.setQueryData(progressKey, null);
  client.setQueryData(stageKey, null);
  const status = await backend.installCuda();
  client.setQueriesData({ queryKey: cudaStatusKey }, status);
  for (const key of ["generation-policy", "health"]) void client.invalidateQueries({ queryKey: [key] });
  return status;
}

export const cancelCuda = () => backend.cancelTransfer("engines", "cuda");

/** Progress of the CUDA download. Unpacking and the final check do not report a size. */
export function useCudaProgress(): Pick<DownloadProgress, "phase" | "downloaded" | "total"> | null | undefined {
  const progress = useQuery<DownloadProgress | null>({ queryKey: progressKey, queryFn: async () => null, enabled: false }).data;
  const stage = useQuery<string | null>({ queryKey: stageKey, queryFn: async () => null, enabled: false }).data;
  return stage ? { phase: stage === "installing" ? "installing" : "verifying", downloaded: 0, total: 0 } : progress;
}
