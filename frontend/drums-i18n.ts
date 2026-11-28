import { I18N } from "./i18n.js";
import type { Language } from "./locales";

export const drumKeys = [
  "drum_resynth", "drum_edit", "drum_hint", "drum_detecting", "drum_hits",
  "drum_pad_kick", "drum_pad_snare", "drum_pad_closed_hat", "drum_pad_open_hat",
  "drum_sensitivity", "drum_lanes", "drum_lanes_hint",
  "drum_kit", "drum_kit_name", "drum_save_kit", "drum_kit_saved", "drum_load_sample",
  "drum_pad_settings", "drum_tune", "drum_decay", "drum_gain", "drum_pan", "drum_velocity", "drum_choke",
  "drum_blend", "drum_blend_replace", "drum_blend_layer", "drum_update", "drum_working",
  "drum_output", "drum_offset", "drum_midi_export", "drum_midi_import",
  "stem_drum_failed", "stem_drum_kit_invalid", "stem_drum_midi_invalid", "stem_drum_range",
  "stem_drum_sample_invalid", "stem_drum_sample_missing", "stem_drum_session_invalid", "stem_drum_detection_invalid",
] as const;

/** One line per key, in `drumKeys` order. */
const translations: Record<Language, string> = {
  en: `Regenerate drums
Edit drums
Detected hits replace the AI drums with clean samples. Correct the hits, tune the kit and compare before applying.
Detecting hits…
Hits
Kick
Snare
Closed hi-hat
Open hi-hat
Sensitivity
Hit editor
Click to add or remove a hit, drag to move it, scroll to change its velocity.
Kit
Kit name
Save kit
Kit saved
Load WAV…
Tuning
Tune (semitones)
Decay (%)
Gain (dB)
Pan
Velocity response (%)
Choke on next hi-hat
Result
Replace track
Add as track
Update track
Rendering drums…
Level (dB)
Offset (ms)
Export MIDI…
Import MIDI…
Drum resynthesis could not be completed.
Check the kit name and pad settings.
The MIDI file could not be read.
Choose an audition range of at most 20 seconds.
Choose a mono or stereo WAV file of at most 20 seconds.
A sample of this kit is missing. Load it again.
Check the hits, level and offset.
Sensitivity must be between 0 and 100.`,
  de: `Drums neu erzeugen
Drums bearbeiten
Erkannte Treffer ersetzen die KI-Drums durch saubere Samples. Korrigiere die Treffer, stimme das Kit ab und vergleiche vor dem Übernehmen.
Treffer werden erkannt …
Treffer
Kick
Snare
Hi-Hat zu
Hi-Hat offen
Empfindlichkeit
Treffer-Editor
Klicken setzt oder löscht einen Treffer, Ziehen verschiebt ihn, das Mausrad ändert die Velocity.
Kit
Kit-Name
Kit speichern
Kit gespeichert
WAV laden …
Feinabstimmung
Tonhöhe (Halbtöne)
Ausklingen (%)
Pegel (dB)
Panorama
Velocity-Anteil (%)
Beim nächsten Hi-Hat abdämpfen
Ergebnis
Spur ersetzen
Als Spur hinzufügen
Spur aktualisieren
Drums werden gerendert …
Ausgangspegel (dB)
Versatz (ms)
MIDI exportieren …
MIDI importieren …
Die Drum-Neuerzeugung konnte nicht abgeschlossen werden.
Prüfe Kit-Namen und Pad-Einstellungen.
Die MIDI-Datei konnte nicht gelesen werden.
Wähle einen Hörbereich von höchstens 20 Sekunden.
Wähle eine Mono- oder Stereo-WAV-Datei von höchstens 20 Sekunden.
Ein Sample dieses Kits fehlt. Lade es erneut.
Prüfe Treffer, Pegel und Versatz.
Die Empfindlichkeit muss zwischen 0 und 100 liegen.`,
  es: `Regenerar batería
Editar batería
Los golpes detectados sustituyen la batería generada por IA por muestras limpias. Corrige los golpes, ajusta el kit y compara antes de aplicar.
Detectando golpes…
Golpes
Bombo
Caja
Hi-hat cerrado
Hi-hat abierto
Sensibilidad
Editor de golpes
Haz clic para añadir o quitar un golpe, arrástralo para moverlo y usa la rueda para cambiar su velocidad.
Kit
Nombre del kit
Guardar kit
Kit guardado
Cargar WAV…
Afinación
Afinación (semitonos)
Caída (%)
Ganancia (dB)
Panorama
Respuesta a la velocidad (%)
Cortar con el siguiente hi-hat
Resultado
Sustituir pista
Añadir como pista
Actualizar pista
Renderizando batería…
Nivel (dB)
Desplazamiento (ms)
Exportar MIDI…
Importar MIDI…
No se pudo completar la regeneración de la batería.
Revisa el nombre del kit y los ajustes de los pads.
No se pudo leer el archivo MIDI.
Elige un rango de escucha de 20 segundos como máximo.
Elige un archivo WAV mono o estéreo de 20 segundos como máximo.
Falta una muestra de este kit. Vuelve a cargarla.
Revisa los golpes, el nivel y el desplazamiento.
La sensibilidad debe estar entre 0 y 100.`,
  fr: `Régénérer la batterie
Modifier la batterie
Les frappes détectées remplacent la batterie générée par l’IA par des échantillons propres. Corrigez les frappes, réglez le kit et comparez avant d’appliquer.
Détection des frappes…
Frappes
Grosse caisse
Caisse claire
Charleston fermée
Charleston ouverte
Sensibilité
Éditeur de frappes
Cliquez pour ajouter ou supprimer une frappe, faites-la glisser pour la déplacer, utilisez la molette pour changer sa vélocité.
Kit
Nom du kit
Enregistrer le kit
Kit enregistré
Charger un WAV…
Réglages fins
Accord (demi-tons)
Déclin (%)
Gain (dB)
Panoramique
Réponse à la vélocité (%)
Étouffer au prochain charleston
Résultat
Remplacer la piste
Ajouter comme piste
Mettre à jour la piste
Rendu de la batterie…
Niveau (dB)
Décalage (ms)
Exporter le MIDI…
Importer un MIDI…
La régénération de la batterie n’a pas pu aboutir.
Vérifiez le nom du kit et les réglages des pads.
Le fichier MIDI n’a pas pu être lu.
Choisissez une plage d’écoute de 20 secondes au maximum.
Choisissez un fichier WAV mono ou stéréo de 20 secondes au maximum.
Un échantillon de ce kit est manquant. Chargez-le à nouveau.
Vérifiez les frappes, le niveau et le décalage.
La sensibilité doit être comprise entre 0 et 100.`,
  it: `Rigenera batteria
Modifica batteria
I colpi rilevati sostituiscono la batteria generata dall’IA con campioni puliti. Correggi i colpi, regola il kit e confronta prima di applicare.
Rilevamento dei colpi…
Colpi
Cassa
Rullante
Hi-hat chiuso
Hi-hat aperto
Sensibilità
Editor dei colpi
Fai clic per aggiungere o rimuovere un colpo, trascinalo per spostarlo, usa la rotella per cambiarne la velocity.
Kit
Nome del kit
Salva kit
Kit salvato
Carica WAV…
Regolazione fine
Intonazione (semitoni)
Decadimento (%)
Guadagno (dB)
Panorama
Risposta alla velocity (%)
Smorza al prossimo hi-hat
Risultato
Sostituisci traccia
Aggiungi come traccia
Aggiorna traccia
Rendering della batteria…
Livello (dB)
Spostamento (ms)
Esporta MIDI…
Importa MIDI…
Impossibile completare la rigenerazione della batteria.
Controlla il nome del kit e le impostazioni dei pad.
Impossibile leggere il file MIDI.
Scegli un intervallo di ascolto di massimo 20 secondi.
Scegli un file WAV mono o stereo di massimo 20 secondi.
Manca un campione di questo kit. Caricalo di nuovo.
Controlla colpi, livello e spostamento.
La sensibilità deve essere compresa tra 0 e 100.`,
  pt: `Regenerar bateria
Editar bateria
Os toques detectados substituem a bateria gerada por IA por samples limpos. Corrija os toques, ajuste o kit e compare antes de aplicar.
Detectando toques…
Toques
Bumbo
Caixa
Chimbal fechado
Chimbal aberto
Sensibilidade
Editor de toques
Clique para adicionar ou remover um toque, arraste para movê-lo e use a roda do mouse para mudar a velocidade.
Kit
Nome do kit
Salvar kit
Kit salvo
Carregar WAV…
Ajuste fino
Afinação (semitons)
Decaimento (%)
Ganho (dB)
Panorâmica
Resposta à velocidade (%)
Abafar no próximo chimbal
Resultado
Substituir faixa
Adicionar como faixa
Atualizar faixa
Renderizando bateria…
Nível (dB)
Deslocamento (ms)
Exportar MIDI…
Importar MIDI…
Não foi possível concluir a regeneração da bateria.
Verifique o nome do kit e os ajustes dos pads.
Não foi possível ler o arquivo MIDI.
Escolha um trecho de audição de no máximo 20 segundos.
Escolha um arquivo WAV mono ou estéreo de no máximo 20 segundos.
Falta um sample deste kit. Carregue-o novamente.
Verifique os toques, o nível e o deslocamento.
A sensibilidade deve estar entre 0 e 100.`,
  tr: `Davulları yeniden oluştur
Davulları düzenle
Algılanan vuruşlar yapay zekâ davullarını temiz örneklerle değiştirir. Uygulamadan önce vuruşları düzeltin, kiti ayarlayın ve karşılaştırın.
Vuruşlar algılanıyor…
Vuruşlar
Bas davul
Trampet
Kapalı hi-hat
Açık hi-hat
Hassasiyet
Vuruş düzenleyici
Vuruş eklemek veya silmek için tıklayın, taşımak için sürükleyin, velocity değerini değiştirmek için tekerleği kullanın.
Kit
Kit adı
Kiti kaydet
Kit kaydedildi
WAV yükle…
İnce ayar
Ton (yarım ses)
Sönümlenme (%)
Kazanç (dB)
Pan
Velocity tepkisi (%)
Sonraki hi-hat ile sustur
Sonuç
Kanalı değiştir
Kanal olarak ekle
Kanalı güncelle
Davullar işleniyor…
Seviye (dB)
Kaydırma (ms)
MIDI dışa aktar…
MIDI içe aktar…
Davulların yeniden oluşturulması tamamlanamadı.
Kit adını ve pad ayarlarını kontrol edin.
MIDI dosyası okunamadı.
En fazla 20 saniyelik bir dinleme aralığı seçin.
En fazla 20 saniyelik mono veya stereo bir WAV dosyası seçin.
Bu kitin bir örneği eksik. Yeniden yükleyin.
Vuruşları, seviyeyi ve kaydırmayı kontrol edin.
Hassasiyet 0 ile 100 arasında olmalıdır.`,
  pl: `Wygeneruj perkusję na nowo
Edytuj perkusję
Wykryte uderzenia zastępują perkusję wygenerowaną przez AI czystymi próbkami. Popraw uderzenia, dostrój zestaw i porównaj przed zastosowaniem.
Wykrywanie uderzeń…
Uderzenia
Stopa
Werbel
Hi-hat zamknięty
Hi-hat otwarty
Czułość
Edytor uderzeń
Kliknij, aby dodać lub usunąć uderzenie, przeciągnij, aby je przesunąć, użyj kółka, aby zmienić dynamikę.
Zestaw
Nazwa zestawu
Zapisz zestaw
Zestaw zapisany
Wczytaj WAV…
Strojenie
Strój (półtony)
Wybrzmienie (%)
Wzmocnienie (dB)
Panorama
Reakcja na dynamikę (%)
Wycisz przy następnym hi-hacie
Wynik
Zastąp ścieżkę
Dodaj jako ścieżkę
Aktualizuj ścieżkę
Renderowanie perkusji…
Poziom (dB)
Przesunięcie (ms)
Eksportuj MIDI…
Importuj MIDI…
Nie udało się ukończyć ponownego generowania perkusji.
Sprawdź nazwę zestawu i ustawienia padów.
Nie udało się odczytać pliku MIDI.
Wybierz zakres odsłuchu nie dłuższy niż 20 sekund.
Wybierz plik WAV mono lub stereo nie dłuższy niż 20 sekund.
Brakuje próbki tego zestawu. Wczytaj ją ponownie.
Sprawdź uderzenia, poziom i przesunięcie.
Czułość musi mieścić się w zakresie od 0 do 100.`,
  ru: `Пересоздать ударные
Редактировать ударные
Найденные удары заменяют ударные, созданные ИИ, чистыми сэмплами. Исправьте удары, настройте набор и сравните перед применением.
Поиск ударов…
Удары
Бочка
Малый барабан
Закрытый хай-хэт
Открытый хай-хэт
Чувствительность
Редактор ударов
Щелчок добавляет или удаляет удар, перетаскивание перемещает его, колесо мыши меняет силу удара.
Набор
Название набора
Сохранить набор
Набор сохранён
Загрузить WAV…
Точная настройка
Высота (полутона)
Затухание (%)
Усиление (дБ)
Панорама
Отклик на силу удара (%)
Глушить следующим хай-хэтом
Результат
Заменить дорожку
Добавить как дорожку
Обновить дорожку
Рендеринг ударных…
Уровень (дБ)
Сдвиг (мс)
Экспорт MIDI…
Импорт MIDI…
Не удалось пересоздать ударные.
Проверьте название набора и настройки пэдов.
Не удалось прочитать MIDI-файл.
Выберите фрагмент прослушивания не длиннее 20 секунд.
Выберите моно- или стерео-WAV не длиннее 20 секунд.
Сэмпл этого набора отсутствует. Загрузите его снова.
Проверьте удары, уровень и сдвиг.
Чувствительность должна быть от 0 до 100.`,
  uk: `Перестворити ударні
Редагувати ударні
Знайдені удари замінюють ударні, створені ШІ, чистими семплами. Виправте удари, налаштуйте набір і порівняйте перед застосуванням.
Пошук ударів…
Удари
Бочка
Малий барабан
Закритий хай-хет
Відкритий хай-хет
Чутливість
Редактор ударів
Клацання додає або видаляє удар, перетягування переміщує його, коліщатко миші змінює силу удару.
Набір
Назва набору
Зберегти набір
Набір збережено
Завантажити WAV…
Точне налаштування
Висота (півтони)
Згасання (%)
Підсилення (дБ)
Панорама
Відгук на силу удару (%)
Глушити наступним хай-хетом
Результат
Замінити доріжку
Додати як доріжку
Оновити доріжку
Рендеринг ударних…
Рівень (дБ)
Зсув (мс)
Експорт MIDI…
Імпорт MIDI…
Не вдалося перестворити ударні.
Перевірте назву набору та налаштування падів.
Не вдалося прочитати MIDI-файл.
Виберіть фрагмент прослуховування не довший за 20 секунд.
Виберіть моно- або стерео-WAV не довший за 20 секунд.
Семпл цього набору відсутній. Завантажте його знову.
Перевірте удари, рівень і зсув.
Чутливість має бути від 0 до 100.`,
  ja: `ドラムを再生成
ドラムを編集
検出したヒットで AI 生成のドラムをクリーンなサンプルに置き換えます。適用する前にヒットを修正し、キットを調整して比較してください。
ヒットを検出しています…
ヒット
キック
スネア
クローズドハイハット
オープンハイハット
感度
ヒットエディター
クリックでヒットを追加・削除、ドラッグで移動、ホイールでベロシティを変更します。
キット
キット名
キットを保存
キットを保存しました
WAV を読み込む…
微調整
チューニング（半音）
ディケイ（%）
ゲイン（dB）
パン
ベロシティ感度（%）
次のハイハットでチョーク
結果
トラックを置き換え
トラックとして追加
トラックを更新
ドラムをレンダリングしています…
レベル（dB）
オフセット（ms）
MIDI を書き出す…
MIDI を読み込む…
ドラムの再生成を完了できませんでした。
キット名とパッド設定を確認してください。
MIDI ファイルを読み込めませんでした。
20 秒以内の試聴範囲を選んでください。
20 秒以内のモノラルまたはステレオ WAV を選んでください。
このキットのサンプルが見つかりません。もう一度読み込んでください。
ヒット、レベル、オフセットを確認してください。
感度は 0〜100 の範囲で指定してください。`,
  zh: `重新生成鼓
编辑鼓
检测到的击打会用干净的采样替换 AI 生成的鼓。应用前请修正击打、调整鼓组并进行对比。
正在检测击打…
击打
底鼓
军鼓
闭镲
开镲
灵敏度
击打编辑器
单击添加或删除击打，拖动可移动，滚动滚轮可调整力度。
鼓组
鼓组名称
保存鼓组
鼓组已保存
加载 WAV…
微调
音高（半音）
衰减（%）
增益（dB）
声像
力度响应（%）
下一个镲片时闷音
结果
替换轨道
添加为轨道
更新轨道
正在渲染鼓…
电平（dB）
偏移（ms）
导出 MIDI…
导入 MIDI…
无法完成鼓的重新生成。
请检查鼓组名称和打击垫设置。
无法读取 MIDI 文件。
请选择不超过 20 秒的试听范围。
请选择不超过 20 秒的单声道或立体声 WAV 文件。
此鼓组缺少一个采样。请重新加载。
请检查击打、电平和偏移。
灵敏度必须介于 0 和 100 之间。`,
};

for (const [language, lines] of Object.entries(translations)) {
  const values = lines.split("\n");
  if (values.length !== drumKeys.length) throw new Error(`drums-i18n: ${language} has ${values.length} lines`);
  Object.assign(I18N[language as Language], Object.fromEntries(drumKeys.map((key, index) => [key, values[index]])));
}
