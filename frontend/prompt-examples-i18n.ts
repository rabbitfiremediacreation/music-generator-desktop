import { I18N } from "./i18n.js";

const promptExampleTranslations: Record<string, readonly [examples: string, replaced: string, restore: string]> = {
  de: ["Beispiele", "Deine Eingaben wurden ersetzt.", "Eigene Eingaben wiederherstellen"],
  en: ["Examples", "Your input was replaced.", "Restore your input"],
  es: ["Ejemplos", "Se ha reemplazado tu texto.", "Restaurar tu texto"],
  fr: ["Exemples", "Ta saisie a été remplacée.", "Restaurer ta saisie"],
  it: ["Esempi", "Il tuo testo è stato sostituito.", "Ripristina il tuo testo"],
  pt: ["Exemplos", "O teu texto foi substituído.", "Restaurar o teu texto"],
  tr: ["Örnekler", "Girdiklerin örnekle değiştirildi.", "Girdiklerini geri getir"],
  pl: ["Przykłady", "Twój tekst został zastąpiony.", "Przywróć swój tekst"],
  ru: ["Примеры", "Введённый вами текст заменён.", "Вернуть свой текст"],
  uk: ["Приклади", "Введений вами текст замінено.", "Повернути свій текст"],
  ja: ["例", "入力内容が置き換えられました。", "自分の入力内容に戻す"],
  zh: ["示例", "你输入的内容已被替换。", "恢复自己的内容"],
};
for (const [language, [examples, replaced, restore]] of Object.entries(promptExampleTranslations)) {
  Object.assign(I18N[language as keyof typeof I18N], { prompt_examples: examples, prompt_replaced: replaced, prompt_restore: restore });
}
