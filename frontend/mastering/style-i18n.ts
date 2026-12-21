import { I18N } from "../i18n.js";
import type { Language } from "../locales";

type Key =
  | "master_style" | "master_style_hint" | "master_style_automatic" | "master_style_neutral" | "master_style_pop"
  | "master_style_electronic" | "master_style_rock" | "master_style_hip_hop" | "master_style_acoustic"
  | "master_style_amount" | "master_style_amount_hint";

/** Texts for the musical style, whose target curve the tonal balance of a master follows. */
const texts: Record<Language, Record<Key, string>> = {
  de: {
    master_style: "Stilrichtung",
    master_style_hint: "Wählt die Zielkurve der Klangbalance. Automatisch erkennt die App den Stil an Stil, Prompt oder Beschreibung des Songs. Das Preset bleibt der Klangcharakter darüber.",
    master_style_automatic: "Automatisch", master_style_neutral: "Neutral", master_style_pop: "Pop", master_style_electronic: "Elektronisch/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-Hop", master_style_acoustic: "Akustisch",
    master_style_amount: "Stilstärke", master_style_amount_hint: "Wie weit der Stil über die Grenzen des Presets hinausgehen darf: bei 100 % bis zu 3 dB je Band, bei 0 % nur innerhalb. Ein Song, der schon zur Kurve passt, bleibt unverändert. Neutral nutzt sie nicht.",
  },
  en: {
    master_style: "Style",
    master_style_hint: "Chooses the target curve of the tonal balance. Automatic detects the style from the song’s style, prompt or caption. The preset stays the sound character on top.",
    master_style_automatic: "Automatic", master_style_neutral: "Neutral", master_style_pop: "Pop", master_style_electronic: "Electronic/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acoustic",
    master_style_amount: "Style strength", master_style_amount_hint: "How far the style may go beyond the limits of the preset: up to 3 dB per band at 100 %, only within them at 0 %. A song that already fits the curve stays unchanged. Neutral ignores it.",
  },
  es: {
    master_style: "Estilo",
    master_style_hint: "Elige la curva objetivo del equilibrio tonal. Automático detecta el estilo a partir del estilo, el prompt o la descripción de la canción. El preset sigue siendo el carácter sonoro encima.",
    master_style_automatic: "Automático", master_style_neutral: "Neutro", master_style_pop: "Pop", master_style_electronic: "Electrónica/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acústico",
    master_style_amount: "Intensidad del estilo", master_style_amount_hint: "Cuánto puede ir el estilo más allá de los límites del preset: hasta 3 dB por banda al 100 %, solo dentro de ellos al 0 %. Una canción que ya se ajusta a la curva no cambia. Neutro no la usa.",
  },
  fr: {
    master_style: "Style",
    master_style_hint: "Choisit la courbe cible de l’équilibre tonal. Automatique détecte le style à partir du style, du prompt ou de la description du morceau. Le preset reste le caractère sonore par-dessus.",
    master_style_automatic: "Automatique", master_style_neutral: "Neutre", master_style_pop: "Pop", master_style_electronic: "Électronique/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acoustique",
    master_style_amount: "Intensité du style", master_style_amount_hint: "Jusqu’où le style peut dépasser les limites du preset : jusqu’à 3 dB par bande à 100 %, seulement à l’intérieur à 0 %. Un morceau qui suit déjà la courbe reste inchangé. Neutre l’ignore.",
  },
  it: {
    master_style: "Stile",
    master_style_hint: "Sceglie la curva obiettivo dell’equilibrio tonale. Automatico riconosce lo stile da stile, prompt o descrizione del brano. Il preset resta il carattere sonoro sopra.",
    master_style_automatic: "Automatico", master_style_neutral: "Neutro", master_style_pop: "Pop", master_style_electronic: "Elettronica/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acustico",
    master_style_amount: "Intensità dello stile", master_style_amount_hint: "Quanto lo stile può andare oltre i limiti del preset: fino a 3 dB per banda al 100 %, solo al loro interno allo 0 %. Un brano che segue già la curva resta invariato. Neutro la ignora.",
  },
  pt: {
    master_style: "Estilo",
    master_style_hint: "Escolhe a curva-alvo do equilíbrio tonal. Automático deteta o estilo a partir do estilo, do prompt ou da descrição da música. O preset continua a ser o caráter sonoro por cima.",
    master_style_automatic: "Automático", master_style_neutral: "Neutro", master_style_pop: "Pop", master_style_electronic: "Eletrónica/Club",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Acústico",
    master_style_amount: "Intensidade do estilo", master_style_amount_hint: "Até onde o estilo pode ir além dos limites do preset: até 3 dB por banda a 100 %, só dentro deles a 0 %. Uma música que já segue a curva fica inalterada. Neutro ignora-a.",
  },
  tr: {
    master_style: "Tarz",
    master_style_hint: "Ton dengesinin hedef eğrisini seçer. Otomatik, tarzı şarkının tarz, istem veya açıklama metninden algılar. Preset bunun üzerindeki ses karakteri olarak kalır.",
    master_style_automatic: "Otomatik", master_style_neutral: "Nötr", master_style_pop: "Pop", master_style_electronic: "Elektronik/Kulüp",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Akustik",
    master_style_amount: "Tarz yoğunluğu", master_style_amount_hint: "Tarzın preset sınırlarının ne kadar ötesine geçebileceği: %100’de bant başına 3 dB’e kadar, %0’da yalnızca sınırlar içinde. Eğriye zaten uyan bir şarkı değişmez. Nötr bunu kullanmaz.",
  },
  pl: {
    master_style: "Styl",
    master_style_hint: "Wybiera krzywą docelową balansu tonalnego. Automatycznie rozpoznaje styl na podstawie stylu, promptu lub opisu utworu. Preset pozostaje charakterem brzmienia ponad nią.",
    master_style_automatic: "Automatycznie", master_style_neutral: "Neutralny", master_style_pop: "Pop", master_style_electronic: "Elektronika/Klub",
    master_style_rock: "Rock", master_style_hip_hop: "Hip-hop", master_style_acoustic: "Akustyczny",
    master_style_amount: "Siła stylu", master_style_amount_hint: "Jak daleko styl może wyjść poza granice presetu: przy 100 % do 3 dB na pasmo, przy 0 % tylko w ich obrębie. Utwór, który już pasuje do krzywej, pozostaje bez zmian. Neutralny tego nie używa.",
  },
  ru: {
    master_style: "Стиль",
    master_style_hint: "Выбирает целевую кривую тонального баланса. «Автоматически» определяет стиль по стилю, промпту или описанию песни. Пресет остаётся характером звучания поверх неё.",
    master_style_automatic: "Автоматически", master_style_neutral: "Нейтральный", master_style_pop: "Поп", master_style_electronic: "Электроника/клуб",
    master_style_rock: "Рок", master_style_hip_hop: "Хип-хоп", master_style_acoustic: "Акустика",
    master_style_amount: "Сила стиля", master_style_amount_hint: "Насколько стиль может выходить за пределы пресета: при 100 % до 3 дБ на полосу, при 0 % только в их рамках. Песня, которая уже соответствует кривой, не меняется. Нейтральный стиль это не использует.",
  },
  uk: {
    master_style: "Стиль",
    master_style_hint: "Обирає цільову криву тонального балансу. «Автоматично» визначає стиль за стилем, промптом або описом пісні. Пресет лишається характером звучання поверх неї.",
    master_style_automatic: "Автоматично", master_style_neutral: "Нейтральний", master_style_pop: "Поп", master_style_electronic: "Електроніка/клуб",
    master_style_rock: "Рок", master_style_hip_hop: "Хіп-хоп", master_style_acoustic: "Акустика",
    master_style_amount: "Сила стилю", master_style_amount_hint: "Наскільки стиль може виходити за межі пресета: при 100 % до 3 дБ на смугу, при 0 % лише в їхніх рамках. Пісня, що вже відповідає кривій, не змінюється. Нейтральний стиль цього не використовує.",
  },
  ja: {
    master_style: "スタイル",
    master_style_hint: "トーンバランスの目標カーブを選びます。「自動」は曲のスタイル、プロンプト、説明文からスタイルを判定します。プリセットはその上の音のキャラクターとして残ります。",
    master_style_automatic: "自動", master_style_neutral: "ニュートラル", master_style_pop: "ポップ", master_style_electronic: "エレクトロニック/クラブ",
    master_style_rock: "ロック", master_style_hip_hop: "ヒップホップ", master_style_acoustic: "アコースティック",
    master_style_amount: "スタイルの強さ", master_style_amount_hint: "スタイルがプリセットの範囲をどこまで超えられるか：100 % で帯域ごとに最大 3 dB、0 % では範囲内のみ。すでにカーブに合っている曲は変わりません。ニュートラルでは使われません。",
  },
  zh: {
    master_style: "风格",
    master_style_hint: "选择音色平衡的目标曲线。“自动”会根据歌曲的风格、提示词或描述识别风格。预设仍是其上的音色特点。",
    master_style_automatic: "自动", master_style_neutral: "中性", master_style_pop: "流行", master_style_electronic: "电子/俱乐部",
    master_style_rock: "摇滚", master_style_hip_hop: "嘻哈", master_style_acoustic: "原声",
    master_style_amount: "风格强度", master_style_amount_hint: "风格可以超出预设范围多远：100 % 时每个频段最多 3 dB，0 % 时只在范围内。已经符合曲线的歌曲保持不变。中性风格不使用它。",
  },
};

for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
