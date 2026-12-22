import { I18N } from "../i18n.js";
import type { Language } from "../locales";

type Key = "master_low_end" | "master_low_end_hint";

/** Texts for the control of the low end. */
const texts: Record<Language, Record<Key, string>> = {
  de: { master_low_end: "Tiefbass-Kontrolle", master_low_end_hint: "Senkt Töne unter etwa 120 Hz, die über die Zielkurve der Stilrichtung hinausragen, um höchstens 6 dB. Mit getrennten Spuren nur auf der Bassspur. Ein Tiefbass, der schon passt, bleibt unverändert. Bei 0 % ist sie aus." },
  en: { master_low_end: "Low-end control", master_low_end_hint: "Lowers notes below about 120 Hz that rise above the target curve of the style, by at most 6 dB. With separated tracks only on the bass track. A low end that already fits stays unchanged. At 0 % it is off." },
  es: { master_low_end: "Control de graves", master_low_end_hint: "Baja las notas por debajo de unos 120 Hz que sobresalen de la curva objetivo del estilo, como máximo 6 dB. Con pistas separadas, solo en la pista de bajo. Unos graves que ya encajan no cambian. Al 0 % está desactivado." },
  fr: { master_low_end: "Contrôle des basses", master_low_end_hint: "Abaisse les notes sous 120 Hz environ qui dépassent la courbe cible du style, de 6 dB au plus. Avec des pistes séparées, seulement sur la piste de basse. Des basses déjà adaptées restent inchangées. À 0 %, il est désactivé." },
  it: { master_low_end: "Controllo dei bassi", master_low_end_hint: "Abbassa le note sotto circa 120 Hz che superano la curva obiettivo dello stile, al massimo di 6 dB. Con tracce separate solo sulla traccia del basso. Bassi già adatti restano invariati. Allo 0 % è disattivato." },
  pt: { master_low_end: "Controlo de graves", master_low_end_hint: "Baixa as notas abaixo de cerca de 120 Hz que ultrapassam a curva-alvo do estilo, no máximo 6 dB. Com faixas separadas, só na faixa do baixo. Graves que já se ajustam ficam inalterados. A 0 % está desligado." },
  tr: { master_low_end: "Derin bas kontrolü", master_low_end_hint: "Yaklaşık 120 Hz’in altında, tarzın hedef eğrisini aşan notaları en fazla 6 dB azaltır. Ayrılmış parçalarla yalnızca bas parçasında çalışır. Zaten uyan bir bas değişmez. %0’da kapalıdır." },
  pl: { master_low_end: "Kontrola niskiego basu", master_low_end_hint: "Obniża dźwięki poniżej około 120 Hz, które wystają ponad krzywą docelową stylu, najwyżej o 6 dB. Przy rozdzielonych ścieżkach tylko na ścieżce basu. Bas, który już pasuje, pozostaje bez zmian. Przy 0 % jest wyłączona." },
  ru: { master_low_end: "Контроль низкого баса", master_low_end_hint: "Снижает ноты ниже примерно 120 Гц, выступающие над целевой кривой стиля, не более чем на 6 дБ. С разделёнными дорожками — только на дорожке баса. Подходящий низкий бас не меняется. При 0 % выключен." },
  uk: { master_low_end: "Контроль низького басу", master_low_end_hint: "Знижує ноти нижче приблизно 120 Гц, що виступають над цільовою кривою стилю, щонайбільше на 6 дБ. З розділеними доріжками — лише на доріжці басу. Низький бас, який уже підходить, не змінюється. При 0 % вимкнено." },
  ja: { master_low_end: "低域コントロール", master_low_end_hint: "約 120 Hz 以下で、スタイルの目標カーブを超える音を最大 6 dB 下げます。トラックを分離した場合はベーストラックだけに作用します。すでに合っている低域は変わりません。0 % でオフになります。" },
  zh: { master_low_end: "低频控制", master_low_end_hint: "降低约 120 Hz 以下超出风格目标曲线的音，最多 6 dB。使用分离音轨时只作用于贝斯音轨。已经合适的低频保持不变。0 % 时关闭。" },
};

for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
