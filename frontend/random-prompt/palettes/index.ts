import { acoustic } from "./acoustic";
import { beats } from "./beats";
import { cinematic } from "./cinematic";
import { electronic } from "./electronic";
import { global } from "./global";
import { jazz } from "./jazz";
import type { Palette } from "./palette";
import { rock } from "./rock";
import { soul } from "./soul";

export const PALETTES: readonly Palette[] = [rock, electronic, acoustic, soul, jazz, beats, cinematic, global];
