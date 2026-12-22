import { AceMusicLink } from "../flash/AceMusicLink";
import { useI18n } from "../react/i18n";
import { ProfileLink } from "../react/models/ProfileLink";
import weights from "../../models/acemusic-cpp-models.json";
import type { Quantization } from "./api";
import { weightsText } from "./weights-messages";

const { repository, revision, license, license_url } = weights.source;

/** Says before the download who made the files, what they derive from and which license applies. */
export function AdaptedWeights({ quantization }: { quantization: Quantization }) {
  const text = weightsText(useI18n().language);
  return <section className="labs-weights" aria-label={text.heading}>
    <dl>
      <div><dt>{text.kind}</dt><dd><strong>{text.adapted}</strong><br />{text.adapted_hint}</dd></div>
      <div><dt>{text.converted_by}</dt><dd><ProfileLink url={`https://huggingface.co/${repository}/tree/${revision}`}>{repository}</ProfileLink></dd></div>
      <div><dt>{text.format}</dt><dd>GGUF {quantization}</dd></div>
      <div><dt>{text.original}</dt><dd>ACE Music v1 Flash · <AceMusicLink /></dd></div>
      <div><dt>{text.license}</dt><dd><ProfileLink url={license_url}>{license}</ProfileLink></dd></div>
      <div><dt>{text.contained}</dt><dd>{text.language_detection}</dd></div>
    </dl>
  </section>;
}
