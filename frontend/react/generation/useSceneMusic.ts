import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { backend } from "../../backend";

/** Track the open state per music profile and offer image analysis only while its local model is ready to run. */
export function useSceneMusic(profile: string, supported: boolean) {
  const [openProfile, setOpenProfile] = useState<string | null>(null);
  const catalog = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false, enabled: supported });
  const model = catalog.data?.vision_model;
  const available = supported && Boolean(model?.enabled && model.runtime_available);
  const open = available && openProfile === profile;
  return { available, open, toggle: () => setOpenProfile(open ? null : profile) };
}
