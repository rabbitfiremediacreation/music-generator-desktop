// Stored messages stay intact; this selects the localized song-list summary.
export function songErrorKey(message = "") {
  if (["extend_result_invalid", "extend_result_silent", "extend_result_silent_older_gpu", "extend_source_format", "extend_source_duration", "extend_transition_invalid"].includes(message)) return message;
  if (message.startsWith("flash_") || message.startsWith("acemusic_cpp_") || message.startsWith("lora_")) return message;
  if (/Zeitüberschreitung|time limit exceeded|timed?\s*out|timeout/i.test(message)) return "err_timeout";
  if (/nicht erreichbar/i.test(message)) return "err_offline";
  if (/Codes/i.test(message)) return "err_codes";
  return "err_details";
}
