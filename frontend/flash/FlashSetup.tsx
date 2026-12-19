import { useState } from "react";
import { modelErrorText } from "../expert-mode";
import { useI18n } from "../react/i18n";
import { FlashInstallProgress } from "./FlashInstallProgress";
import { FlashTermsDialog } from "./FlashTermsDialog";
import { knownBytes, runtimeSize } from "./format";
import { flashText } from "./messages";
import type { useFlashSetup } from "./useFlashSetup";

/** Replaces the download button of the model picker until the license and runtime are ready. */
export function FlashSetup({ flash: { terms, status, setup }, modelBytes, modelSpaceLow, withRuntime, recommended, disabled }: {
  flash: ReturnType<typeof useFlashSetup>; modelBytes: number; modelSpaceLow: boolean; withRuntime: boolean; recommended?: string; disabled: boolean;
}) {
  const { t, language } = useI18n();
  const text = flashText(language);
  const [reviewing, setReviewing] = useState(false);
  if (!terms.data || !status.data) {
    const failure = terms.error ?? status.error;
    return failure ? <p className="setup-error" role="alert">{modelErrorText(failure, t)}</p> : <p className="small" role="status">{t("desktop_checking")}</p>;
  }
  const { components, free_bytes } = status.data;
  const installed = !withRuntime || status.data.installed, unsupported_reason = withRuntime ? status.data.unsupported_reason : null;
  const installs = !installed || modelBytes > 0;
  const runtimeBytes = installed ? 0 : knownBytes(components);
  const spaceLow = modelSpaceLow || (free_bytes !== null && runtimeBytes > free_bytes);
  const blocked = disabled || setup.isPending || spaceLow || unsupported_reason !== null;
  const label = terms.data.accepted ? text.setup_install : installs ? text.setup_review : text.setup_review_activate;
  const notes = [recommended && text.setup_recommended(recommended),
    !installed && components.length > 0 && `${text.setup_runtime_size}: ${runtimeSize(components, language, text)}`].filter(Boolean);
  return <>
    {!setup.isPending && <div className="model-download-actions"><button type="button" className="aktion" disabled={blocked}
      onClick={() => terms.data.accepted ? setup.mutate({}) : setReviewing(true)}>{label}</button></div>}
    {notes.length > 0 && <p className="small flash-setup-note">{notes.join(" · ")}</p>}
    {unsupported_reason && <p className="setup-error flash-setup-note" role="status">{t(unsupported_reason)}</p>}
    {spaceLow && <p className="setup-error flash-setup-note" role="status">{text.space_low}</p>}
    {setup.isPending && <FlashInstallProgress />}
    {setup.error && <p className="setup-error flash-setup-note" role="alert">{modelErrorText(setup.error, t)}</p>}
    {reviewing && <FlashTermsDialog terms={terms.data} installs={installs} onClose={() => setReviewing(false)}
      onAccept={accepted => { setReviewing(false); setup.mutate({ accepted }); }} />}
  </>;
}
