import { useCallback, useEffect, useRef, useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import { settingsChanges } from "../../expert-mode";
import { pickFolder } from "../../path-dialogs";
import type { Settings, SettingsPatch } from "../../types";

/** Keep durable device writes separate from the dialog's unsaved settings draft. */
export function useSettingsDraft(open: boolean, onClose: () => void, onBusyChange: (busy: boolean) => void) {
  const client = useQueryClient();
  const [draft, setDraft] = useState<Settings>();
  const [status, setStatus] = useState("");
  const [failure, setFailure] = useState<unknown>();
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [pending, setPending] = useState(false);
  const revision = useRef(0);
  const before = useRef<Settings | undefined>(undefined);
  const active = useRef<Promise<Settings> | undefined>(undefined);
  const submitting = useRef(false);
  const choosing = useRef(false);
  const save = useMutation({ mutationKey: ["settings", "save"], mutationFn: (values: SettingsPatch) => backend.saveSettings(values), retry: false, networkMode: "always" });
  const mutate = save.mutateAsync;
  const invalidateSession = useCallback(() => { revision.current++; }, []);

  async function refresh() {
    await Promise.all([ ["settings"], ["models", "catalog"], ["generation-policy"], ["health"], ["stem-models"] ].map(queryKey => client.invalidateQueries({ queryKey })));
  }

  async function load() {
    const current = ++revision.current;
    setLoading(true); setDraft(undefined); before.current = undefined;
    setFailure(undefined); setStatus("settings_loading");
    if (active.current) await active.current.catch(() => undefined);
    if (current !== revision.current) return;
    try {
      const settings = await client.fetchQuery({ queryKey: ["settings"], queryFn: backend.settings, staleTime: 0, retry: false, networkMode: "always" });
      if (current !== revision.current) return;
      before.current = settings; setDraft(settings); setStatus("");
    } catch {
      if (current === revision.current) setStatus("settings_load_failed");
    } finally { if (current === revision.current) setLoading(false); }
  }

  useEffect(() => {
    if (open) void load();
    else invalidateSession();
    return invalidateSession;
    // Opening starts one fresh read; query refreshes must preserve the current draft.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
  useEffect(() => { onBusyChange(open || pending || saving); }, [open, pending, saving, onBusyChange]);
  useEffect(() => () => onBusyChange(false), [onBusyChange]);

  const change = (values: SettingsPatch) => setDraft(value => value ? { ...value, ...values } : value);
  /** Pick a song or model folder; replies from a closed dialog session are ignored. */
  async function selectDirectory(field: "songs_dir" | "models_dir") {
    if (!draft || choosing.current) return;
    const current = revision.current;
    choosing.current = true; setFailure(undefined);
    try {
      const path = await pickFolder(field === "models_dir" ? "models" : "songs", draft[field], true);
      if (path && current === revision.current) change({ [field]: path });
    } catch (error) { if (current === revision.current) setFailure(error); }
    finally { choosing.current = false; }
  }
  /** Adopt a folder that a move already saved, so the draft does not revert it. */
  function acceptFolder(values: Partial<Pick<Settings, "models_dir" | "media_dir">>) {
    if (before.current) before.current = { ...before.current, ...values };
    setDraft(value => value && { ...value, ...values });
  }
  async function device(value: Settings["lm_device"]) {
    if (!before.current || active.current || loading || saving) return;
    const current = revision.current;
    const previous = before.current.lm_device;
    change({ lm_device: value }); setPending(true); setStatus("settings_device_saving");
    const operation = mutate({ lm_device: value }); active.current = operation;
    try {
      const result = await operation;
      if (current === revision.current && before.current) {
        before.current = { ...before.current, lm_device: result.lm_device };
        setStatus("settings_device_saved");
      }
      await refresh();
    } catch {
      if (current === revision.current) { change({ lm_device: previous }); setStatus("settings_device_failed"); }
    } finally {
      if (active.current === operation) active.current = undefined;
      setPending(false);
    }
  }
  async function submit() {
    if (!draft || !before.current || active.current || loading || submitting.current) return;
    submitting.current = true;
    const current = revision.current;
    const values = settingsChanges(before.current, {
      lm_device: draft.lm_device, cpu_iteration_behavior: draft.cpu_iteration_behavior,
      timeout_minutes: Number(draft.timeout_minutes), songs_dir: draft.songs_dir.trim(), models_dir: draft.models_dir.trim(),
      export_format: draft.export_format, expert_mode: draft.expert_mode,
      update_stream: draft.update_stream,
      generate_cover_art: draft.generate_cover_art,
      labs_new_lyrics: draft.labs_new_lyrics,
      labs_voices: draft.labs_voices,
      labs_older_gpus: draft.labs_older_gpus,
      labs_flash_vulkan: draft.labs_flash_vulkan,
      labs_acemusic_cpp: draft.labs_acemusic_cpp,
      labs_training: draft.labs_training,
      labs_vst3: draft.labs_vst3,
      labs_debug_tools: draft.labs_debug_tools,
      labs_sound_effects: draft.labs_sound_effects,
      labs_rerecord: draft.labs_rerecord,
      labs_chord_sheet: draft.labs_chord_sheet,
      labs_lead_sheet: draft.labs_lead_sheet,
      stem_engine: draft.stem_engine,
      flash_dit_precision: draft.flash_dit_precision,
      flash_low_vram: draft.flash_low_vram,
    });
    setSaving(true); setFailure(undefined); setStatus("");
    try {
      if (Object.keys(values).length) {
        const operation = mutate(values); active.current = operation;
        try { await operation; } finally { if (active.current === operation) active.current = undefined; }
      }
      await refresh();
      if (current === revision.current) onClose();
    } catch (error) { if (current === revision.current) setFailure(error); }
    finally { submitting.current = false; setSaving(false); }
  }
  async function applyExpertMode() {
    if (!draft || !before.current || active.current || loading || saving || draft.expert_mode === before.current.expert_mode) return;
    const current = revision.current;
    setPending(true); setFailure(undefined);
    const operation = mutate({ expert_mode: draft.expert_mode }); active.current = operation;
    try {
      const result = await operation;
      if (current === revision.current && before.current) {
        before.current = { ...before.current, expert_mode: result.expert_mode };
        change({ expert_mode: result.expert_mode });
      }
      await refresh();
    } catch (error) { if (current === revision.current) setFailure(error); }
    finally {
      if (active.current === operation) active.current = undefined;
      setPending(false);
    }
  }
  const dirty = !!draft && !!before.current && Object.keys(settingsChanges(before.current, draft)).length > 0;
  return { draft, status, failure, loading, saving, pending, dirty, confirmedExpertMode: before.current?.expert_mode, load, change, device, submit, applyExpertMode, selectDirectory, acceptFolder };
}
