import { I18N } from "../../i18n.js";
import type { Language } from "../../locales";

type Key = "labs_lead_sheet" | "labs_lead_sheet_warning" | "labs_lead_sheet_hint" | "lead_sheet" | "lead_sheet_hint" | "lead_sheet_notice";

const texts: Record<Language, Record<Key, string>> = {
  de: {
    labs_lead_sheet: "Notenblatt mit Gesangsstimme",
    labs_lead_sheet_warning: "Experimentell: Die Noten stammen aus der geplanten Partitur. Der Gesang in der Aufnahme kann davon abweichen.",
    labs_lead_sheet_hint: "Nach dem Speichern findest du „Notenblatt“ in den Details von Songs mit ACE Music v1 Flash, die eine Gesangsstimme haben. Es zeigt Tonhöhen, Tonlängen und Akkorde. Du kannst es drucken und als PDF speichern.",
    lead_sheet: "Notenblatt",
    lead_sheet_hint: "Die geplante Gesangsstimme mit Akkorden. Der Gesang in der Aufnahme kann abweichen. Den Liedtext findest du im Akkordblatt, denn die Partitur sagt nicht, welche Silbe auf welchem Ton liegt.",
    lead_sheet_notice: "Noten aus der KI-Partitur von ACE Music v1 Flash",
  },
  en: {
    labs_lead_sheet: "Sheet music of the vocal line",
    labs_lead_sheet_warning: "Experimental: the notes come from the planned score. The singing in the recording can differ from it.",
    labs_lead_sheet_hint: "After saving, you find “Sheet music” in the details of songs made with ACE Music v1 Flash that have a vocal line. It shows pitches, note lengths and chords. You can print it and save it as a PDF.",
    lead_sheet: "Sheet music",
    lead_sheet_hint: "The planned vocal line with chords. The singing in the recording can differ. The lyrics are in the chord sheet, because the score does not say which syllable belongs to which note.",
    lead_sheet_notice: "Notes from the AI score by ACE Music v1 Flash",
  },
  es: {
    labs_lead_sheet: "Partitura de la voz",
    labs_lead_sheet_warning: "Experimental: las notas proceden de la partitura planificada. El canto de la grabación puede ser distinto.",
    labs_lead_sheet_hint: "Después de guardar, encontrarás «Partitura de la voz» en los detalles de las canciones creadas con ACE Music v1 Flash que tengan voz. Muestra la altura y la duración de las notas y los acordes. Puedes imprimirla y guardarla como PDF.",
    lead_sheet: "Partitura de la voz",
    lead_sheet_hint: "La voz planificada con acordes. El canto de la grabación puede ser distinto. La letra está en la hoja de acordes, porque la partitura no indica qué sílaba corresponde a cada nota.",
    lead_sheet_notice: "Notas de la partitura creada con IA por ACE Music v1 Flash",
  },
  fr: {
    labs_lead_sheet: "Partition de la voix",
    labs_lead_sheet_warning: "Expérimental : les notes viennent de la partition prévue. Le chant de l’enregistrement peut être différent.",
    labs_lead_sheet_hint: "Après l’enregistrement des réglages, « Partition de la voix » apparaît dans les détails des morceaux chantés créés avec ACE Music v1 Flash. Elle montre la hauteur et la durée des notes ainsi que les accords. Vous pouvez l’imprimer et l’enregistrer en PDF.",
    lead_sheet: "Partition de la voix",
    lead_sheet_hint: "La voix prévue avec les accords. Le chant de l’enregistrement peut être différent. Les paroles se trouvent dans la grille d’accords, car la partition n’indique pas quelle syllabe correspond à quelle note.",
    lead_sheet_notice: "Notes issues de la partition créée par IA avec ACE Music v1 Flash",
  },
  it: {
    labs_lead_sheet: "Spartito della voce",
    labs_lead_sheet_warning: "Sperimentale: le note provengono dalla partitura pianificata. Il canto nella registrazione può essere diverso.",
    labs_lead_sheet_hint: "Dopo il salvataggio trovi «Spartito della voce» nei dettagli dei brani cantati creati con ACE Music v1 Flash. Mostra altezza e durata delle note e gli accordi. Puoi stamparlo e salvarlo come PDF.",
    lead_sheet: "Spartito della voce",
    lead_sheet_hint: "La voce pianificata con gli accordi. Il canto nella registrazione può essere diverso. Il testo si trova nel foglio accordi, perché la partitura non indica quale sillaba corrisponde a quale nota.",
    lead_sheet_notice: "Note dalla partitura creata con IA da ACE Music v1 Flash",
  },
  pt: {
    labs_lead_sheet: "Partitura da voz",
    labs_lead_sheet_warning: "Experimental: as notas vêm da partitura planeada. O canto na gravação pode ser diferente.",
    labs_lead_sheet_hint: "Depois de guardar, encontras “Partitura da voz” nos detalhes das músicas cantadas criadas com ACE Music v1 Flash. Mostra a altura e a duração das notas e os acordes. Podes imprimi-la e guardá-la como PDF.",
    lead_sheet: "Partitura da voz",
    lead_sheet_hint: "A voz planeada com acordes. O canto na gravação pode ser diferente. A letra está na folha de acordes, porque a partitura não indica que sílaba pertence a cada nota.",
    lead_sheet_notice: "Notas da partitura criada por IA com ACE Music v1 Flash",
  },
  pl: {
    labs_lead_sheet: "Nuty partii wokalnej",
    labs_lead_sheet_warning: "Funkcja eksperymentalna: nuty pochodzą z zaplanowanej partytury. Śpiew w nagraniu może się od niej różnić.",
    labs_lead_sheet_hint: "Po zapisaniu znajdziesz „Nuty wokalu” w szczegółach utworów ze śpiewem z ACE Music v1 Flash. Pokazują wysokość i długość dźwięków oraz akordy. Możesz je wydrukować i zapisać jako PDF.",
    lead_sheet: "Nuty wokalu",
    lead_sheet_hint: "Zaplanowana partia wokalna z akordami. Śpiew w nagraniu może się różnić. Tekst znajdziesz w arkuszu akordów, bo partytura nie podaje, która sylaba przypada na którą nutę.",
    lead_sheet_notice: "Nuty z partytury AI utworzonej przez ACE Music v1 Flash",
  },
  tr: {
    labs_lead_sheet: "Vokal partisinin notaları",
    labs_lead_sheet_warning: "Deneysel: Notalar planlanan partisyondan gelir. Kayıttaki vokal bundan farklı olabilir.",
    labs_lead_sheet_hint: "Kaydettikten sonra “Vokal notaları” seçeneğini ACE Music v1 Flash ile yapılan vokalli şarkıların ayrıntılarında bulursun. Seslerin yüksekliğini, süresini ve akorları gösterir. Yazdırabilir ve PDF olarak kaydedebilirsin.",
    lead_sheet: "Vokal notaları",
    lead_sheet_hint: "Planlanan vokal partisi ve akorlar. Kayıttaki vokal farklı olabilir. Sözler akor kâğıdındadır, çünkü partisyon hangi hecenin hangi notaya ait olduğunu belirtmez.",
    lead_sheet_notice: "Notalar: ACE Music v1 Flash yapay zekâ partisyonundan",
  },
  ru: {
    labs_lead_sheet: "Ноты вокальной партии",
    labs_lead_sheet_warning: "Экспериментальная функция: ноты взяты из запланированной партитуры. Пение в записи может отличаться.",
    labs_lead_sheet_hint: "После сохранения пункт «Ноты вокала» появится в сведениях о песнях с вокалом, созданных с ACE Music v1 Flash. В нём показаны высота и длительность звуков и аккорды. Ноты можно напечатать и сохранить в PDF.",
    lead_sheet: "Ноты вокала",
    lead_sheet_hint: "Запланированная вокальная партия с аккордами. Пение в записи может отличаться. Текст песни есть в листе с аккордами: партитура не указывает, какой слог приходится на какую ноту.",
    lead_sheet_notice: "Ноты из партитуры, созданной ИИ ACE Music v1 Flash",
  },
  uk: {
    labs_lead_sheet: "Ноти вокальної партії",
    labs_lead_sheet_warning: "Експериментальна функція: ноти взято із запланованої партитури. Спів у записі може відрізнятися.",
    labs_lead_sheet_hint: "Після збереження пункт «Ноти вокалу» з’явиться у відомостях про пісні з вокалом, створені з ACE Music v1 Flash. Він показує висоту й тривалість звуків та акорди. Ноти можна надрукувати й зберегти в PDF.",
    lead_sheet: "Ноти вокалу",
    lead_sheet_hint: "Запланована вокальна партія з акордами. Спів у записі може відрізнятися. Текст пісні є в аркуші з акордами: партитура не вказує, який склад припадає на яку ноту.",
    lead_sheet_notice: "Ноти з партитури, створеної ШІ ACE Music v1 Flash",
  },
  ja: {
    labs_lead_sheet: "ボーカルの楽譜",
    labs_lead_sheet_warning: "実験的機能：音符は計画された楽譜から取られています。録音の歌とは異なる場合があります。",
    labs_lead_sheet_hint: "保存すると、ACE Music v1 Flashで作ったボーカル入りの曲の詳細に「楽譜」が表示されます。音の高さと長さ、コードがわかります。印刷やPDFとしての保存ができます。",
    lead_sheet: "楽譜",
    lead_sheet_hint: "計画されたボーカルとコードです。録音の歌とは異なる場合があります。どの音節がどの音符に当たるかは楽譜に含まれないため、歌詞はコード譜にあります。",
    lead_sheet_notice: "音符：ACE Music v1 FlashのAIスコアより",
  },
  zh: {
    labs_lead_sheet: "人声乐谱",
    labs_lead_sheet_warning: "实验性功能：音符来自规划的乐谱，录音中的演唱可能与其不同。",
    labs_lead_sheet_hint: "保存后，可在用 ACE Music v1 Flash 制作的带人声歌曲详情中找到“人声乐谱”。它显示音高、音长与和弦。你可以打印，也可以保存为 PDF。",
    lead_sheet: "人声乐谱",
    lead_sheet_hint: "规划的人声旋律与和弦。录音中的演唱可能不同。乐谱不说明哪个音节对应哪个音符，因此歌词在和弦谱中。",
    lead_sheet_notice: "音符来自 ACE Music v1 Flash 的 AI 乐谱",
  },
};

for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
