import { I18N } from "./i18n.js";
import type { Language } from "./locales";

interface Messages {
  model_verify: string;
  model_verify_hint: string;
  model_verify_damaged: (file: string) => string;
  model_verify_missing: (file: string) => string;
}

const translations: Record<Language, Messages> = {
  de: {
    model_verify: "Prüfen",
    model_verify_hint: "Einige installierte Modelle fehlen hier, weil ihre Dateien noch geprüft werden müssen.",
    model_verify_damaged: file => `Die Datei „${file}“ ist beschädigt. Ersetze sie durch eine unbeschädigte Kopie oder lösche das Modell und lade es neu.`,
    model_verify_missing: file => `Die Datei „${file}“ fehlt im Modellordner. Lege sie dort ab oder lade das Modell neu.`,
  },
  en: {
    model_verify: "Verify",
    model_verify_hint: "Some installed models are missing here because their files still need to be verified.",
    model_verify_damaged: file => `The file “${file}” is damaged. Replace it with an intact copy, or delete the model and download it again.`,
    model_verify_missing: file => `The file “${file}” is missing from the model folder. Put it there or download the model again.`,
  },
  es: {
    model_verify: "Verificar",
    model_verify_hint: "Faltan aquí algunos modelos instalados porque aún hay que verificar sus archivos.",
    model_verify_damaged: file => `El archivo «${file}» está dañado. Sustitúyelo por una copia intacta o elimina el modelo y vuelve a descargarlo.`,
    model_verify_missing: file => `Falta el archivo «${file}» en la carpeta de modelos. Colócalo allí o vuelve a descargar el modelo.`,
  },
  fr: {
    model_verify: "Vérifier",
    model_verify_hint: "Certains modèles installés n’apparaissent pas ici, car leurs fichiers doivent encore être vérifiés.",
    model_verify_damaged: file => `Le fichier « ${file} » est endommagé. Remplacez-le par une copie intacte, ou supprimez le modèle et téléchargez-le à nouveau.`,
    model_verify_missing: file => `Le fichier « ${file} » est absent du dossier des modèles. Placez-le dans ce dossier ou téléchargez à nouveau le modèle.`,
  },
  it: {
    model_verify: "Verifica",
    model_verify_hint: "Alcuni modelli installati non compaiono qui perché i loro file devono ancora essere verificati.",
    model_verify_damaged: file => `Il file «${file}» è danneggiato. Sostituiscilo con una copia integra oppure elimina il modello e scaricalo di nuovo.`,
    model_verify_missing: file => `Il file «${file}» non è presente nella cartella dei modelli. Inseriscilo lì oppure scarica di nuovo il modello.`,
  },
  pt: {
    model_verify: "Verificar",
    model_verify_hint: "Alguns modelos instalados não aparecem aqui porque seus arquivos ainda precisam ser verificados.",
    model_verify_damaged: file => `O arquivo “${file}” está danificado. Substitua-o por uma cópia íntegra ou exclua o modelo e baixe-o novamente.`,
    model_verify_missing: file => `O arquivo “${file}” não está na pasta de modelos. Coloque-o lá ou baixe o modelo novamente.`,
  },
  tr: {
    model_verify: "Doğrula",
    model_verify_hint: "Bazı yüklü modeller, dosyalarının henüz doğrulanması gerektiği için burada görünmüyor.",
    model_verify_damaged: file => `“${file}” dosyası hasarlı. Dosyayı sağlam bir kopyayla değiştirin veya modeli silip yeniden indirin.`,
    model_verify_missing: file => `“${file}” dosyası model klasöründe yok. Dosyayı oraya koyun veya modeli yeniden indirin.`,
  },
  pl: {
    model_verify: "Sprawdź",
    model_verify_hint: "Brakuje tu niektórych zainstalowanych modeli, ponieważ ich pliki wymagają jeszcze sprawdzenia.",
    model_verify_damaged: file => `Plik „${file}” jest uszkodzony. Zastąp go nieuszkodzoną kopią albo usuń model i pobierz go ponownie.`,
    model_verify_missing: file => `W folderze modeli brakuje pliku „${file}”. Umieść go tam lub pobierz model ponownie.`,
  },
  ru: {
    model_verify: "Проверить",
    model_verify_hint: "Некоторых установленных моделей здесь нет, потому что их файлы ещё нужно проверить.",
    model_verify_damaged: file => `Файл «${file}» повреждён. Замените его исправной копией или удалите модель и скачайте её заново.`,
    model_verify_missing: file => `Файла «${file}» нет в папке моделей. Поместите его туда или скачайте модель заново.`,
  },
  uk: {
    model_verify: "Перевірити",
    model_verify_hint: "Деяких установлених моделей тут немає, бо їхні файли ще потрібно перевірити.",
    model_verify_damaged: file => `Файл «${file}» пошкоджено. Замініть його справною копією або видаліть модель і завантажте її знову.`,
    model_verify_missing: file => `Файлу «${file}» немає в папці моделей. Помістіть його туди або завантажте модель знову.`,
  },
  ja: {
    model_verify: "検証",
    model_verify_hint: "一部のインストール済みモデルは、ファイルの検証がまだ必要なため、ここに表示されていません。",
    model_verify_damaged: file => `ファイル「${file}」が破損しています。正常なコピーに置き換えるか、モデルを削除してもう一度ダウンロードしてください。`,
    model_verify_missing: file => `ファイル「${file}」がモデルフォルダーにありません。フォルダーに置くか、モデルをもう一度ダウンロードしてください。`,
  },
  zh: {
    model_verify: "验证",
    model_verify_hint: "部分已安装的模型未在此处显示，因为其文件仍需验证。",
    model_verify_damaged: file => `文件“${file}”已损坏。请换成完好的副本，或删除该模型后重新下载。`,
    model_verify_missing: file => `模型文件夹中缺少文件“${file}”。请将其放入该文件夹，或重新下载该模型。`,
  },
};

for (const [language, messages] of Object.entries(translations)) Object.assign(I18N[language as Language], messages);
