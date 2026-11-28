import { useQuery } from "@tanstack/react-query";
import { fetchAnnouncements } from "./content";

export function useAnnouncements(enabled = true) {
  // Static content must stay independent of game-API health and admission reporting.
  return useQuery({
    queryKey: ["announcements"],
    queryFn: ({ signal }) => fetchAnnouncements(signal),
    enabled,
    retry: false,
    staleTime: 0,
    refetchOnWindowFocus: true,
    networkMode: "always",
  });
}
