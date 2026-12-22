import { queryOptions } from "@tanstack/react-query";
import { backend } from "../backend";

/** All own curves by name. An agent may change them at any time: every dialog asks again, an open one after `master-curves-changed`. */
export const curvesQuery = () => queryOptions({ queryKey: ["master-curves"] as const, queryFn: backend.masterCurves, staleTime: 0 });
