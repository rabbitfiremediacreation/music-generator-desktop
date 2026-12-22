import { queryOptions } from "@tanstack/react-query";
import { backend } from "../backend";

/** All own curves by name. An agent may add one at any time, so every dialog asks again. */
export const curvesQuery = () => queryOptions({ queryKey: ["master-curves"] as const, queryFn: backend.masterCurves, staleTime: 0 });
