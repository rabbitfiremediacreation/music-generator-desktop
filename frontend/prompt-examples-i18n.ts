import { I18N } from "./i18n.js";

const promptExampleTranslations: Record<string, readonly [examples: string, restore: string]> = {
  de: ["Beispiele", "Eigene Eingaben wiederherstellen"],
  en: ["Examples", "Restore your input"],
  es: ["Ejemplos", "Restaurar tu texto"],
  fr: ["Exemples", "Restaurer ta saisie"],
  it: ["Esempi", "Ripristina il tuo testo"],
  pt: ["Exemplos", "Restaurar o teu texto"],
  tr: ["Örnekler", "Girdiklerini geri getir"],
  pl: ["Przykłady", "Przywróć swój tekst"],
  ru: ["Примеры", "Вернуть свой текст"],
  uk: ["Приклади", "Повернути свій текст"],
  ja: ["例", "自分の入力内容に戻す"],
  zh: ["示例", "恢复自己的内容"],
};
for (const [language, [examples, restore]] of Object.entries(promptExampleTranslations)) {
  Object.assign(I18N[language as keyof typeof I18N], { prompt_examples: examples, prompt_restore: restore });
}
