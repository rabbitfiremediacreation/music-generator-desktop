import { useQuery } from "@tanstack/react-query";
import { settingsQuery } from "../../react/data";
import { effectsQuery } from "./api";
import { sameEffect, type MasterEffect } from "./types";

/** The effects of the last search. While the switch under Settings → Labs is off, nobody asks for them. */
export function useEffectList(wanted = true) {
  const enabled = useQuery({ ...settingsQuery(), enabled: wanted }).data?.labs_vst3 === true;
  const { data: list, error } = useQuery({ ...effectsQuery(), enabled: wanted && enabled });
  return { enabled, list, error, has: (effect: MasterEffect) => list?.effects.some(item => sameEffect(item, effect)) === true };
}
