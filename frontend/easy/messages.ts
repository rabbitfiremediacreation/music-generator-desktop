import { I18N } from "../i18n.js";
import type { Language } from "../locales";

const keys = [
  "ui_mode", "easy_new_song", "easy_songs", "easy_no_songs", "easy_model",
  "easy_prompt_hint", "easy_style_hint", "easy_vocals", "easy_lyrics", "easy_lyrics_hint",
  "easy_lyrics_required", "easy_lyrics_needed_hint", "easy_instrumental_only",
  "easy_download_hint", "easy_verify_hint", "easy_step_engine", "easy_step_model",
] as const;

export const easyMessages: Record<Language, readonly string[]> = {
  de: ["Ansicht", "Neuer Song", "Deine Songs", "Noch keine Songs. Beschreibe links deinen ersten.", "Modell",
    "Worum geht es, und wie soll es klingen?", "Genre, Instrumente, Stimmung. Durch Kommas trennen.", "Gesang", "Songtext (optional)", "Leer lassen, dann schreibt das Modell den Text selbst.",
    "Songtext", "Dieses Modell braucht für Gesang einen eigenen Text.", "Dieses Modell erzeugt nur Instrumentalmusik.",
    "Einmal herunterladen, danach kann es losgehen. Alles Nötige wird automatisch eingerichtet.", "Die Dateien liegen schon auf diesem Computer und werden nur noch geprüft.", "Schritt 1 von 2: Engine", "Modell wird eingerichtet"],
  en: ["View", "New song", "Your songs", "No songs yet. Describe your first one in the form.", "Model",
    "What is it about, and how should it sound?", "Genre, instruments, mood. Separate with commas.", "Vocals", "Lyrics (optional)", "Leave empty and the model writes the lyrics.",
    "Lyrics", "This model needs your own lyrics for vocals.", "This model only makes instrumental music.",
    "Download once, then you can start. Everything needed is set up automatically.", "The files are already on this computer and only need to be verified.", "Step 1 of 2: engine", "Setting up the model"],
  es: ["Vista", "Nueva canción", "Tus canciones", "Aún no hay canciones. Describe la primera en el formulario.", "Modelo",
    "¿De qué trata y cómo debe sonar?", "Género, instrumentos, ambiente. Separa con comas.", "Voz", "Letra (opcional)", "Déjalo vacío y el modelo escribirá la letra.",
    "Letra", "Este modelo necesita una letra propia para la voz.", "Este modelo solo crea música instrumental.",
    "Descarga una vez y podrás empezar. Todo lo necesario se configura automáticamente.", "Los archivos ya están en este ordenador y solo falta verificarlos.", "Paso 1 de 2: motor", "Configurando el modelo"],
  fr: ["Affichage", "Nouvelle chanson", "Tes chansons", "Pas encore de chanson. Décris la première dans le formulaire.", "Modèle",
    "De quoi parle-t-elle et comment doit-elle sonner ?", "Genre, instruments, ambiance. Séparer par des virgules.", "Chant", "Paroles (facultatif)", "Laisse vide et le modèle écrira les paroles.",
    "Paroles", "Ce modèle a besoin de tes propres paroles pour le chant.", "Ce modèle ne crée que de la musique instrumentale.",
    "Un seul téléchargement, puis tu peux commencer. Tout le nécessaire est installé automatiquement.", "Les fichiers sont déjà sur cet ordinateur et doivent seulement être vérifiés.", "Étape 1 sur 2 : moteur", "Configuration du modèle"],
  it: ["Vista", "Nuovo brano", "I tuoi brani", "Ancora nessun brano. Descrivi il primo nel modulo.", "Modello",
    "Di cosa parla e come deve suonare?", "Genere, strumenti, atmosfera. Separa con virgole.", "Voce", "Testo (facoltativo)", "Lascia vuoto e il modello scriverà il testo.",
    "Testo", "Questo modello richiede un testo tuo per la voce.", "Questo modello crea solo musica strumentale.",
    "Scarica una volta e puoi iniziare. Tutto il necessario viene configurato automaticamente.", "I file sono già su questo computer e vanno solo verificati.", "Passo 1 di 2: motore", "Configurazione del modello"],
  pt: ["Vista", "Nova música", "As tuas músicas", "Ainda não há músicas. Descreve a primeira no formulário.", "Modelo",
    "De que trata e como deve soar?", "Género, instrumentos, ambiente. Separa com vírgulas.", "Voz", "Letra (opcional)", "Deixa vazio e o modelo escreve a letra.",
    "Letra", "Este modelo precisa de uma letra tua para a voz.", "Este modelo só cria música instrumental.",
    "Transfere uma vez e podes começar. Tudo o que é necessário é configurado automaticamente.", "Os ficheiros já estão neste computador e só falta verificá-los.", "Passo 1 de 2: motor", "A configurar o modelo"],
  tr: ["Görünüm", "Yeni şarkı", "Şarkıların", "Henüz şarkı yok. İlkini formda tarif et.", "Model",
    "Konusu ne ve nasıl duyulmalı?", "Tür, enstrümanlar, hava. Virgülle ayır.", "Vokal", "Şarkı sözü (isteğe bağlı)", "Boş bırakırsan sözleri model yazar.",
    "Şarkı sözü", "Bu model vokal için kendi sözlerini ister.", "Bu model yalnızca enstrümantal müzik üretir.",
    "Bir kez indir, sonra başlayabilirsin. Gereken her şey otomatik kurulur.", "Dosyalar zaten bu bilgisayarda, yalnızca doğrulanmaları gerekiyor.", "Adım 1/2: motor", "Model hazırlanıyor"],
  pl: ["Widok", "Nowy utwór", "Twoje utwory", "Nie ma jeszcze utworów. Opisz pierwszy w formularzu.", "Model",
    "O czym ma być i jak ma brzmieć?", "Gatunek, instrumenty, nastrój. Oddziel przecinkami.", "Wokal", "Tekst (opcjonalnie)", "Zostaw puste, a model sam napisze tekst.",
    "Tekst", "Ten model potrzebuje własnego tekstu do wokalu.", "Ten model tworzy tylko muzykę instrumentalną.",
    "Pobierz raz i możesz zaczynać. Wszystko, co potrzebne, skonfiguruje się automatycznie.", "Pliki są już na tym komputerze i wymagają tylko sprawdzenia.", "Krok 1 z 2: silnik", "Konfigurowanie modelu"],
  ru: ["Вид", "Новая песня", "Ваши песни", "Песен пока нет. Опишите первую в форме.", "Модель",
    "О чём песня и как она должна звучать?", "Жанр, инструменты, настроение. Через запятую.", "Вокал", "Текст песни (необязательно)", "Оставьте пустым, и модель напишет текст сама.",
    "Текст песни", "Для вокала этой модели нужен ваш текст.", "Эта модель создаёт только инструментальную музыку.",
    "Загрузите один раз и можно начинать. Всё необходимое настроится автоматически.", "Файлы уже есть на этом компьютере, их осталось проверить.", "Шаг 1 из 2: движок", "Настройка модели"],
  uk: ["Вигляд", "Нова пісня", "Ваші пісні", "Пісень ще немає. Опишіть першу у формі.", "Модель",
    "Про що пісня і як вона має звучати?", "Жанр, інструменти, настрій. Через кому.", "Вокал", "Текст пісні (необов’язково)", "Залиште порожнім, і модель сама напише текст.",
    "Текст пісні", "Для вокалу цій моделі потрібен ваш текст.", "Ця модель створює лише інструментальну музику.",
    "Завантажте один раз і можна починати. Усе потрібне налаштується автоматично.", "Файли вже є на цьому комп’ютері, їх залишилося перевірити.", "Крок 1 з 2: рушій", "Налаштування моделі"],
  ja: ["表示", "新しい曲", "あなたの曲", "まだ曲がありません。フォームで最初の曲を説明してください。", "モデル",
    "どんな内容で、どんな響きにしますか？", "ジャンル、楽器、雰囲気。カンマで区切ります。", "ボーカル", "歌詞（任意）", "空欄にすると、モデルが歌詞を書きます。",
    "歌詞", "このモデルのボーカルには自作の歌詞が必要です。", "このモデルはインストゥルメンタルのみを生成します。",
    "一度ダウンロードすれば始められます。必要なものは自動で設定されます。", "ファイルはすでにこのコンピューターにあり、確認するだけです。", "ステップ 1/2：エンジン", "モデルを設定中"],
  zh: ["视图", "新歌曲", "你的歌曲", "还没有歌曲。请在表单中描述第一首。", "模型",
    "歌曲讲什么，听起来应该怎样？", "流派、乐器、氛围。用逗号分隔。", "人声", "歌词（可选）", "留空则由模型自动写歌词。",
    "歌词", "此模型的人声需要你自己的歌词。", "此模型仅生成器乐。",
    "只需下载一次即可开始。所需内容会自动设置。", "文件已在此电脑上，只需校验。", "第 1 步，共 2 步：引擎", "正在设置模型"],
};

for (const [language, texts] of Object.entries(easyMessages)) {
  Object.assign(I18N[language as Language], Object.fromEntries(keys.map((key, index) => [key, texts[index]])));
}
