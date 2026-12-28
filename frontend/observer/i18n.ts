import { I18N } from "../i18n.js";
import type { Language } from "../locales";

export const observerKeys = [
  "observer_mood", "observer_rain", "observer_morning", "observer_glass", "observer_dense", "observer_balanced",
  "observer_clear", "observer_motion", "observer_still", "observer_alive", "observer_reduced",
] as const;

const labels: Record<Language, readonly string[]> = {
  de: ["Stimmung", "Regen", "Morgen", "Durchsicht", "Dezent", "Mittel", "Klar", "Eigenleben", "Still", "Lebendig", "Bei reduzierter Bewegung bleibt das Archiv ein Standbild."],
  en: ["Mood", "Rain", "Morning", "Transparency", "Subtle", "Medium", "Clear", "Motion", "Still", "Alive", "Reduced motion keeps the archive still."],
  es: ["Ambiente", "Lluvia", "Mañana", "Transparencia", "Sutil", "Media", "Clara", "Movimiento", "Estático", "Animado", "Con el movimiento reducido, el archivo permanece estático."],
  fr: ["Ambiance", "Pluie", "Matin", "Transparence", "Discrète", "Moyenne", "Claire", "Animation", "Fixe", "Vivante", "La réduction des animations garde les archives immobiles."],
  it: ["Atmosfera", "Pioggia", "Mattino", "Trasparenza", "Discreta", "Media", "Nitida", "Movimento", "Fermo", "Animato", "Con il movimento ridotto l’archivio rimane immobile."],
  pt: ["Ambiente", "Chuva", "Manhã", "Transparência", "Sutil", "Média", "Clara", "Movimento", "Estático", "Animado", "Com movimento reduzido, o arquivo permanece estático."],
  tr: ["Atmosfer", "Yağmur", "Sabah", "Saydamlık", "Hafif", "Orta", "Net", "Hareket", "Durgun", "Canlı", "Hareket azaltıldığında arşiv sabit kalır."],
  pl: ["Nastrój", "Deszcz", "Poranek", "Przezroczystość", "Subtelna", "Średnia", "Wyraźna", "Ruch", "Bez ruchu", "Żywy", "Przy ograniczonym ruchu archiwum pozostaje nieruchome."],
  ru: ["Атмосфера", "Дождь", "Утро", "Прозрачность", "Слабая", "Средняя", "Высокая", "Движение", "Статика", "Анимация", "При ограничении движения архив остаётся неподвижным."],
  uk: ["Атмосфера", "Дощ", "Ранок", "Прозорість", "Низька", "Середня", "Висока", "Рух", "Статика", "Анімація", "Коли рух обмежено, архів залишається нерухомим."],
  ja: ["雰囲気", "雨", "朝", "透明度", "控えめ", "中", "クリア", "動き", "静止", "生き生き", "視差効果を減らす設定では、書庫は静止画で表示されます。"],
  zh: ["氛围", "雨天", "清晨", "透明度", "低", "中", "高", "动态效果", "静止", "生动", "启用减少动态效果时，档案馆会显示为静态画面。"],
};

for (const [language, messages] of Object.entries(labels)) {
  Object.assign(I18N[language as Language], Object.fromEntries(observerKeys.map((key, index) => [key, messages[index]])));
}
