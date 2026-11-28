import { useQuery } from "@tanstack/react-query";
import { getRulesMeta } from "../api/client";

/** The simulator's rules version + official restriction snapshot. Build-static
 * on the server, so one fetch serves the whole session (hub line, deck badges, precheck). */
export function useRulesMeta() {
  return useQuery({
    queryKey: ["rulesMeta"],
    queryFn: getRulesMeta,
    staleTime: Infinity,
  });
}
