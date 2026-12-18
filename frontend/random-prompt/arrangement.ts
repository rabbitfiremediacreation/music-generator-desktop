/**
 * Musical decisions that work with every palette.
 * Lists used in one prompt share no descriptive words, which rules out repetitions and most contradictions.
 * Short, common words keep the longest prompt within the 128-token text encoders of Mimetic A0 and Magenta RealTime 2.
 */

/** A prompt pairs a darker with a brighter mood of the same energy, followed by a matching groove. */
export const CALM = {
  darker: ["Dark", "Sad", "Cold", "Lost", "Grey", "Moody", "Tired", "Bitter", "Homesick", "Serious", "Troubled", "Shy", "Weary", "Reflective", "Uncertain",
    "Bleak", "Reserved", "Sober", "Longing", "Hurt", "Secretive", "Wounded", "Forgotten", "Ghostly", "Stark", "Sombre", "Grieving", "Worried", "Resigned", "Solitary"],
  brighter: ["hopeful", "tender", "romantic", "peaceful", "graceful", "loving", "innocent", "elegant", "friendly", "magical", "kind", "beautiful", "healing",
    "grateful", "optimistic", "gentle", "sweet", "caring", "welcoming", "inspiring", "delicate", "soothing", "generous", "charming", "serene", "blessed", "lovely",
    "thankful", "faithful", "encouraging"],
  grooves: ["slow", "relaxed", "patient", "lazy", "floating", "rolling", "light", "steady", "loose", "calm", "measured", "moderate", "drifting", "sleepy",
    "leisurely", "restful"],
};
export const DRIVING = {
  darker: ["Wild", "Crazy", "Strange", "Mad", "Restless", "Tense", "Urgent", "Nervous", "Dramatic", "Rough", "Chaotic", "Furious", "Ruthless", "Impatient",
    "Frantic", "Primal", "Savage", "Sinister", "Risky", "Radical", "Stormy", "Alarming", "Twisted", "Grim", "Tough", "Sneaky", "Cunning", "Daring", "Troublesome", "Eerie"],
  brighter: ["playful", "heroic", "proud", "confident", "festive", "passionate", "curious", "adventurous", "positive", "glamorous", "colorful", "youthful",
    "thrilling", "glorious", "radiant", "determined", "ambitious", "humorous", "brilliant", "joyful", "funny", "excited", "stylish", "courageous", "inventive",
    "cheerful", "enthusiastic", "delightful", "magnificent", "spectacular"],
  grooves: ["fast", "driving", "running", "lively", "jumping", "pushing", "racing", "powerful", "rapid", "busy", "dancing", "charging", "vigorous", "swift",
    "hectic", "marching"],
};

export const DRUM_TONES = ["Crisp", "Heavy", "Clean", "Hard", "Compact", "Raw", "Big", "Small", "Vintage", "Modern", "Solid", "Fat", "Boxy", "Papery", "Simple",
  "Sharp", "Tight", "Booming", "Filtered", "Thin", "Gated", "Dusty", "Thunderous", "Punchy", "Cracking", "Huge", "Massive", "Tiny", "Stiff", "Choked", "Wet",
  "Brittle", "Damp", "Industrial", "Military", "Tribal"];
export const DRUM_PARTS = ["behind the beat", "with ghost notes", "every other bar", "with short breaks", "on every quarter", "in straight time", "in broken patterns",
  "between beats", "with regular breaks", "in march time", "before the beat", "without fills", "in eighths", "with few hits", "with many fills", "with odd accents",
  "in sixteenths", "with dropped beats", "with late accents", "on two and four", "on one and three", "with flams", "ahead of the beat"];
export const BASS_TONES = ["round", "deep", "thick", "fluid", "liquid", "agile", "muscular", "stable", "rubbery", "dirty", "elastic", "nasal", "flexible", "dull", "sleek",
  "firm", "grounded", "growling", "woody", "lean", "melodic", "buzzing", "gritty", "muted", "springy", "murky", "weighty", "greasy", "chunky", "meaty"];
export const BASS_LINES = ["holding roots", "walking upward", "walking down", "leaving space", "sliding between notes", "moving rarely", "following the melody",
  "in whole notes", "under every chord", "in half steps", "under the kick", "playing one note", "with passing notes", "on one string", "in eighth notes",
  "crossing the beat", "following the kick", "in one register", "dragging slightly", "always moving", "with many notes", "staying put"];

export const LEAD_TONES = ["Cutting", "Plain", "Broad", "Slim", "Echoing", "Wailing", "Biting", "Brash", "Vivid", "Grand", "Phased", "Stately", "Aching", "Searing",
  "Blazing", "Bare", "Exposed", "Mellow", "Bold", "Poetic", "Ringing", "Hushed", "Towering", "Keen", "Piping", "Distinct", "Exotic"];
export const CONTOURS = ["rising", "falling", "narrow", "climbing", "circular", "hanging", "diving", "memorable", "stepwise", "winding", "curving", "twisting", "leaping",
  "catchy", "descending", "bending", "sweeping", "plunging", "soaring", "tumbling", "chromatic", "wandering", "looping", "mirrored", "hopping", "two-note", "three-note",
  "four-note", "five-note"];
export const RHYTHMS = ["sustained", "flowing", "delayed", "uneven", "interrupted", "irregular", "tapping", "bouncy", "jumpy", "stretched", "clipped", "legato", "dotted",
  "triplet", "offbeat", "insistent", "hesitant", "swinging", "skipping", "ticking", "rushing", "pulsed", "snapping", "bubbling", "trotting", "syncopated", "staccato",
  "choppy", "hurried"];
