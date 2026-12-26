import { useMutation, useQuery } from "@tanstack/react-query";
import { downloadName } from "../download-progress";
import { useI18n } from "../react/i18n";
import { flashApi, flashProgressQuery } from "./api";
import { formatBytes } from "./format";
import { flashText } from "./messages";

const components: Record<string, "component_acemusic" | "component_uv"> = { acemusic: "component_acemusic", uv: "component_uv" };

/** The Python step reports no size, so its bar stays open instead of showing an invented value. */
export function FlashInstallProgress() {
  const { t, language } = useI18n();
  const text = flashText(language);
  const progress = useQuery(flashProgressQuery()).data;
  const cancel = useMutation({ mutationFn: flashApi.cancelInstall });
  const component = text[components[progress?.file.split("-")[0] ?? ""] ?? "component_python"];
  const measured = progress && progress.phase !== "installing" && progress.total > 0;
  return <div className="flash-progress">
    <progress className="model-progress" aria-label={text.installing} max={measured ? progress.total : undefined} value={measured ? progress.downloaded : undefined} />
    <p className="small" role="status" aria-live="polite">{text.installing}{progress && ` · ${downloadName({ ...progress, file: component }, t)}`}
      {measured && ` · ${t(`desktop_${progress.phase}`)} ${formatBytes(progress.downloaded, language)} / ${formatBytes(progress.total, language)}`}</p>
    <button type="button" className="sek" disabled={cancel.isPending} onClick={() => cancel.mutate()}>{text.cancel}</button>
  </div>;
}
