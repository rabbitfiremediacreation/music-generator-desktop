import { useEffect, useState } from "react";

/** `value` once it has stayed the same for `delay` milliseconds, so a dragged slider asks the backend only where it stops. */
export function useSettled<T>(value: T, delay: number): T {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(value), delay);
    return () => clearTimeout(timer);
  }, [value, delay]);
  return settled;
}
