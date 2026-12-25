import { usePlayer } from "../react/player";

/** Pauses the song player and every other audio of the training area. */
export function useOnlySound() {
  const { engine, setPlaying } = usePlayer();
  return (playing: HTMLAudioElement) => {
    engine.current?.pause();
    setPlaying(false);
    const others = document.querySelectorAll<HTMLAudioElement>(":is(.training-details, .training-comparison) audio");
    for (const other of others) if (other !== playing) other.pause();
  };
}
