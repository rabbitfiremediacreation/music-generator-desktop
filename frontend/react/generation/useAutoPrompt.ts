import { useMemo } from "react";
import { randomPrompt } from "../../prompts";

/**
 * The prompt a song gets while its description is empty, rolled in advance so that its length can be counted.
 * It enters the field with the song, so clearing the field afterwards rolls a new one.
 */
export function useAutoPrompt(empty: boolean, instrumental: boolean): string | undefined {
  return useMemo(() => empty ? randomPrompt(instrumental) : undefined, [empty, instrumental]);
}
