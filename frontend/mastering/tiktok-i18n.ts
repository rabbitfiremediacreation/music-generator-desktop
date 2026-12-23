import { I18N } from "../i18n.js";
import type { Language } from "../locales";

type Key =
  | "master_tiktok" | "master_tiktok_hint" | "master_tiktok_level" | "master_tiktok_full_stereo" | "master_tiktok_full_stereo_hint"
  | "master_tiktok_mono_highs" | "master_tiktok_mono_highs_hint" | "master_tiktok_mono" | "master_tiktok_mono_hint";

/** Texts for the optimization of a master that TikTok encodes again. */
const texts: Record<Language, Record<Key, string>> = {
  de: {
    master_tiktok: "TikTok-Optimierung",
    master_tiktok_hint: "Lässt weg, was eine starke Nachkodierung metallisch klingen lässt. Das kann helfen, ist aber ein Richtwert der App und keine Vorgabe von TikTok. Beim Einschalten wechselt die Lautheit auf Streaming, du kannst sie danach ändern.",
    master_tiktok_level: "Stufe der TikTok-Optimierung",
    master_tiktok_full_stereo: "Volles Stereo", master_tiktok_full_stereo_hint: "Verbreitert nicht und lässt Höhen über 16 kHz weg. Behält dein Stereobild, hilft am wenigsten.",
    master_tiktok_mono_highs: "Höhen in Mono", master_tiktok_mono_highs_hint: "Empfohlen. Legt zusätzlich alles über etwa 5 kHz in die Mitte. Becken und Hall klingen schmaler.",
    master_tiktok_mono: "Ganz mono", master_tiktok_mono_hint: "Hilft am meisten, kostet aber das ganze Stereobild.",
  },
  en: {
    master_tiktok: "TikTok optimization",
    master_tiktok_hint: "Leaves out what turns metallic when a song is heavily compressed again. This can help, but it is a guide value of the app and not a TikTok specification. Turning it on switches the loudness to Streaming, which you can change afterwards.",
    master_tiktok_level: "Level of the TikTok optimization",
    master_tiktok_full_stereo: "Full stereo", master_tiktok_full_stereo_hint: "Does not widen and leaves out highs above 16 kHz. Keeps your stereo image, helps the least.",
    master_tiktok_mono_highs: "Highs in mono", master_tiktok_mono_highs_hint: "Recommended. Also moves everything above about 5 kHz to the center. Cymbals and reverb sound narrower.",
    master_tiktok_mono: "Fully mono", master_tiktok_mono_hint: "Helps the most but gives up the whole stereo image.",
  },
  es: {
    master_tiktok: "Optimización para TikTok",
    master_tiktok_hint: "Omite lo que suena metálico cuando la canción se vuelve a comprimir mucho. Puede ayudar, pero es un valor orientativo de la app y no una especificación de TikTok. Al activarla, la sonoridad pasa a Streaming; después puedes cambiarla.",
    master_tiktok_level: "Nivel de la optimización para TikTok",
    master_tiktok_full_stereo: "Estéreo completo", master_tiktok_full_stereo_hint: "No ensancha y omite los agudos por encima de 16 kHz. Conserva tu imagen estéreo, es lo que menos ayuda.",
    master_tiktok_mono_highs: "Agudos en mono", master_tiktok_mono_highs_hint: "Recomendado. Además lleva al centro todo lo que supera unos 5 kHz. Los platos y la reverberación suenan más estrechos.",
    master_tiktok_mono: "Todo en mono", master_tiktok_mono_hint: "Es lo que más ayuda, pero se pierde toda la imagen estéreo.",
  },
  fr: {
    master_tiktok: "Optimisation pour TikTok",
    master_tiktok_hint: "Retire ce qui devient métallique quand le morceau est de nouveau fortement compressé. Cela peut aider, mais c’est une valeur indicative de l’app et non une spécification de TikTok. À l’activation, la sonie passe à Streaming, vous pouvez ensuite la modifier.",
    master_tiktok_level: "Niveau de l’optimisation pour TikTok",
    master_tiktok_full_stereo: "Stéréo complète", master_tiktok_full_stereo_hint: "N’élargit pas et retire les aigus au-dessus de 16 kHz. Conserve votre image stéréo, aide le moins.",
    master_tiktok_mono_highs: "Aigus en mono", master_tiktok_mono_highs_hint: "Recommandé. Ramène aussi au centre tout ce qui dépasse environ 5 kHz. Les cymbales et la réverbération paraissent plus étroites.",
    master_tiktok_mono: "Tout en mono", master_tiktok_mono_hint: "Aide le plus, mais supprime toute l’image stéréo.",
  },
  it: {
    master_tiktok: "Ottimizzazione per TikTok",
    master_tiktok_hint: "Toglie ciò che suona metallico quando il brano viene compresso di nuovo con forza. Può aiutare, ma è un valore indicativo dell’app e non una specifica di TikTok. Attivandola, il loudness passa a Streaming; poi puoi cambiarlo.",
    master_tiktok_level: "Livello dell’ottimizzazione per TikTok",
    master_tiktok_full_stereo: "Stereo completo", master_tiktok_full_stereo_hint: "Non allarga e toglie gli acuti sopra i 16 kHz. Conserva la tua immagine stereo, aiuta di meno.",
    master_tiktok_mono_highs: "Acuti in mono", master_tiktok_mono_highs_hint: "Consigliato. Porta al centro anche tutto ciò che supera circa 5 kHz. Piatti e riverbero suonano più stretti.",
    master_tiktok_mono: "Tutto in mono", master_tiktok_mono_hint: "Aiuta di più, ma elimina tutta l’immagine stereo.",
  },
  pt: {
    master_tiktok: "Otimização para o TikTok",
    master_tiktok_hint: "Retira o que soa metálico quando a música volta a ser muito comprimida. Pode ajudar, mas é um valor de referência da app e não uma especificação do TikTok. Ao ligar, o loudness passa para Streaming; depois podes alterá-lo.",
    master_tiktok_level: "Nível da otimização para o TikTok",
    master_tiktok_full_stereo: "Estéreo completo", master_tiktok_full_stereo_hint: "Não alarga e retira os agudos acima de 16 kHz. Mantém a tua imagem estéreo, é o que menos ajuda.",
    master_tiktok_mono_highs: "Agudos em mono", master_tiktok_mono_highs_hint: "Recomendado. Também leva para o centro tudo acima de cerca de 5 kHz. Os pratos e a reverberação soam mais estreitos.",
    master_tiktok_mono: "Tudo em mono", master_tiktok_mono_hint: "É o que mais ajuda, mas perde-se toda a imagem estéreo.",
  },
  tr: {
    master_tiktok: "TikTok optimizasyonu",
    master_tiktok_hint: "Şarkı yeniden güçlü biçimde sıkıştırıldığında metalik duyulan kısımları çıkarır. Yardımcı olabilir, ancak bu uygulamanın yol gösterici değeridir, TikTok’un belirlediği bir değer değildir. Açıldığında ses yüksekliği Streaming hedefine geçer, sonra değiştirebilirsin.",
    master_tiktok_level: "TikTok optimizasyonunun düzeyi",
    master_tiktok_full_stereo: "Tam stereo", master_tiktok_full_stereo_hint: "Genişletmez ve 16 kHz üzerindeki tizleri çıkarır. Stereo görüntünü korur, en az yardımcı olan budur.",
    master_tiktok_mono_highs: "Tizler mono", master_tiktok_mono_highs_hint: "Önerilir. Ayrıca yaklaşık 5 kHz üzerindeki her şeyi ortaya alır. Ziller ve yankı daha dar duyulur.",
    master_tiktok_mono: "Tamamen mono", master_tiktok_mono_hint: "En çok yardımcı olan budur, ancak stereo görüntünün tamamı kaybolur.",
  },
  pl: {
    master_tiktok: "Optymalizacja pod TikToka",
    master_tiktok_hint: "Usuwa to, co brzmi metalicznie, gdy utwór zostaje ponownie mocno skompresowany. Może pomóc, ale to wartość orientacyjna aplikacji, a nie wymóg TikToka. Po włączeniu głośność zmienia się na Streaming, potem możesz ją zmienić.",
    master_tiktok_level: "Poziom optymalizacji pod TikToka",
    master_tiktok_full_stereo: "Pełne stereo", master_tiktok_full_stereo_hint: "Nie poszerza i usuwa wysokie tony powyżej 16 kHz. Zachowuje obraz stereo, pomaga najmniej.",
    master_tiktok_mono_highs: "Wysokie tony w mono", master_tiktok_mono_highs_hint: "Zalecane. Dodatkowo przenosi do środka wszystko powyżej około 5 kHz. Talerze i pogłos brzmią węziej.",
    master_tiktok_mono: "Całość w mono", master_tiktok_mono_hint: "Pomaga najbardziej, ale kosztem całego obrazu stereo.",
  },
  ru: {
    master_tiktok: "Оптимизация для TikTok",
    master_tiktok_hint: "Убирает то, что звучит металлически, когда песню снова сильно сжимают. Это может помочь, но это ориентир приложения, а не требование TikTok. При включении громкость переключается на «Стриминг», потом её можно изменить.",
    master_tiktok_level: "Уровень оптимизации для TikTok",
    master_tiktok_full_stereo: "Полное стерео", master_tiktok_full_stereo_hint: "Не расширяет и убирает высокие частоты выше 16 кГц. Сохраняет стереокартину, помогает меньше всего.",
    master_tiktok_mono_highs: "Высокие в моно", master_tiktok_mono_highs_hint: "Рекомендуется. Дополнительно сводит в центр всё выше примерно 5 кГц. Тарелки и реверберация звучат уже.",
    master_tiktok_mono: "Полностью моно", master_tiktok_mono_hint: "Помогает больше всего, но вся стереокартина теряется.",
  },
  uk: {
    master_tiktok: "Оптимізація для TikTok",
    master_tiktok_hint: "Прибирає те, що звучить металево, коли пісню знову сильно стискають. Це може допомогти, але це орієнтир застосунку, а не вимога TikTok. Після ввімкнення гучність перемикається на «Стримінг», потім її можна змінити.",
    master_tiktok_level: "Рівень оптимізації для TikTok",
    master_tiktok_full_stereo: "Повне стерео", master_tiktok_full_stereo_hint: "Не розширює і прибирає високі частоти понад 16 кГц. Зберігає стереокартину, допомагає найменше.",
    master_tiktok_mono_highs: "Високі в моно", master_tiktok_mono_highs_hint: "Рекомендовано. Додатково зводить у центр усе вище приблизно 5 кГц. Тарілки й реверберація звучать вужче.",
    master_tiktok_mono: "Повністю моно", master_tiktok_mono_hint: "Допомагає найбільше, але вся стереокартина втрачається.",
  },
  ja: {
    master_tiktok: "TikTok 向け最適化",
    master_tiktok_hint: "曲がもう一度強く圧縮されたときに金属的に聞こえる成分を取り除きます。効果が期待できますが、アプリの目安であり、TikTok の仕様ではありません。オンにするとラウドネスがストリーミングに切り替わり、あとで変更できます。",
    master_tiktok_level: "TikTok 向け最適化の段階",
    master_tiktok_full_stereo: "フルステレオ", master_tiktok_full_stereo_hint: "広がりを加えず、16 kHz より上の高域を取り除きます。ステレオ感は保たれますが、効果は最も小さくなります。",
    master_tiktok_mono_highs: "高域をモノラル", master_tiktok_mono_highs_hint: "おすすめ。さらに約 5 kHz より上をすべて中央にまとめます。シンバルや残響の広がりが狭くなります。",
    master_tiktok_mono: "完全モノラル", master_tiktok_mono_hint: "効果は最も大きいですが、ステレオ感がすべて失われます。",
  },
  zh: {
    master_tiktok: "TikTok 优化",
    master_tiktok_hint: "去掉歌曲再次被大幅压缩时容易发出金属声的部分。这可能有帮助，但只是应用的参考值，并非 TikTok 的规定。开启时响度会切换为流媒体，之后可以更改。",
    master_tiktok_level: "TikTok 优化的级别",
    master_tiktok_full_stereo: "完整立体声", master_tiktok_full_stereo_hint: "不加宽，并去掉 16 kHz 以上的高频。保留立体声像，帮助最小。",
    master_tiktok_mono_highs: "高频单声道", master_tiktok_mono_highs_hint: "推荐。另外把约 5 kHz 以上的声音全部放到中间。镲片和混响听起来更窄。",
    master_tiktok_mono: "完全单声道", master_tiktok_mono_hint: "帮助最大，但会失去全部立体声像。",
  },
};

for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
