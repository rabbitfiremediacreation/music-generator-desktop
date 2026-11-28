import { I18N } from "./i18n.js";
import type { Language } from "./locales";

interface ModelsFolderMessages {
  models_folder_open: string;
  models_folder_title: string;
  models_folder_files: (files: number, size: string) => string;
  models_folder_none: string;
  models_folder_existing: (files: number) => string;
  models_folder_copy: (free: string) => string;
  models_folder_space: string;
  models_folder_move: string;
  models_folder_moving: string;
  models_folder_unchanged: string;
}

const translations: Record<Language, ModelsFolderMessages> = {
  de: {
    models_folder_open: "Modelle verschieben …", models_folder_title: "Modelle verschieben",
    models_folder_files: (files, size) => `Im aktuellen Ordner liegen ${files} Modelldateien (${size}).`,
    models_folder_none: "Im aktuellen Ordner liegen keine Modelldateien zum Verschieben.",
    models_folder_existing: files => `${files} Dateien gibt es im neuen Ordner schon. Sie werden nicht überschrieben.`,
    models_folder_copy: free => `Der neue Ordner liegt auf einem anderen Laufwerk. Die Dateien werden kopiert. Dort frei: ${free}.`,
    models_folder_space: "Dort ist nicht genug Platz frei, um die Modelle zu verschieben.",
    models_folder_move: "Verschieben",
    models_folder_moving: "Modelle werden verschoben …", models_folder_unchanged: "Das ist bereits der Modellordner.",
  },
  en: {
    models_folder_open: "Move models…", models_folder_title: "Move models",
    models_folder_files: (files, size) => `The current folder holds ${files} model files (${size}).`,
    models_folder_none: "The current folder holds no model files to move.",
    models_folder_existing: files => `${files} files already exist in the new folder. They will not be overwritten.`,
    models_folder_copy: free => `The new folder is on another drive, so the files will be copied. Free there: ${free}.`,
    models_folder_space: "There is not enough free space there to move the models.",
    models_folder_move: "Move",
    models_folder_moving: "Moving models…", models_folder_unchanged: "This is already the models folder.",
  },
  es: {
    models_folder_open: "Mover modelos…", models_folder_title: "Mover modelos",
    models_folder_files: (files, size) => `La carpeta actual contiene ${files} archivos de modelo (${size}).`,
    models_folder_none: "La carpeta actual no contiene archivos de modelo para mover.",
    models_folder_existing: files => `${files} archivos ya existen en la carpeta nueva. No se sobrescribirán.`,
    models_folder_copy: free => `La carpeta nueva está en otra unidad, así que los archivos se copiarán. Espacio libre allí: ${free}.`,
    models_folder_space: "No hay espacio libre suficiente allí para mover los modelos.",
    models_folder_move: "Mover",
    models_folder_moving: "Moviendo modelos…", models_folder_unchanged: "Esta ya es la carpeta de modelos.",
  },
  fr: {
    models_folder_open: "Déplacer les modèles…", models_folder_title: "Déplacer les modèles",
    models_folder_files: (files, size) => `Le dossier actuel contient ${files} fichiers de modèle (${size}).`,
    models_folder_none: "Le dossier actuel ne contient aucun fichier de modèle à déplacer.",
    models_folder_existing: files => `${files} fichiers existent déjà dans le nouveau dossier. Ils ne seront pas écrasés.`,
    models_folder_copy: free => `Le nouveau dossier se trouve sur un autre disque, les fichiers seront donc copiés. Espace libre : ${free}.`,
    models_folder_space: "L’espace libre y est insuffisant pour déplacer les modèles.",
    models_folder_move: "Déplacer",
    models_folder_moving: "Déplacement des modèles…", models_folder_unchanged: "C’est déjà le dossier des modèles.",
  },
  it: {
    models_folder_open: "Sposta i modelli…", models_folder_title: "Sposta i modelli",
    models_folder_files: (files, size) => `La cartella attuale contiene ${files} file di modello (${size}).`,
    models_folder_none: "La cartella attuale non contiene file di modello da spostare.",
    models_folder_existing: files => `${files} file esistono già nella nuova cartella. Non verranno sovrascritti.`,
    models_folder_copy: free => `La nuova cartella si trova su un’altra unità, quindi i file verranno copiati. Spazio libero: ${free}.`,
    models_folder_space: "Lì non c’è abbastanza spazio libero per spostare i modelli.",
    models_folder_move: "Sposta",
    models_folder_moving: "Spostamento dei modelli…", models_folder_unchanged: "Questa è già la cartella dei modelli.",
  },
  pt: {
    models_folder_open: "Mover modelos…", models_folder_title: "Mover modelos",
    models_folder_files: (files, size) => `A pasta atual contém ${files} ficheiros de modelo (${size}).`,
    models_folder_none: "A pasta atual não contém ficheiros de modelo para mover.",
    models_folder_existing: files => `${files} ficheiros já existem na nova pasta. Não serão substituídos.`,
    models_folder_copy: free => `A nova pasta está noutra unidade, por isso os ficheiros serão copiados. Espaço livre: ${free}.`,
    models_folder_space: "Não há espaço livre suficiente lá para mover os modelos.",
    models_folder_move: "Mover",
    models_folder_moving: "A mover modelos…", models_folder_unchanged: "Esta já é a pasta de modelos.",
  },
  tr: {
    models_folder_open: "Modelleri taşı…", models_folder_title: "Modelleri taşı",
    models_folder_files: (files, size) => `Geçerli klasörde ${files} model dosyası var (${size}).`,
    models_folder_none: "Geçerli klasörde taşınacak model dosyası yok.",
    models_folder_existing: files => `${files} dosya yeni klasörde zaten var. Üzerlerine yazılmayacak.`,
    models_folder_copy: free => `Yeni klasör başka bir sürücüde, bu yüzden dosyalar kopyalanacak. Oradaki boş alan: ${free}.`,
    models_folder_space: "Modelleri taşımak için orada yeterli boş alan yok.",
    models_folder_move: "Taşı",
    models_folder_moving: "Modeller taşınıyor…", models_folder_unchanged: "Bu zaten model klasörü.",
  },
  pl: {
    models_folder_open: "Przenieś modele…", models_folder_title: "Przenieś modele",
    models_folder_files: (files, size) => `Bieżący folder zawiera ${files} plików modeli (${size}).`,
    models_folder_none: "Bieżący folder nie zawiera plików modeli do przeniesienia.",
    models_folder_existing: files => `${files} plików już istnieje w nowym folderze. Nie zostaną nadpisane.`,
    models_folder_copy: free => `Nowy folder jest na innym dysku, więc pliki zostaną skopiowane. Wolne miejsce: ${free}.`,
    models_folder_space: "Brakuje tam wolnego miejsca, aby przenieść modele.",
    models_folder_move: "Przenieś",
    models_folder_moving: "Przenoszenie modeli…", models_folder_unchanged: "To już jest folder modeli.",
  },
  ru: {
    models_folder_open: "Перенести модели…", models_folder_title: "Перенести модели",
    models_folder_files: (files, size) => `В текущей папке ${files} файлов моделей (${size}).`,
    models_folder_none: "В текущей папке нет файлов моделей для переноса.",
    models_folder_existing: files => `${files} файлов уже есть в новой папке. Они не будут перезаписаны.`,
    models_folder_copy: free => `Новая папка находится на другом диске, поэтому файлы будут скопированы. Свободно: ${free}.`,
    models_folder_space: "Там недостаточно свободного места для переноса моделей.",
    models_folder_move: "Перенести",
    models_folder_moving: "Перенос моделей…", models_folder_unchanged: "Это уже папка моделей.",
  },
  uk: {
    models_folder_open: "Перенести моделі…", models_folder_title: "Перенести моделі",
    models_folder_files: (files, size) => `У поточній папці ${files} файлів моделей (${size}).`,
    models_folder_none: "У поточній папці немає файлів моделей для перенесення.",
    models_folder_existing: files => `${files} файлів уже є в новій папці. Їх не буде перезаписано.`,
    models_folder_copy: free => `Нова папка розташована на іншому диску, тому файли буде скопійовано. Вільно: ${free}.`,
    models_folder_space: "Там недостатньо вільного місця для перенесення моделей.",
    models_folder_move: "Перенести",
    models_folder_moving: "Перенесення моделей…", models_folder_unchanged: "Це вже папка моделей.",
  },
  ja: {
    models_folder_open: "モデルを移動…", models_folder_title: "モデルを移動",
    models_folder_files: (files, size) => `現在のフォルダーには ${files} 個のモデルファイルがあります（${size}）。`,
    models_folder_none: "現在のフォルダーには移動するモデルファイルがありません。",
    models_folder_existing: files => `${files} 個のファイルは新しいフォルダーに既にあります。上書きはされません。`,
    models_folder_copy: free => `新しいフォルダーは別のドライブにあるため、ファイルはコピーされます。空き容量：${free}。`,
    models_folder_space: "モデルを移動するための空き容量が足りません。",
    models_folder_move: "移動",
    models_folder_moving: "モデルを移動しています…", models_folder_unchanged: "これは既にモデルフォルダーです。",
  },
  zh: {
    models_folder_open: "移动模型…", models_folder_title: "移动模型",
    models_folder_files: (files, size) => `当前文件夹中有 ${files} 个模型文件（${size}）。`,
    models_folder_none: "当前文件夹中没有可移动的模型文件。",
    models_folder_existing: files => `新文件夹中已有 ${files} 个文件，不会被覆盖。`,
    models_folder_copy: free => `新文件夹位于另一个驱动器上，因此文件将被复制。可用空间：${free}。`,
    models_folder_space: "那里的可用空间不足以移动模型。",
    models_folder_move: "移动",
    models_folder_moving: "正在移动模型…", models_folder_unchanged: "这已经是模型文件夹。",
  },
};
for (const [language, messages] of Object.entries(translations)) Object.assign(I18N[language as Language], messages);
