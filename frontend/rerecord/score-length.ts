import { useQuery } from "@tanstack/react-query";
import { flashApi } from "../flash/api";
import { FLASH_PROVIDER } from "../flash/profile";
import type { Transfer } from "./transfer";

/**
 * The transfer at the length its score needs. YuE2 stops at the length limit but stores the whole score,
 * and Flash would break off at the same place. A score the app cannot read keeps the length of the recording.
 * Nothing until the length is known.
 */
export function useWholeScore(transfer: Transfer): Transfer | undefined {
  const { score, target } = transfer;
  const { data, isLoading } = useQuery({
    queryKey: ["score-seconds", score], queryFn: () => flashApi.scoreSeconds(score),
    enabled: target.provider === FLASH_PROVIDER, retry: false, staleTime: Infinity,
  });
  if (isLoading) return undefined;
  return data ? { ...transfer, seconds: Math.ceil(data) } : transfer;
}
