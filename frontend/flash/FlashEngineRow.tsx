import { useState } from "react";
import { useIsMutating, useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { confirm } from "@tauri-apps/plugin-dialog";
import { backend } from "../backend";
import { modelErrorText } from "../expert-mode";
import { useI18n } from "../react/i18n";
import { invalidateModels } from "../react/models/model-state";
import { ProfileLink } from "../react/models/ProfileLink";
import { flashApi } from "./api";
import { FlashInstallProgress } from "./FlashInstallProgress";
import { FlashTermsDialog } from "./FlashTermsDialog";
import { formatBytes, runtimeSize } from "./format";
import { flashText } from "./messages";
import { flashVariants } from "./profile";
import type { FlashStatus } from "./types";
import { flashSetupKey, useFlashSetup } from "./useFlashSetup";
import "./flash.css";

const componentLabels = { acemusic: "component_acemusic", uv: "component_uv", python: "component_python", package: "component_package" } as const;
const backends: Record<string, string> = { metal: "MLX · Apple Metal", cuda: "vLLM + PyTorch · NVIDIA CUDA" };
const LINUX_FEEDBACK = "https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412";

function statusKey(status: FlashStatus, accepted: boolean) {
  if (status.unsupported_reason) return "status_unsupported";
  if (status.installing) return "status_installing";
  if (!accepted) return "status_consent";
  if (status.running) return "status_running";
  if (status.installed) return "status_installed";
  return status.update_available ? "status_update" : "status_missing";
}

/** One row of the engine table. Management details unfold below it; the weights stay in the model inventory. */
export function FlashEngineRow({ onOpenModels }: { onOpenModels: () => void }) {
  const { t, language } = useI18n(), client = useQueryClient();
  const text = flashText(language);
  const { terms, status, setup } = useFlashSetup();
  const catalog = useQuery({ queryKey: ["models", "catalog"], queryFn: backend.modelCatalog });
  const [managing, setManaging] = useState(false);
  const [dialog, setDialog] = useState<"accept" | "view" | null>(null);
  const modelBusy = useIsMutating({ mutationKey: ["models"] }) > 0;
  const installing = useIsMutating({ mutationKey: flashSetupKey }) > 0 || status.data?.installing === true;
  const action = useMutation({
    mutationKey: ["models", "flash-action"],
    mutationFn: async ({ run, question, title }: { run: () => Promise<void>; question?: string; title?: string; done?: string }) => {
      if (question && !await confirm(question, { kind: "warning", title, okLabel: title, cancelLabel: text.cancel })) return false;
      await run();
      return true;
    },
    onSettled: () => invalidateModels(client),
  });
  const failure = setup.error ?? action.error ?? terms.error ?? status.error;
  if (!terms.data || !status.data) return failure ? <tr><td colSpan={4}><p className="setup-error" role="status">{modelErrorText(failure, t)}</p></td></tr> : null;
  const { accepted, record } = terms.data;
  const { components, installed, unsupported_reason, update_available, runtime_bytes, sessions_bytes, free_bytes, folders } = status.data;
  const variants = catalog.data ? flashVariants(catalog.data) : [];
  const backendName = variants[0]?.profile.platforms[0].backend;
  const linux = catalog.data?.hardware.platform === "linux", unsupported = unsupported_reason !== null;
  const busy = modelBusy || installing;
  const bytes = (value: number) => formatBytes(value, language);
  const install = () => accepted ? setup.mutate({}) : setDialog("accept");
  const installLabel = update_available ? text.update : text.install;
  return <>
    <tr>
      <th scope="row">
        <span className="settings-inventory-name">acemusic</span>
        <span className="small">{text.engine}</span>
        <span className="small">{text[statusKey(status.data, accepted)]}</span>
      </th>
      <td className="engine-versions">{components[0] ? <code>{components[0].version}</code> : "—"}</td>
      <td>{components.length > 0 ? runtimeSize(components, language, text) : "—"}</td>
      <td><div className="settings-inventory-actions engine-actions">
        {!installed && <button type="button" className={`sek engine-action--${update_available ? "update" : "install"}`} disabled={busy || unsupported}
          aria-label={`${installLabel} · ${text.engine}`} onClick={install}>{installLabel}</button>}
        <button type="button" className="sek engine-action--install" aria-expanded={managing} aria-label={`${text.manage} · ${text.engine}`}
          onClick={() => setManaging(!managing)}>{text.manage}</button>
      </div>
        {dialog && <FlashTermsDialog terms={terms.data} installs={!installed} onClose={() => setDialog(null)}
      onAccept={dialog === "accept" ? hash => { setDialog(null); setup.mutate({ accepted: hash }); } : undefined} />}</td>
    </tr>
    {(managing || installing || failure || unsupported || linux) && <tr><td colSpan={4}><div className="flash-card">
    {unsupported_reason && <p className="small" role="status">{t(unsupported_reason)}</p>}
    {linux && <p className="small">{text.linux_untested} <ProfileLink url={LINUX_FEEDBACK}>#412</ProfileLink>.</p>}
    {installing && <FlashInstallProgress />}
    {failure && <p className="setup-error" role="alert">{modelErrorText(failure, t)}</p>}
    {managing && <>
    <dl className="flash-facts">
      {backendName && <div><dt>{text.backend}</dt><dd>{backends[backendName] ?? backendName}</dd></div>}
      <div><dt>{text.source}</dt><dd><ProfileLink url="https://huggingface.co/ACE-Music/ACE-Music-V1-Flash">ACE-Music/ACE-Music-V1-Flash</ProfileLink></dd></div>
      <div><dt>{text.license}</dt><dd>ACE Music v1 Flash Community License{record && accepted && ` · ${text.license_accepted(new Date(record.accepted_at).toLocaleString(language))}`}</dd></div>
      {components.length > 0 && <div><dt>{text.size}</dt><dd>{runtimeSize(components, language, text)}</dd></div>}
      {free_bytes !== null && <div><dt>{text.free}</dt><dd>{bytes(free_bytes)}</dd></div>}
      {runtime_bytes > 0 && <div><dt>{text.disk}</dt><dd>{bytes(runtime_bytes)}</dd></div>}
      {sessions_bytes > 0 && <div><dt>{text.sessions}</dt><dd>{bytes(sessions_bytes)}<span className="small">{text.sessions_hint}</span></dd></div>}
      <div><dt>{text.log_folder}</dt><dd>{folders.map(folder => <div key={folder}><code className="wrap-anywhere">{folder}</code></div>)}</dd></div>
    </dl>
    {components.length > 0 && <div className="settings-inventory-table"><table aria-label={text.component}>
      <thead><tr><th scope="col">{text.component}</th><th scope="col">{text.version}</th><th scope="col">{text.license}</th><th scope="col">{text.size}</th></tr></thead>
      <tbody>{components.map(component => <tr key={component.name}>
        <th scope="row"><ProfileLink url={component.source}>{text[componentLabels[component.name as keyof typeof componentLabels]] ?? component.name}</ProfileLink></th>
        <td>{component.version}</td><td>{component.license}</td><td>{component.bytes === null ? text.size_unknown : bytes(component.bytes)}</td>
      </tr>)}</tbody>
    </table></div>}
    {variants.length > 0 && <>
      <h5>{text.models}</h5>
      <ul className="flash-variants">{variants.map(variant => <li key={variant.profile.selection.synthesis}>
        {variant.precision} · {bytes(variant.bytes)} · {variant.installed ? text.models_installed : text.models_missing}
      </li>)}</ul>
    </>}
    <div className="settings-actions">
      {installed && <>
        {!accepted && !unsupported && <button type="button" className="aktion" disabled={busy} onClick={install}>{text.license_view}</button>}
        <button type="button" className="sek" disabled={busy || !accepted || unsupported} onClick={() => action.mutate({ run: flashApi.verifyRuntime, done: text.verified })}>{text.verify}</button>
        <button type="button" className="sek" disabled={busy || !accepted || unsupported} onClick={() => setup.mutate({ repair: true })}>{text.repair}</button>
      </>}
      <button type="button" className="sek" onClick={onOpenModels}>{text.models_open}</button>
      {runtime_bytes > 0 && <button type="button" className="sek danger" disabled={busy}
        onClick={() => action.mutate({ run: flashApi.removeRuntime, question: text.remove_confirm, title: text.remove })}>{text.remove}</button>}
      {sessions_bytes > 0 && <button type="button" className="sek danger" disabled={busy}
        onClick={() => action.mutate({ run: flashApi.clearSessions, question: text.sessions_clear_confirm, title: text.sessions_clear })}>{text.sessions_clear}</button>}
      {accepted && <button type="button" className="sek" onClick={() => setDialog("view")}>{text.license_view}</button>}
      {record && <button type="button" className="sek" disabled={busy}
        onClick={() => action.mutate({ run: flashApi.resetConsent, question: text.license_reset_confirm, title: text.license_reset })}>{text.license_reset}</button>}
    </div>
    {action.data && action.variables.done && <p className="small" role="status">{action.variables.done}</p>}
    </>}
    </div></td></tr>}
  </>;
}
