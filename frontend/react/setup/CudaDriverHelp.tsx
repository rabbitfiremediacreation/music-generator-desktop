import { openUrl } from "@tauri-apps/plugin-opener";
import type { Bootstrap, GenerationPolicy } from "../../types";
import { useI18n } from "../i18n";

const DRIVER_PAGE = "https://www.nvidia.com/Download/index.aspx";

interface Props {
  missing: boolean;
  hardware: Bootstrap["hardware"];
  policy?: GenerationPolicy;
  onLinkError: (error: unknown) => void;
}

/** What a missing driver or a failed CUDA start means for songs, and where to find drivers. */
export function CudaDriverHelp({ missing, hardware, policy, onLinkError }: Props) {
  const { t } = useI18n();
  const version = hardware.nvidia?.driver_version;
  const detected = policy?.detected_backend;
  const openDriverPage = () => {
    onLinkError(undefined);
    void openUrl(DRIVER_PAGE).catch(onLinkError);
  };
  return <>
    {version && <p className="small">{t("cuda_driver_version")} {version}</p>}
    {detected !== "cpu" && <p className="small">{t(detected === "vulkan" ? "cuda_vulkan_detected" : "cuda_fallback")}</p>}
    {!missing && <p className="small">{t("cuda_driver_page_hint")}</p>}
    <p><button type="button" className="sek" onClick={openDriverPage}>{t(missing ? "cuda_driver" : "cuda_driver_page")}</button></p>
  </>;
}
