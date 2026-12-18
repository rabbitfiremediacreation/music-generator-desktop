import { I18N } from "./i18n.js";

const promptExampleTranslations: Record<string, readonly [examples: string, replaced: string, restore: string]> = {
  de: ["Beispiele", "Dein eigener Prompt wurde ersetzt.", "Eigenen Prompt wiederherstellen"],
  en: ["Examples", "Your own prompt was replaced.", "Restore your prompt"],
  es: ["Ejemplos", "Se ha reemplazado tu propio prompt.", "Restaurar tu prompt"],
  fr: ["Exemples", "Ton propre prompt a été remplacé.", "Restaurer ton prompt"],
  it: ["Esempi", "Il tuo prompt è stato sostituito.", "Ripristina il tuo prompt"],
  pt: ["Exemplos", "O teu próprio prompt foi substituído.", "Restaurar o teu prompt"],
  tr: ["Örnekler", "Kendi isteminin yerine örnek eklendi.", "Kendi istemini geri getir"],
  pl: ["Przykłady", "Twój własny prompt został zastąpiony.", "Przywróć własny prompt"],
  ru: ["Примеры", "Ваш собственный промпт заменён.", "Вернуть свой промпт"],
  uk: ["Приклади", "Ваш власний промпт замінено.", "Повернути свій промпт"],
  ja: ["例", "入力したプロンプトが置き換えられました。", "自分のプロンプトに戻す"],
  zh: ["示例", "你输入的提示词已被替换。", "恢复自己的提示词"],
};
for (const [language, [examples, replaced, restore]] of Object.entries(promptExampleTranslations)) {
  Object.assign(I18N[language as keyof typeof I18N], { prompt_examples: examples, prompt_replaced: replaced, prompt_restore: restore });
}
