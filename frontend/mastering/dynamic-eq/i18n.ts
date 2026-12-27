import { I18N } from "../../i18n.js";
import type { Language } from "../../locales";

type Key = `master_dynamic_eq${"" | "_hint" | "_channel" | "_song" | "_band" | "_q" | "_threshold" | "_reduction" | "_add" | "_remove" | "_off"}`;

/** Texts for the dynamic EQ of the song and its tracks. */
const texts: Record<Language, Record<Key, string>> = {
  de: {
    master_dynamic_eq: "Dynamischer EQ",
    master_dynamic_eq_hint: "Senkt einen Bereich nur, solange er zu laut wird, etwa scharfen Gesang an lauten Stellen. Er hebt nie an.",
    master_dynamic_eq_channel: "Wirkt auf", master_dynamic_eq_song: "Ganzer Song", master_dynamic_eq_band: "Band",
    master_dynamic_eq_q: "Güte (Breite)", master_dynamic_eq_threshold: "Schwelle zur Lautheit", master_dynamic_eq_reduction: "Höchste Absenkung",
    master_dynamic_eq_add: "Band hinzufügen", master_dynamic_eq_remove: "Entfernen",
    master_dynamic_eq_off: "Aus, solange kein Band gesetzt ist.",
  },
  en: {
    master_dynamic_eq: "Dynamic EQ",
    master_dynamic_eq_hint: "Lowers a range only while it gets too loud, such as a harsh voice in loud passages. It never raises anything.",
    master_dynamic_eq_channel: "Acts on", master_dynamic_eq_song: "Whole song", master_dynamic_eq_band: "Band",
    master_dynamic_eq_q: "Q (width)", master_dynamic_eq_threshold: "Threshold from loudness", master_dynamic_eq_reduction: "Most reduction",
    master_dynamic_eq_add: "Add band", master_dynamic_eq_remove: "Remove",
    master_dynamic_eq_off: "Off while no band is set.",
  },
  es: {
    master_dynamic_eq: "EQ dinámico",
    master_dynamic_eq_hint: "Baja una zona solo mientras suena demasiado fuerte, por ejemplo una voz áspera en pasajes intensos. Nunca realza nada.",
    master_dynamic_eq_channel: "Actúa sobre", master_dynamic_eq_song: "Canción completa", master_dynamic_eq_band: "Banda",
    master_dynamic_eq_q: "Q (anchura)", master_dynamic_eq_threshold: "Umbral respecto a la sonoridad", master_dynamic_eq_reduction: "Reducción máxima",
    master_dynamic_eq_add: "Añadir banda", master_dynamic_eq_remove: "Quitar",
    master_dynamic_eq_off: "Desactivado mientras no haya bandas.",
  },
  fr: {
    master_dynamic_eq: "EQ dynamique",
    master_dynamic_eq_hint: "Abaisse une zone seulement tant qu’elle est trop forte, par exemple une voix agressive dans les passages forts. Il n’amplifie jamais rien.",
    master_dynamic_eq_channel: "Agit sur", master_dynamic_eq_song: "Morceau entier", master_dynamic_eq_band: "Bande",
    master_dynamic_eq_q: "Q (largeur)", master_dynamic_eq_threshold: "Seuil par rapport à la sonie", master_dynamic_eq_reduction: "Réduction maximale",
    master_dynamic_eq_add: "Ajouter une bande", master_dynamic_eq_remove: "Retirer",
    master_dynamic_eq_off: "Désactivé tant qu’aucune bande n’est définie.",
  },
  it: {
    master_dynamic_eq: "EQ dinamico",
    master_dynamic_eq_hint: "Abbassa una zona solo finché è troppo forte, per esempio una voce aspra nei passaggi forti. Non esalta mai nulla.",
    master_dynamic_eq_channel: "Agisce su", master_dynamic_eq_song: "Brano intero", master_dynamic_eq_band: "Banda",
    master_dynamic_eq_q: "Q (larghezza)", master_dynamic_eq_threshold: "Soglia rispetto al loudness", master_dynamic_eq_reduction: "Riduzione massima",
    master_dynamic_eq_add: "Aggiungi banda", master_dynamic_eq_remove: "Rimuovi",
    master_dynamic_eq_off: "Disattivato finché non c’è una banda.",
  },
  pt: {
    master_dynamic_eq: "EQ dinâmico",
    master_dynamic_eq_hint: "Baixa uma zona só enquanto está demasiado alta, por exemplo uma voz áspera em passagens fortes. Nunca reforça nada.",
    master_dynamic_eq_channel: "Atua em", master_dynamic_eq_song: "Música inteira", master_dynamic_eq_band: "Banda",
    master_dynamic_eq_q: "Q (largura)", master_dynamic_eq_threshold: "Limiar face à sonoridade", master_dynamic_eq_reduction: "Redução máxima",
    master_dynamic_eq_add: "Adicionar banda", master_dynamic_eq_remove: "Remover",
    master_dynamic_eq_off: "Desligado enquanto não houver bandas.",
  },
  tr: {
    master_dynamic_eq: "Dinamik EQ",
    master_dynamic_eq_hint: "Bir aralığı yalnızca fazla yükseldiği sürece azaltır, örneğin yüksek bölümlerdeki sert vokali. Hiçbir şeyi yükseltmez.",
    master_dynamic_eq_channel: "Etki alanı", master_dynamic_eq_song: "Tüm şarkı", master_dynamic_eq_band: "Bant",
    master_dynamic_eq_q: "Q (genişlik)", master_dynamic_eq_threshold: "Ses yüksekliğine göre eşik", master_dynamic_eq_reduction: "En fazla azaltma",
    master_dynamic_eq_add: "Bant ekle", master_dynamic_eq_remove: "Kaldır",
    master_dynamic_eq_off: "Bant eklenmedikçe kapalıdır.",
  },
  pl: {
    master_dynamic_eq: "Dynamiczny EQ",
    master_dynamic_eq_hint: "Obniża zakres tylko wtedy, gdy staje się za głośny, na przykład ostry wokal w głośnych miejscach. Nigdy niczego nie podbija.",
    master_dynamic_eq_channel: "Działa na", master_dynamic_eq_song: "Cały utwór", master_dynamic_eq_band: "Pasmo",
    master_dynamic_eq_q: "Dobroć (szerokość)", master_dynamic_eq_threshold: "Próg względem głośności", master_dynamic_eq_reduction: "Największe obniżenie",
    master_dynamic_eq_add: "Dodaj pasmo", master_dynamic_eq_remove: "Usuń",
    master_dynamic_eq_off: "Wyłączony, dopóki nie ma pasma.",
  },
  ru: {
    master_dynamic_eq: "Динамический эквалайзер",
    master_dynamic_eq_hint: "Снижает диапазон только пока он слишком громкий, например резкий вокал в громких местах. Никогда ничего не усиливает.",
    master_dynamic_eq_channel: "Действует на", master_dynamic_eq_song: "Вся песня", master_dynamic_eq_band: "Полоса",
    master_dynamic_eq_q: "Добротность (ширина)", master_dynamic_eq_threshold: "Порог относительно громкости", master_dynamic_eq_reduction: "Наибольшее снижение",
    master_dynamic_eq_add: "Добавить полосу", master_dynamic_eq_remove: "Удалить",
    master_dynamic_eq_off: "Выключен, пока нет полос.",
  },
  uk: {
    master_dynamic_eq: "Динамічний еквалайзер",
    master_dynamic_eq_hint: "Знижує діапазон лише доки він надто гучний, наприклад різкий вокал у гучних місцях. Ніколи нічого не підсилює.",
    master_dynamic_eq_channel: "Діє на", master_dynamic_eq_song: "Уся пісня", master_dynamic_eq_band: "Смуга",
    master_dynamic_eq_q: "Добротність (ширина)", master_dynamic_eq_threshold: "Поріг відносно гучності", master_dynamic_eq_reduction: "Найбільше зниження",
    master_dynamic_eq_add: "Додати смугу", master_dynamic_eq_remove: "Вилучити",
    master_dynamic_eq_off: "Вимкнено, доки немає смуг.",
  },
  ja: {
    master_dynamic_eq: "ダイナミック EQ",
    master_dynamic_eq_hint: "大きすぎる間だけ、その帯域を下げます。たとえば大きな部分で耳につくボーカルです。持ち上げることはありません。",
    master_dynamic_eq_channel: "対象", master_dynamic_eq_song: "曲全体", master_dynamic_eq_band: "バンド",
    master_dynamic_eq_q: "Q（幅）", master_dynamic_eq_threshold: "ラウドネスからのしきい値", master_dynamic_eq_reduction: "最大の低減量",
    master_dynamic_eq_add: "バンドを追加", master_dynamic_eq_remove: "削除",
    master_dynamic_eq_off: "バンドがない間はオフです。",
  },
  zh: {
    master_dynamic_eq: "动态均衡",
    master_dynamic_eq_hint: "只在某个频段过响时降低它，例如响亮段落中刺耳的人声。从不提升。",
    master_dynamic_eq_channel: "作用于", master_dynamic_eq_song: "整首歌曲", master_dynamic_eq_band: "频段",
    master_dynamic_eq_q: "Q 值（宽度）", master_dynamic_eq_threshold: "相对响度的阈值", master_dynamic_eq_reduction: "最大降低量",
    master_dynamic_eq_add: "添加频段", master_dynamic_eq_remove: "移除",
    master_dynamic_eq_off: "未设置频段时关闭。",
  },
};

for (const [language, values] of Object.entries(texts)) Object.assign(I18N[language as Language], values);
