import { I18N } from "./i18n.js";
import type { Language } from "./locales";

Object.assign(I18N.de, { picker_no_ready_models: "Keine einsatzbereiten Modelle" });
Object.assign(I18N.en, { picker_no_ready_models: "No ready-to-use models" });

export const xlMemoryHints: Record<Language, string> = {
  de: "XL braucht mehr Speicher oder eine schnellere Grafikkarte und wird für diesen Computer nicht empfohlen.",
  en: "XL needs more memory or a faster graphics card and is not recommended for this computer.",
  es: "XL necesita más memoria o una tarjeta gráfica más rápida y no se recomienda para este equipo.",
  fr: "XL nécessite plus de mémoire ou une carte graphique plus rapide et n’est pas recommandé pour cet ordinateur.",
  it: "XL richiede più memoria o una scheda grafica più veloce e non è consigliato per questo computer.",
  pt: "XL precisa de mais memória ou de uma placa gráfica mais rápida e não é recomendado para este computador.",
  tr: "XL daha fazla bellek veya daha hızlı bir ekran kartı gerektirir ve bu bilgisayar için önerilmez.",
  pl: "XL wymaga więcej pamięci lub szybszej karty graficznej i nie jest zalecany dla tego komputera.",
  ru: "XL требует больше памяти или более быстрой видеокарты и не рекомендуется для этого компьютера.",
  uk: "XL потребує більше пам’яті або швидшої відеокарти й не рекомендовано для цього комп’ютера.",
  ja: "XLにはより多くのメモリまたはより高速なグラフィックカードが必要なため、このコンピューターには推奨されません。",
  zh: "XL 需要更多内存或更快的显卡，不建议在这台电脑上使用。",
};
export const integratedGpuHints: Record<Language, string> = {
  de: "Integrierte Grafik hat keinen eigenen Speicher und nutzt den Arbeitsspeicher mit. Sie rechnet deutlich langsamer als eine Grafikkarte. Beginne mit Standard, dem 0.6B-Sprachmodell und einem kurzen Song.",
  en: "Integrated graphics has no memory of its own and shares the system RAM. It is much slower than a graphics card. Start with Standard, the 0.6B language model and a short song.",
  es: "Los gráficos integrados no tienen memoria propia y comparten la RAM del sistema. Son mucho más lentos que una tarjeta gráfica. Empieza con Standard, el modelo de lenguaje 0.6B y una canción corta.",
  fr: "Un circuit graphique intégré n’a pas de mémoire propre et partage la RAM du système. Il est beaucoup plus lent qu’une carte graphique. Commencez avec Standard, le modèle de langage 0.6B et un morceau court.",
  it: "La grafica integrata non ha memoria propria e condivide la RAM di sistema. È molto più lenta di una scheda grafica. Inizia con Standard, il modello linguistico 0.6B e un brano breve.",
  pt: "Os gráficos integrados não têm memória própria e partilham a RAM do sistema. São muito mais lentos do que uma placa gráfica. Começa com Standard, o modelo de linguagem 0.6B e uma música curta.",
  tr: "Tümleşik grafik biriminin kendi belleği yoktur ve sistem RAM’ini paylaşır. Bir ekran kartından çok daha yavaştır. Standard, 0.6B dil modeli ve kısa bir şarkıyla başlayın.",
  pl: "Zintegrowana grafika nie ma własnej pamięci i korzysta z pamięci RAM komputera. Jest znacznie wolniejsza od karty graficznej. Zacznij od Standard, modelu językowego 0.6B i krótkiego utworu.",
  ru: "Встроенная графика не имеет собственной памяти и использует оперативную память компьютера. Она намного медленнее видеокарты. Начните со Standard, языковой модели 0.6B и короткой песни.",
  uk: "Вбудована графіка не має власної пам’яті й використовує оперативну пам’ять комп’ютера. Вона значно повільніша за відеокарту. Почніть зі Standard, мовної моделі 0.6B і короткої пісні.",
  ja: "内蔵グラフィックスは専用メモリを持たず、システムのRAMを共有します。グラフィックカードよりかなり低速です。まずStandard、0.6B言語モデル、短い曲から始めてください。",
  zh: "集成显卡没有独立显存，与系统共用内存，速度明显慢于独立显卡。建议先使用 Standard、0.6B 语言模型和较短的歌曲。",
};
for (const language of Object.keys(xlMemoryHints) as Language[]) {
  Object.assign(I18N[language], { creator_xl_ram_hint: xlMemoryHints[language], integrated_gpu_hint: integratedGpuHints[language] });
}

