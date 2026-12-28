import { I18N } from "../i18n.js";
import type { Language } from "../locales";

type Key = "master_exciter" | "master_exciter_hint";

/** Texts for the exciter. */
const texts: Record<Language, Record<Key, string>> = {
  de: { master_exciter: "Exciter", master_exciter_hint: "Gibt einem dumpfen Song neue Obertöne. Er erzeugt sie aus dem Bereich von 2,5 bis 8 kHz. Bei 50 % werden die Höhen von 9 bis 16 kHz etwa 4 dB lauter, bei 100 % etwa 8 dB. Zu viel klingt scharf oder metallisch. Bei 0 % ist er aus." },
  en: { master_exciter: "Exciter", master_exciter_hint: "Gives a dull song new harmonics. It creates them from the range between 2.5 and 8 kHz. At 50 % the highs from 9 to 16 kHz get about 4 dB louder, at 100 % about 8 dB. Too much sounds harsh or metallic. At 0 % it is off." },
  es: { master_exciter: "Excitador", master_exciter_hint: "Da nuevos armónicos a una canción apagada. Los crea a partir de la zona de 2,5 a 8 kHz. Al 50 %, los agudos de 9 a 16 kHz suben unos 4 dB; al 100 %, unos 8 dB. En exceso suena áspero o metálico. Al 0 % está desactivado." },
  fr: { master_exciter: "Exciteur", master_exciter_hint: "Donne de nouvelles harmoniques à un morceau terne. Il les crée à partir de la zone de 2,5 à 8 kHz. À 50 %, les aigus de 9 à 16 kHz gagnent environ 4 dB, à 100 % environ 8 dB. En excès, le son devient agressif ou métallique. À 0 %, il est désactivé." },
  it: { master_exciter: "Exciter", master_exciter_hint: "Dà nuove armoniche a un brano spento. Le crea dalla zona tra 2,5 e 8 kHz. Al 50 % gli acuti da 9 a 16 kHz salgono di circa 4 dB, al 100 % di circa 8 dB. Se è troppo, suona aspro o metallico. Allo 0 % è disattivato." },
  pt: { master_exciter: "Excitador", master_exciter_hint: "Dá novos harmónicos a uma música abafada. Cria-os a partir da zona de 2,5 a 8 kHz. A 50 %, os agudos de 9 a 16 kHz sobem cerca de 4 dB, a 100 % cerca de 8 dB. Em excesso soa áspero ou metálico. A 0 % está desligado." },
  tr: { master_exciter: "Exciter", master_exciter_hint: "Donuk bir şarkıya yeni armonikler katar. Bunları 2,5 ile 8 kHz arasındaki aralıktan üretir. %50’de 9 ile 16 kHz arasındaki tizler yaklaşık 4 dB, %100’de yaklaşık 8 dB yükselir. Fazlası sert veya metalik duyulur. %0’da kapalıdır." },
  pl: { master_exciter: "Exciter", master_exciter_hint: "Dodaje przytłumionemu utworowi nowe alikwoty. Tworzy je z zakresu od 2,5 do 8 kHz. Przy 50 % wysokie tony od 9 do 16 kHz są głośniejsze o około 4 dB, przy 100 % o około 8 dB. Nadmiar brzmi ostro lub metalicznie. Przy 0 % jest wyłączony." },
  ru: { master_exciter: "Эксайтер", master_exciter_hint: "Добавляет глухой песне новые обертоны. Он создаёт их из диапазона от 2,5 до 8 кГц. При 50 % верхние частоты от 9 до 16 кГц становятся громче примерно на 4 дБ, при 100 % — примерно на 8 дБ. Избыток звучит резко или металлически. При 0 % выключен." },
  uk: { master_exciter: "Ексайтер", master_exciter_hint: "Додає глухій пісні нові обертони. Він створює їх із діапазону від 2,5 до 8 кГц. При 50 % високі частоти від 9 до 16 кГц стають гучнішими приблизно на 4 дБ, при 100 % — приблизно на 8 дБ. Надлишок звучить різко або металево. При 0 % вимкнено." },
  ja: { master_exciter: "エキサイター", master_exciter_hint: "こもった曲に新しい倍音を加えます。倍音は 2.5～8 kHz の帯域から作ります。50 % で 9～16 kHz の高域が約 4 dB、100 % で約 8 dB 大きくなります。かけすぎると耳障りな音や金属的な音になります。0 % でオフになります。" },
  zh: { master_exciter: "激励器", master_exciter_hint: "为沉闷的歌曲添加新的泛音，泛音由 2.5 至 8 kHz 的频段生成。50 % 时 9 至 16 kHz 的高频约提升 4 dB，100 % 时约提升 8 dB。过量会显得刺耳或带金属感。0 % 时关闭。" },
};

for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
