import { I18N } from "../i18n.js";
import type { Language } from "../locales";

type Key =
  | "master_style" | "master_style_hint" | "master_style_automatic" | "master_style_neutral" | "master_style_pop"
  | "master_style_electronic" | "master_style_rock" | "master_style_hip_hop" | "master_style_acoustic";

/** Texts for the musical style, whose target curve the tonal balance of a master follows. */
const texts: Record<Language, Record<Key, string>> = {
  de: {
    master_style: "Stilrichtung",
    master_style_hint: "Wählt die Zielkurve der Klangbalance. Automatisch erkennt die App den Stil an Stil und Prompt des Songs. Das Preset bleibt der Klangcharakter darüber.",
    master_style_automatic: "Automatisch", master_style_neutral: "Neutral", master_style_pop: "Pop", master_style_electronic: "Elektronisch/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-Hop", master_style_acoustic: "Akustisch",
  },
  en: {
    master_style: "Style",
    master_style_hint: "Chooses the target curve of the tonal balance. Automatic detects the style from the song’s style and prompt. The preset stays the sound character on top.",
    master_style_automatic: "Automatic", master_style_neutral: "Neutral", master_style_pop: "Pop", master_style_electronic: "Electronic/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acoustic",
  },
  es: {
    master_style: "Estilo",
    master_style_hint: "Elige la curva objetivo del equilibrio tonal. Automático detecta el estilo a partir del estilo y el prompt de la canción. El preset sigue siendo el carácter sonoro encima.",
    master_style_automatic: "Automático", master_style_neutral: "Neutro", master_style_pop: "Pop", master_style_electronic: "Electrónica/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acústico",
  },
  fr: {
    master_style: "Style",
    master_style_hint: "Choisit la courbe cible de l’équilibre tonal. Automatique détecte le style à partir du style et du prompt du morceau. Le preset reste le caractère sonore par-dessus.",
    master_style_automatic: "Automatique", master_style_neutral: "Neutre", master_style_pop: "Pop", master_style_electronic: "Électronique/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acoustique",
  },
  it: {
    master_style: "Stile",
    master_style_hint: "Sceglie la curva obiettivo dell’equilibrio tonale. Automatico riconosce lo stile da stile e prompt del brano. Il preset resta il carattere sonoro sopra.",
    master_style_automatic: "Automatico", master_style_neutral: "Neutro", master_style_pop: "Pop", master_style_electronic: "Elettronica/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acustico",
  },
  pt: {
    master_style: "Estilo",
    master_style_hint: "Escolhe a curva-alvo do equilíbrio tonal. Automático deteta o estilo a partir do estilo e do prompt da música. O preset continua a ser o caráter sonoro por cima.",
    master_style_automatic: "Automático", master_style_neutral: "Neutro", master_style_pop: "Pop", master_style_electronic: "Eletrónica/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acústico",
  },
  tr: {
    master_style: "Tarz",
    master_style_hint: "Ton dengesinin hedef eğrisini seçer. Otomatik, tarzı şarkının tarz ve istem metninden algılar. Preset bunun üzerindeki ses karakteri olarak kalır.",
    master_style_automatic: "Otomatik", master_style_neutral: "Nötr", master_style_pop: "Pop", master_style_electronic: "Elektronik/Kulüp",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Akustik",
  },
  pl: {
    master_style: "Styl",
    master_style_hint: "Wybiera krzywą docelową balansu tonalnego. Automatycznie rozpoznaje styl na podstawie stylu i promptu utworu. Preset pozostaje charakterem brzmienia ponad nią.",
    master_style_automatic: "Automatycznie", master_style_neutral: "Neutralny", master_style_pop: "Pop", master_style_electronic: "Elektronika/Klub",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Akustyczny",
  },
  ru: {
    master_style: "Стиль",
    master_style_hint: "Выбирает целевую кривую тонального баланса. «Автоматически» определяет стиль по стилю и промпту песни. Пресет остаётся характером звучания поверх неё.",
    master_style_automatic: "Автоматически", master_style_neutral: "Нейтральный", master_style_pop: "Поп", master_style_electronic: "Электроника/клуб",
    master_style_rock: "Рок", master_style_hip_hop: "Хип-хоп", master_style_acoustic: "Акустика",
  },
  uk: {
    master_style: "Стиль",
    master_style_hint: "Обирає цільову криву тонального балансу. «Автоматично» визначає стиль за стилем і промптом пісні. Пресет лишається характером звучання поверх неї.",
    master_style_automatic: "Автоматично", master_style_neutral: "Нейтральний", master_style_pop: "Поп", master_style_electronic: "Електроніка/клуб",
    master_style_rock: "Рок", master_style_hip_hop: "Хіп-хоп", master_style_acoustic: "Акустика",
  },
  ja: {
    master_style: "スタイル",
    master_style_hint: "トーンバランスの目標カーブを選びます。「自動」は曲のスタイルとプロンプトからスタイルを判定します。プリセットはその上の音のキャラクターとして残ります。",
    master_style_automatic: "自動", master_style_neutral: "ニュートラル", master_style_pop: "ポップ", master_style_electronic: "エレクトロニック/クラブ",
    master_style_rock: "ロック", master_style_hip_hop: "ヒップホップ", master_style_acoustic: "アコースティック",
  },
  zh: {
    master_style: "风格",
    master_style_hint: "选择音色平衡的目标曲线。“自动”会根据歌曲的风格和提示词识别风格。预设仍是其上的音色特点。",
    master_style_automatic: "自动", master_style_neutral: "中性", master_style_pop: "流行", master_style_electronic: "电子/俱乐部",
    master_style_rock: "摇滚", master_style_hip_hop: "嘻哈", master_style_acoustic: "原声",
  },
};

for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
