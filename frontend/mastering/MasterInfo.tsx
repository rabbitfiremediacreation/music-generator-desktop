import "./master-info.css";

export function MasterInfo({ id, label, text }: { id: string; label: string; text: string }) {
  return <span className="master-info">
    <button type="button" className="sek" aria-label={`ℹ ${label}`} aria-describedby={id}>i</button>
    <span role="tooltip" className="master-info-tooltip" id={id}>{text}</span>
  </span>;
}
