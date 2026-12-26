import { usePlayer } from "../../react/player";
import type { Song } from "../../types";
import type { MasterOptions } from "../types";
import { effectApi } from "./api";
import { EffectChoice } from "./EffectChoice";
import type { MasterEffect } from "./types";
import type { useEffectHost } from "./useEffectHost";
import { useEffectList } from "./useEffectList";
import type { useMasterEffect } from "./useMasterEffect";

interface Props {
  song: Song; options: MasterOptions; choice: ReturnType<typeof useMasterEffect>; host: ReturnType<typeof useEffectHost>; disabled: boolean;
}

const texts = { hint: "master_effect_hint", open: "master_effect_open" };

/**
 * The VST 3 effect of a master. It is only there with its switch under Settings → Labs, or while the master still names
 * an effect: then it can at least be removed.
 */
export function MasterEffectChoice({ song, options, choice, host, disabled }: Props) {
  const player = usePlayer(), { enabled } = useEffectList();
  const { effect, pick } = choice;
  if (!enabled && !song.master?.effect && !effect) return null;

  const open = (effect: MasterEffect) => {
    if (player.playing && player.song) player.play(player.song);
    void host.open((request, onChange) => effectApi.open(song.id, options, effect, request, onChange), state => pick({ ...effect, state }));
  };
  return <EffectChoice effect={effect} pick={pick} open={open} host={host} disabled={disabled} error={choice.error} texts={texts} />;
}
