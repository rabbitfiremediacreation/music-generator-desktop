import { useMutation, useQuery } from "@tanstack/react-query";
import { stemApi, type StemVoiceKind, type StemVoices } from "../../stems";

const kinds: StemVoiceKind[] = ["recording", "rvc"];

/** The kind whose model is being downloaded. There is only one download at a time. */
export function installing(voices?: StemVoices) {
  return kinds.find(kind => voices?.models?.[kind].installing);
}

/** The user's own voices and what is still missing before they can be used. */
export function useStemVoices(enabled = true) {
  const overview = useQuery({
    queryKey: ["stem-voices"], queryFn: stemApi.voices, enabled, networkMode: "always", retry: false,
    refetchInterval: query => installing(query.state.data) ? 1500 : false,
  });
  const options = { networkMode: "always", onSettled: () => overview.refetch() } as const;
  return {
    overview,
    installModel: useMutation({ ...options, mutationFn: stemApi.installVoiceModel }),
    add: useMutation({
      ...options,
      mutationFn: ({ title, name, confirmed }: { title: string; name: string; confirmed: boolean }) => stemApi.importVoice(title, name, confirmed),
    }),
    remove: useMutation({ ...options, mutationFn: stemApi.removeVoice }),
  };
}

export type StemVoiceLibrary = ReturnType<typeof useStemVoices>;
