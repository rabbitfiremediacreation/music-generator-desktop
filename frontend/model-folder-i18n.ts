import { I18N } from "./i18n.js";
import type { Language } from "./locales";

/** Settings hint for switching the model folder without moving installed models. */
export const modelFolderHints: Record<Language, string> = {
  de: "Vorhandene Modelle bleiben im bisherigen Ordner. Fehlende Modelle kannst du danach unter Einstellungen → Modelle laden.",
  en: "Installed models stay in the previous folder. Download missing models afterwards under Settings → Models.",
  es: "Los modelos instalados permanecen en la carpeta anterior. Después, descarga los modelos que falten en Ajustes → Modelos.",
  fr: "Les modèles installés restent dans l’ancien dossier. Téléchargez ensuite les modèles manquants dans Réglages → Modèles.",
  it: "I modelli installati restano nella cartella precedente. Scarica poi i modelli mancanti in Impostazioni → Modelli.",
  pt: "Os modelos instalados permanecem na pasta anterior. Depois, transfira os modelos em falta em Definições → Modelos.",
  tr: "Yüklü modeller önceki klasörde kalır. Eksik modelleri ardından Ayarlar → Modeller bölümünden indirin.",
  pl: "Zainstalowane modele pozostają w poprzednim folderze. Brakujące modele pobierzesz potem w Ustawienia → Modele.",
  ru: "Установленные модели остаются в прежней папке. Недостающие модели затем можно загрузить в разделе Настройки → Модели.",
  uk: "Встановлені моделі залишаються в попередній теці. Відсутні моделі потім можна завантажити в розділі Налаштування → Моделі.",
  ja: "インストール済みのモデルは以前のフォルダーに残ります。不足しているモデルは、その後「設定 → モデル」でダウンロードしてください。",
  zh: "已安装的模型会保留在原文件夹中。之后可在“设置 → 模型”中下载缺少的模型。",
};

for (const [language, hint] of Object.entries(modelFolderHints)) {
  Object.assign(I18N[language as Language], { settings_models_folder_hint: hint });
}
