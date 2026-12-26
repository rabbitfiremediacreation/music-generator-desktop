import { I18N } from "./i18n.js";
import type { Language } from "./locales";

/** Shown instead of a file name when several files load at the same time. */
const files: Record<Language, (count: number) => string> = {
  de: count => `${count} Dateien`,
  en: count => `${count} files`,
  es: count => `${count} archivos`,
  fr: count => `${count} fichiers`,
  it: count => `${count} file`,
  pt: count => `${count} ficheiros`,
  tr: count => `${count} dosya`,
  pl: count => `Pliki: ${count}`,
  ru: count => `Файлы: ${count}`,
  uk: count => `Файли: ${count}`,
  ja: count => `${count} 個のファイル`,
  zh: count => `${count} 个文件`,
};
for (const [language, download_files] of Object.entries(files)) Object.assign(I18N[language as Language], { download_files });
