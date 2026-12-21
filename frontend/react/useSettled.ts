import { useEffect, useState } from "react";

/**
 * Whether `value` has not changed for `delay` milliseconds, so a dragged slider asks the backend only where it stops.
 * Every change counts, also one back to an earlier value, and is seen in the render that brings it.
 */
export function useSettled<T>(value: T, delay: number): boolean {
  const [last, setLast] = useState(value);
  const [settled, setSettled] = useState(true);
  if (!Object.is(value, last)) {
    setLast(value);
    setSettled(false);
  }
  useEffect(() => {
    if (settled) return;
    const timer = setTimeout(() => setSettled(true), delay);
    return () => clearTimeout(timer);
  }, [last, settled, delay]);
  return settled;
}