export const CHORD_TONES = ["warm", "soft", "bright", "rich", "full", "glowing", "faint", "creamy", "lush", "dense", "vibrant", "frozen", "golden", "metallic", "hollow",
  "transparent", "sparkling", "pale", "shiny", "silver", "crystal", "wooden", "colored", "pastel", "dim", "radiating", "glassy", "shimmering", "airy", "silky",
  "blurred", "steely", "cloudy", "foggy", "neon", "watery", "milky", "sunlit", "icy"];
export const VOICINGS = ["in waves", "slowly evolving", "spread apart", "in blocks", "in pairs", "between phrases", "in cycles", "in sequence", "with extensions",
  "in close position", "in parallel motion", "fading in", "in fifths", "on every beat", "with blue notes", "in clusters", "with suspensions", "rolled gently",
  "often changing", "in two layers", "fading out"];

/** Characters that suit a singer as well as a solo instrument. */
const TIMBRES = ["Strong", "Pure", "Direct", "Noble", "Regal", "Smoky", "Expressive", "Husky", "Earnest", "Plaintive", "Commanding", "Sincere", "Worn", "Humble",
  "Fiery", "Raspy", "Robust", "Candid", "Stern", "Gruff", "Ragged", "Cultured"];
export const VOICE_TIMBRES = [...TIMBRES, "Mature", "Honest", "Pleading", "Soulful", "Operatic", "Trained", "Conversational", "Polite"];
export const SOLO_TIMBRES = [...TIMBRES, "Hazy", "Damped", "Flowery", "Decorative", "Trilling", "Masterful", "Shaky", "Distorted"];
/** Phrasing that suits a singer as well as a solo instrument. */
const PHRASINGS = ["in brief phrases", "in long lines", "with quick runs", "with growing force", "with little effort", "with grace notes", "with precision",
  "with authority", "with ease", "with ornaments", "with abrupt stops", "with conviction", "with flair", "with intimacy", "with emotion", "with urgency",
  "with patience", "with warmth", "with mystery"];
export const VOCAL_PHRASINGS = [...PHRASINGS, "almost speaking", "with few words", "with clear words", "in verses", "with rasp", "with humor"];
export const SOLO_PHRASINGS = [...PHRASINGS, "with harmonics", "with delays", "in half phrases", "with mutes", "in questions", "with bends"];

export const VOICES = ["female singer", "male singer", "female alto", "female lead", "male lead", "older man", "young woman", "older woman"];
export const BACKINGS = ["gospel choir", "choir pads", "wordless backing", "call and response", "humming", "chanting", "group vocals", "crowd vocals", "spoken replies",
  "whistled backing", "three voices", "duet partner"];
export const SOLO_PLACEMENTS = ["one bar later", "two bars later", "between motif notes", "in the background", "below the lead", "above the lead", "around the lead",
  "after the lead", "in dialogue", "in the gaps", "under the lead", "in canon"];

export const MOTIF_RETURNS = ["at half speed", "at double speed", "in thirds", "in sixths", "upside down", "split between instruments", "with longer notes", "with extra notes",
  "in fragments", "across instruments", "backwards", "with variations", "with more swing", "in three parts", "in two parts", "on bass", "louder", "with harmony",
  "in stages", "on all instruments", "with more detail"];
export const LAYER_TONES = ["distant", "persistent", "prominent", "scattered", "constant", "discreet", "hidden", "dominant", "supporting", "occasional", "frequent", "modest",
  "energetic", "doubled", "swirling", "surging", "rhythmic", "isolated", "bursting"];
export const BRIDGES = ["key change", "near silence", "drum solo", "bass solo", "stripped back", "new rhythm", "quiet breakdown", "no bass", "silent bar", "no drums",
  "one instrument", "new groove", "solo exchange", "bass drop", "gradual build", "new melody", "tension build", "unexpected key", "new chords", "percussion break",
  "only chords", "only percussion", "free tempo", "darker chords", "tempo change", "drone section"];
export const ENDINGS = ["sudden stop", "motif alone", "single note", "drum fill", "bass alone", "tape stop", "open chord", "held chord", "last chord", "low note",
  "intro returns", "chord alone", "band hit", "final hook", "final pause", "drums alone", "reversed motif", "fade-out", "band drops out", "decaying noise",
  "final slowdown", "last beat"];

export const SURFACES = ["Retro", "Commercial", "Underground", "Digital", "Authentic", "Vinyl", "Archival", "Amateur", "Analog", "Noisy", "Saturated", "Realistic",
  "Experimental", "Professional", "Homemade", "Antique", "Detailed", "Contemporary", "Handmade", "Overdriven", "Grainy", "Futuristic", "Crackling", "Textured",
  "Cinematic", "Faded", "Polished", "Broadcast", "Aged"];
export const SPACES = ["wide", "mono", "hangar", "bedroom", "stadium", "basement", "outdoor", "cathedral", "warehouse", "theater", "arena", "church", "chapel", "tunnel",
  "cave", "canyon", "barn", "kitchen", "festival", "pub", "spacious", "ballroom", "cellar", "attic", "courtyard", "hallway", "rooftop", "forest", "factory", "castle",
  "temple", "gallery", "library", "nightclub"];
export const FOCUSES = ["natural dynamics", "extreme dynamics", "mild compression", "sidechain compression", "balanced levels", "even levels", "subtle distortion",
  "subtle delay", "slight distortion", "upfront drums", "upfront bass", "upfront lead", "forward mids", "reduced mids", "present mids", "separate instruments",
  "blended instruments", "loud bass", "natural room", "extended highs", "limited highs", "extended lows", "limited lows", "loud chords", "loud drums"];
