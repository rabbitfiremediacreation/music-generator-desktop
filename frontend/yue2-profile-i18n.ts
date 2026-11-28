import outputUsage from "../models/output-usage.json";
import { I18N } from "./i18n.js";

Object.assign(I18N.en, {
  yue2_usage_model_use: "CC BY-NC 4.0 covers noncommercial model use, including research and education. The creator permission applies to individuals acting in a personal creative capacity. Companies need a separate license for commercial model use.",
  yue2_usage_redistribution: "Share weights noncommercially with credit to YuE2 and MAP, the original source and license, and an indication of changes including GGUF conversion and quantization. Commercial redistribution or sale of the weights requires separate permission.",
  yue2_usage_outputs: "Individual creators may release, sell, and license generated songs, including to clients, without license fees or mandatory output credit. Follow MAP’s responsible-use terms and obtain the necessary rights and consent.",
  yue2_usage_policy: "Full model license and additional permissions",
  yue2_local_import: "For a manual import, place both GGUF files in the yue2 subfolder and choose Verify and use.",
  provider_duration_limit: "Maximum duration",
  provider_duration_limit_hint: "The model can finish the song earlier. The library shows the measured audio length.",
});

Object.assign(I18N.de, {
  yue2_usage_policy: "Vollständige Gewichtslizenz und Zusatzgenehmigung",
  yue2_local_import: "Lege beim manuellen Import beide GGUF-Dateien im Unterordner yue2 ab und wähle Prüfen und verwenden.",
  provider_duration_limit: "Maximale Dauer",
  provider_duration_limit_hint: "Das Modell kann den Song früher beenden. Die Bibliothek zeigt die gemessene Audiodauer an.",
  yue2_usage_model_use: "CC BY-NC 4.0 erlaubt die nichtkommerzielle Modellnutzung, auch für Forschung und Bildung. Die Creator-Ausnahme gilt für Einzelpersonen, die in eigener kreativer Verantwortung handeln. Unternehmen brauchen für die kommerzielle Modellnutzung eine separate Lizenz.",
  yue2_usage_redistribution: "Bei nichtkommerzieller Weitergabe der Gewichte YuE2 und MAP, die Originalquelle und die Lizenz angeben. Änderungen wie GGUF-Konvertierung und Quantisierung kennzeichnen. Kommerzielle Weitergabe oder Verkauf der Gewichte erfordern eine separate Genehmigung.",
  yue2_usage_outputs: outputUsage.de.yue2_usage_outputs,
});
