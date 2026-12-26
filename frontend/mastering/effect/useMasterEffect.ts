import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import type { Song } from "../../types";
import { storedEffectQuery } from "./api";
import type { MasterEffect } from "./types";

/**
 * The chosen effect of a master, at first that of the last run. Until it is known, `ready` is false, so no master ever
 * loses its effect by accident.
 */
export function useMasterEffect({ id, master }: Song) {
  const [picked, pick] = useState<MasterEffect | null>();
  const stored = useQuery({ ...storedEffectQuery(id, master?.id), enabled: Boolean(master?.effect) && picked === undefined });
  const effect = picked === undefined ? stored.data ?? null : picked;
  return { effect, pick, ready: picked !== undefined || !master?.effect || stored.isSuccess, error: picked === undefined ? stored.error : null };
}
