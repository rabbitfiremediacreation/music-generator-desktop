import { useMutation, useQuery } from "@tanstack/react-query";
import { stemApi } from "../../stems";

/** The user's own voices and what is still missing before they can be used. */
export function useStemVoices(enabled = true) {
  const overview = useQuery({
    queryKey: ["stem-voices"], queryFn: stemApi.voices, enabled, networkMode: "always", retry: false,
    refetchInterval: query => query.state.data?.base_installing ? 1500 : false,
  });
  const options = { networkMode: "always", onSettled: () => overview.refetch() } as const;
  return {
    overview,
    installBase: useMutation({ ...options, mutationFn: stemApi.installVoiceBase }),
    add: useMutation({
      ...options,
      mutationFn: ({ title, name, confirmed }: { title: string; name: string; confirmed: boolean }) => stemApi.importVoice(title, name, confirmed),
    }),
    remove: useMutation({ ...options, mutationFn: stemApi.removeVoice }),
  };
}

export type StemVoiceLibrary = ReturnType<typeof useStemVoices>;
