import { I18N } from "./i18n.js";
import type { Language } from "./locales";

const keys = ["cfg_scale", "cfg_scale_tip"] as const;
const translations: Record<Language, readonly [string, string]> = {
  de: ["Guidance (CFG)", "Wie stark die Beschreibung die Diffusion lenkt. Höher = näher am Prompt, niedriger = freier."],
  en: ["Guidance (CFG)", "How strongly the description steers diffusion. Higher = closer to the prompt, lower = freer."],
  es: ["Guía (CFG)", "Cuánto dirige la descripción la difusión. Más alto = más fiel al prompt, más bajo = más libre."],
  fr: ["Guidage (CFG)", "À quel point la description oriente la diffusion. Plus haut = plus proche du prompt, plus bas = plus libre. Valeur du modèle : 6."],
  it: ["Guida (CFG)", "Quanto la descrizione guida la diffusione. Più alto = più vicino al prompt, più basso = più libero."],
  pt: ["Orientação (CFG)", "Quanto a descrição conduz a difusão. Mais alto = mais fiel ao prompt, mais baixo = mais livre."],
  tr: ["Yönlendirme (CFG)", "Açıklamanın yayılımı ne kadar yönlendirdiği. Yüksek = prompta daha yakın, düşük = daha serbest."],
  pl: ["Prowadzenie (CFG)", "Jak mocno opis steruje dyfuzją. Wyżej = bliżej promptu, niżej = swobodniej."],
  ru: ["Наведение (CFG)", "Насколько описание направляет диффузию. Выше = ближе к запросу, ниже = свободнее."],
  uk: ["Наведення (CFG)", "Наскільки опис спрямовує дифузію. Вище = ближче до запиту, нижче = вільніше."],
  ja: ["ガイダンス (CFG)", "説明が拡散をどれだけ導くか。高いほどプロンプトに近く、低いほど自由になります。"],
  zh: ["引导 (CFG)", "描述对扩散的引导强度。越高越贴近提示词，越低越自由。"],
};
for (const [language, values] of Object.entries(translations)) {
  Object.assign(I18N[language as Language], Object.fromEntries(keys.map((key, i) => [key, values[i]])));
}