const keys = ["title", "choose", "provider", "compatible", "planned", "installed", "missing", "verify", "memory", "download", "low_ram", "dependencies", "use", "download_use", "verify_use", "steps", "selected", "select_first", "memory_hint", "sampling_hint"] as const;
export const modelTranslations: Record<string, readonly string[]> = {
  de: ["Modelle", "Modelle wählen", "Anbieter", "Nur Modelle im RAM-Budget", "Geplant", "Geprüft vorhanden", "Download nötig", "Prüfung nötig", "Geschätzter RAM-Bedarf", "Download", "RAM-Budget überschritten", "Basisdateien", "Auswahl verwenden", "Herunterladen und verwenden", "Prüfen und verwenden", "Empfohlene Iterationen übernehmen", "Auswahl gespeichert", "Bitte diese Auswahl zuerst verwenden.", "Schätzung inklusive Modellgewichten, Basisdateien und Reserve. Lange Songs und GPU-Speicher können zusätzliche Grenzen setzen.", "Modellwechsel ändern keine Sampling-Werte. Die Empfehlung wird nur per Klick ins Formular übernommen."],
  en: ["Models", "Choose models", "Provider", "Only models within RAM budget", "Planned", "Verified locally", "Download needed", "Verification needed", "Estimated RAM", "Download", "RAM budget exceeded", "Base files", "Use selection", "Download and use", "Verify and use", "Apply recommended steps", "Selection saved", "Use this selection first.", "Estimate includes model weights, base files and headroom. Long songs and GPU memory can impose additional limits.", "Switching models keeps sampling values. Recommendations only update the form when clicked."],
  es: ["Modelos", "Elegir modelos", "Proveedor", "Solo modelos dentro del presupuesto de RAM", "Previsto", "Verificado localmente", "Descarga necesaria", "Verificación necesaria", "RAM estimada", "Descarga", "Presupuesto de RAM superado", "Archivos base", "Usar selección", "Descargar y usar", "Verificar y usar", "Aplicar iteraciones recomendadas", "Selección guardada", "Usa primero esta selección.", "La estimación incluye los modelos, los archivos base y un margen. Las canciones largas y la memoria gráfica pueden imponer otros límites.", "Cambiar de modelo conserva los valores de muestreo. Las recomendaciones solo cambian el formulario al pulsarlas."],
  fr: ["Modèles", "Choisir les modèles", "Fournisseur", "Modèles respectant le budget RAM", "Prévu", "Vérifié localement", "Téléchargement requis", "Vérification requise", "RAM estimée", "Téléchargement", "Budget RAM dépassé", "Fichiers de base", "Utiliser la sélection", "Télécharger et utiliser", "Vérifier et utiliser", "Appliquer les itérations recommandées", "Sélection enregistrée", "Utilisez d’abord cette sélection.", "Estimation comprenant les modèles, les fichiers de base et une réserve. Les morceaux longs et la mémoire graphique peuvent imposer d’autres limites.", "Changer de modèle conserve les valeurs d’échantillonnage. Les recommandations ne modifient le formulaire que sur clic."],
  it: ["Modelli", "Scegli modelli", "Fornitore", "Solo modelli nel budget RAM", "Previsto", "Verificato localmente", "Download necessario", "Verifica necessaria", "RAM stimata", "Download", "Budget RAM superato", "File di base", "Usa selezione", "Scarica e usa", "Verifica e usa", "Applica iterazioni consigliate", "Selezione salvata", "Usa prima questa selezione.", "La stima include modelli, file di base e riserva. Brani lunghi e memoria grafica possono imporre altri limiti.", "Cambiare modello conserva i valori di campionamento. I consigli aggiornano il modulo solo con un clic."],
  pt: ["Modelos", "Escolher modelos", "Fornecedor", "Só modelos dentro do orçamento de RAM", "Planeado", "Verificado localmente", "Transferência necessária", "Verificação necessária", "RAM estimada", "Transferência", "Orçamento de RAM excedido", "Ficheiros base", "Usar seleção", "Transferir e usar", "Verificar e usar", "Aplicar iterações recomendadas", "Seleção guardada", "Usa primeiro esta seleção.", "A estimativa inclui modelos, ficheiros base e reserva. Músicas longas e memória gráfica podem impor outros limites.", "Mudar de modelo mantém os valores de amostragem. As recomendações só alteram o formulário ao clicar."],
  tr: ["Modeller", "Model seç", "Sağlayıcı", "Yalnızca RAM bütçesine uygun modeller", "Planlandı", "Yerelde doğrulandı", "İndirme gerekli", "Doğrulama gerekli", "Tahmini RAM", "İndirme", "RAM bütçesi aşıldı", "Temel dosyalar", "Seçimi kullan", "İndir ve kullan", "Doğrula ve kullan", "Önerilen adımları uygula", "Seçim kaydedildi", "Önce bu seçimi kullanın.", "Tahmin model ağırlıklarını, temel dosyaları ve ek payı içerir. Uzun şarkılar ve GPU belleği ek sınırlar getirebilir.", "Model değişimi örnekleme değerlerini korur. Öneriler yalnızca tıklanınca forma uygulanır."],
  pl: ["Modele", "Wybierz modele", "Dostawca", "Tylko modele w budżecie RAM", "Planowane", "Zweryfikowano lokalnie", "Wymaga pobrania", "Wymaga weryfikacji", "Szacowana pamięć RAM", "Pobieranie", "Przekroczony budżet RAM", "Pliki bazowe", "Użyj wyboru", "Pobierz i użyj", "Sprawdź i użyj", "Zastosuj zalecane iteracje", "Zapisano wybór", "Najpierw użyj tego wyboru.", "Szacunek obejmuje modele, pliki bazowe i zapas. Długie utwory i pamięć GPU mogą narzucać dodatkowe ograniczenia.", "Zmiana modelu zachowuje parametry próbkowania. Zalecenia zmieniają formularz dopiero po kliknięciu."],
  ru: ["Модели", "Выбрать модели", "Поставщик", "Только модели в пределах RAM", "Запланировано", "Проверено локально", "Нужна загрузка", "Нужна проверка", "Оценка RAM", "Загрузка", "Превышен бюджет RAM", "Базовые файлы", "Применить выбор", "Загрузить и применить", "Проверить и применить", "Применить рекомендуемые шаги", "Выбор сохранён", "Сначала примените этот выбор.", "Оценка включает модели, базовые файлы и резерв. Длинные песни и видеопамять могут создавать дополнительные ограничения.", "Смена модели сохраняет параметры сэмплирования. Рекомендации меняют форму только по нажатию."],
  uk: ["Моделі", "Вибрати моделі", "Постачальник", "Лише моделі в межах RAM", "Заплановано", "Перевірено локально", "Потрібне завантаження", "Потрібна перевірка", "Оцінка RAM", "Завантаження", "Перевищено бюджет RAM", "Базові файли", "Застосувати вибір", "Завантажити й застосувати", "Перевірити й застосувати", "Застосувати рекомендовані кроки", "Вибір збережено", "Спочатку застосуйте цей вибір.", "Оцінка включає моделі, базові файли та резерв. Довгі пісні й відеопам’ять можуть створювати додаткові обмеження.", "Зміна моделі зберігає параметри семплювання. Рекомендації змінюють форму лише після натискання."],
  ja: ["モデル", "モデルを選択", "プロバイダー", "RAM予算内のモデルのみ", "予定", "ローカル検証済み", "ダウンロードが必要", "検証が必要", "推定RAM", "ダウンロード", "RAM予算を超えています", "基本ファイル", "選択を適用", "ダウンロードして適用", "検証して適用", "推奨ステップ数を適用", "選択を保存しました", "先にこの選択を適用してください。", "モデル、基本ファイル、余裕分を含む推定です。長い曲やGPUメモリには追加の制限があります。", "モデルを変更してもサンプリング値は維持されます。推奨値はボタンでフォームに適用します。"],
  zh: ["模型", "选择模型", "提供方", "仅显示 RAM 预算内的模型", "计划中", "已在本地验证", "需要下载", "需要验证", "预计 RAM", "下载", "超出 RAM 预算", "基础文件", "使用所选模型", "下载并使用", "验证并使用", "应用推荐步数", "已保存选择", "请先使用此模型组合。", "估算包含模型、基础文件和预留内存。长歌曲和显存可能带来额外限制。", "切换模型会保留采样参数。只有点击按钮才将推荐值应用到表单。"],
};
for (const [lang, values] of Object.entries(modelTranslations)) {
  Object.assign(I18N[lang as keyof typeof I18N], Object.fromEntries(keys.map((key, i) => [`picker_${key}`, values[i]])));
}
