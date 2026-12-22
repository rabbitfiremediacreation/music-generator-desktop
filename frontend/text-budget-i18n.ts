import { I18N } from "./i18n.js";
import type { Language } from "./locales";

interface Texts {
  label: string; near: string; over: string; too_long: string;
  free: (left: string, limit: string) => string; excess: (extra: string, limit: string) => string;
  share: (percent: string) => string; share_hint: string;
  tokens_cut: (limit: string) => string; tokens_refused: (limit: string) => string;
}

/** Texts for the room that a model leaves for description, style and lyrics. */
export const textBudgetTexts: Record<Language, Texts> = {
  de: {
    label: "Platz für alle Texte", near: "Fast voll", over: "Zu lang",
    too_long: "Beschreibung, Stil und Songtext sind zusammen zu lang für dieses Modell. Kürze einen der Texte.",
    free: (left, limit) => `Noch ${left} von ${limit} Zeichen frei`, excess: (extra, limit) => `${extra} über der Grenze von ${limit} Zeichen`,
    share: percent => `${percent} % belegt`, share_hint: "Umlaute, Emoji und viele Schriften brauchen mehr Platz als einfache Buchstaben.",
    tokens_cut: limit => `Dieses Modell liest höchstens ${limit} Token aus Beschreibung und Stil. Was darüber hinausgeht, lässt es weg. Die App kann Token noch nicht zählen.`,
    tokens_refused: limit => `Dieses Modell liest höchstens ${limit} Token aus Beschreibung und Stil. Längere Texte lehnt es ab. Die App kann Token noch nicht zählen.`,
  },
  en: {
    label: "Room for all texts", near: "Almost full", over: "Too long",
    too_long: "Description, style and lyrics together are too long for this model. Shorten one of the texts.",
    free: (left, limit) => `${left} of ${limit} characters left`, excess: (extra, limit) => `${extra} over the limit of ${limit} characters`,
    share: percent => `${percent}% used`, share_hint: "Accents, emoji and many scripts need more room than plain letters.",
    tokens_cut: limit => `This model reads at most ${limit} tokens of description and style. It leaves out anything beyond that. The app cannot count tokens yet.`,
    tokens_refused: limit => `This model reads at most ${limit} tokens of description and style. It refuses longer texts. The app cannot count tokens yet.`,
  },
  es: {
    label: "Espacio para todos los textos", near: "Casi lleno", over: "Demasiado largo",
    too_long: "La descripción, el estilo y la letra juntos son demasiado largos para este modelo. Acorta uno de los textos.",
    free: (left, limit) => `Quedan ${left} de ${limit} caracteres`, excess: (extra, limit) => `${extra} por encima del límite de ${limit} caracteres`,
    share: percent => `${percent} % ocupado`, share_hint: "Los acentos, los emojis y muchas escrituras ocupan más espacio que las letras simples.",
    tokens_cut: limit => `Este modelo lee como máximo ${limit} tokens de la descripción y el estilo. Omite todo lo que pase de ahí. La aplicación aún no puede contar tokens.`,
    tokens_refused: limit => `Este modelo lee como máximo ${limit} tokens de la descripción y el estilo. Rechaza los textos más largos. La aplicación aún no puede contar tokens.`,
  },
  fr: {
    label: "Place pour tous les textes", near: "Presque plein", over: "Trop long",
    too_long: "La description, le style et les paroles réunis sont trop longs pour ce modèle. Raccourcis l’un des textes.",
    free: (left, limit) => `Encore ${left} caractères sur ${limit}`, excess: (extra, limit) => `${extra} au-delà de la limite de ${limit} caractères`,
    share: percent => `${percent} % utilisés`, share_hint: "Les accents, les emojis et de nombreuses écritures prennent plus de place que les lettres simples.",
    tokens_cut: limit => `Ce modèle lit au plus ${limit} tokens de la description et du style. Il ignore tout ce qui dépasse. L’application ne sait pas encore compter les tokens.`,
    tokens_refused: limit => `Ce modèle lit au plus ${limit} tokens de la description et du style. Il refuse les textes plus longs. L’application ne sait pas encore compter les tokens.`,
  },
  it: {
    label: "Spazio per tutti i testi", near: "Quasi pieno", over: "Troppo lungo",
    too_long: "Descrizione, stile e testo della canzone insieme sono troppo lunghi per questo modello. Accorcia uno dei testi.",
    free: (left, limit) => `Restano ${left} caratteri su ${limit}`, excess: (extra, limit) => `${extra} oltre il limite di ${limit} caratteri`,
    share: percent => `${percent}% occupato`, share_hint: "Accenti, emoji e molte scritture occupano più spazio delle lettere semplici.",
    tokens_cut: limit => `Questo modello legge al massimo ${limit} token di descrizione e stile. Tralascia tutto ciò che va oltre. L’app non può ancora contare i token.`,
    tokens_refused: limit => `Questo modello legge al massimo ${limit} token di descrizione e stile. Rifiuta i testi più lunghi. L’app non può ancora contare i token.`,
  },
  pt: {
    label: "Espaço para todos os textos", near: "Quase cheio", over: "Demasiado longo",
    too_long: "A descrição, o estilo e a letra juntos são demasiado longos para este modelo. Encurta um dos textos.",
    free: (left, limit) => `Restam ${left} de ${limit} caracteres`, excess: (extra, limit) => `${extra} acima do limite de ${limit} caracteres`,
    share: percent => `${percent}% ocupado`, share_hint: "Acentos, emojis e muitas escritas ocupam mais espaço do que letras simples.",
    tokens_cut: limit => `Este modelo lê no máximo ${limit} tokens da descrição e do estilo. Deixa de fora tudo o que passar disso. A aplicação ainda não consegue contar tokens.`,
    tokens_refused: limit => `Este modelo lê no máximo ${limit} tokens da descrição e do estilo. Recusa textos mais longos. A aplicação ainda não consegue contar tokens.`,
  },
  tr: {
    label: "Tüm metinler için alan", near: "Neredeyse dolu", over: "Çok uzun",
    too_long: "Açıklama, tarz ve şarkı sözleri birlikte bu model için çok uzun. Metinlerden birini kısaltın.",
    free: (left, limit) => `Kalan karakter: ${left} / ${limit}`, excess: (extra, limit) => `${limit} karakterlik sınırı aşan: ${extra}`,
    share: percent => `%${percent} dolu`, share_hint: "Aksanlı harfler, emojiler ve birçok yazı sistemi, sade harflerden daha fazla yer kaplar.",
    tokens_cut: limit => `Bu model açıklama ve tarzdan en fazla ${limit} token okur. Fazlasını dikkate almaz. Uygulama henüz token sayamıyor.`,
    tokens_refused: limit => `Bu model açıklama ve tarzdan en fazla ${limit} token okur. Daha uzun metinleri reddeder. Uygulama henüz token sayamıyor.`,
  },
  pl: {
    label: "Miejsce na wszystkie teksty", near: "Prawie pełne", over: "Za długie",
    too_long: "Opis, styl i tekst piosenki są razem za długie dla tego modelu. Skróć jeden z tekstów.",
    free: (left, limit) => `Wolne znaki: ${left} z ${limit}`, excess: (extra, limit) => `Znaki ponad limit ${limit}: ${extra}`,
    share: percent => `Zajęte: ${percent}%`, share_hint: "Znaki diakrytyczne, emoji i wiele alfabetów zajmują więcej miejsca niż zwykłe litery.",
    tokens_cut: limit => `Limit tego modelu dla opisu i stylu, w tokenach: ${limit}. Wszystko powyżej pomija. Aplikacja nie potrafi jeszcze liczyć tokenów.`,
    tokens_refused: limit => `Limit tego modelu dla opisu i stylu, w tokenach: ${limit}. Dłuższe teksty odrzuca. Aplikacja nie potrafi jeszcze liczyć tokenów.`,
  },
  ru: {
    label: "Место для всех текстов", near: "Почти заполнено", over: "Слишком длинно",
    too_long: "Описание, стиль и текст песни вместе слишком длинные для этой модели. Сократите один из текстов.",
    free: (left, limit) => `Свободно символов: ${left} из ${limit}`, excess: (extra, limit) => `Символов сверх предела ${limit}: ${extra}`,
    share: percent => `Занято: ${percent} %`, share_hint: "Кириллица, эмодзи и многие другие письменности занимают больше места, чем простые латинские буквы.",
    tokens_cut: limit => `Предел этой модели для описания и стиля в токенах: ${limit}. Всё сверх него она пропускает. Приложение пока не умеет считать токены.`,
    tokens_refused: limit => `Предел этой модели для описания и стиля в токенах: ${limit}. Более длинные тексты она отклоняет. Приложение пока не умеет считать токены.`,
  },
  uk: {
    label: "Місце для всіх текстів", near: "Майже заповнено", over: "Задовго",
    too_long: "Опис, стиль і текст пісні разом задовгі для цієї моделі. Скоротіть один із текстів.",
    free: (left, limit) => `Вільно символів: ${left} з ${limit}`, excess: (extra, limit) => `Символів понад межу ${limit}: ${extra}`,
    share: percent => `Зайнято: ${percent} %`, share_hint: "Кирилиця, емодзі та багато інших писемностей займають більше місця, ніж прості латинські літери.",
    tokens_cut: limit => `Межа цієї моделі для опису та стилю в токенах: ${limit}. Усе понад неї вона пропускає. Застосунок поки не вміє рахувати токени.`,
    tokens_refused: limit => `Межа цієї моделі для опису та стилю в токенах: ${limit}. Довші тексти вона відхиляє. Застосунок поки не вміє рахувати токени.`,
  },
  ja: {
    label: "全テキストの合計", near: "残りわずか", over: "長すぎます",
    too_long: "説明、スタイル、歌詞の合計がこのモデルには長すぎます。いずれかを短くしてください。",
    free: (left, limit) => `残り ${left} / ${limit} 文字`, excess: (extra, limit) => `上限 ${limit} 文字を ${extra} 文字超過`,
    share: percent => `${percent}% 使用中`, share_hint: "日本語、絵文字、アクセント付き文字は、半角英字より多くの容量を使います。",
    tokens_cut: limit => `このモデルが説明とスタイルから読み取るのは最大 ${limit} トークンです。超えた部分は使われません。アプリはまだトークンを数えられません。`,
    tokens_refused: limit => `このモデルが説明とスタイルから読み取るのは最大 ${limit} トークンです。それより長いテキストは拒否されます。アプリはまだトークンを数えられません。`,
  },
  zh: {
    label: "所有文本共用的空间", near: "即将用完", over: "过长",
    too_long: "描述、风格和歌词合计对该模型来说过长。请缩短其中一项。",
    free: (left, limit) => `剩余 ${left} / ${limit} 个字符`, excess: (extra, limit) => `超出 ${limit} 个字符的上限 ${extra} 个`,
    share: percent => `已用 ${percent}%`, share_hint: "汉字、表情符号和带重音的字母比普通英文字母占用更多空间。",
    tokens_cut: limit => `该模型最多读取描述和风格中的 ${limit} 个词元，超出部分会被忽略。应用目前还无法统计词元。`,
    tokens_refused: limit => `该模型最多读取描述和风格中的 ${limit} 个词元，更长的文本会被拒绝。应用目前还无法统计词元。`,
  },
};
for (const [language, texts] of Object.entries(textBudgetTexts)) {
  Object.assign(I18N[language as Language], Object.fromEntries(Object.entries(texts).map(([key, text]) => [`text_budget_${key}`, text])));
}
