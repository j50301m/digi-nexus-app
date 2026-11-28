import { queryOptions } from "@tanstack/react-query";
import { decodeDeck } from "../../api/client";
import { listSavedDecks } from "../../api/decks";
import { fromCodec, type DeckEntry } from "../../lib/deck";

export function savedDeckQuery(token: string | null) {
  return queryOptions({
    queryKey: ["savedDecks", token],
    queryFn: async (): Promise<DeckEntry[]> => {
      if (!token) return [];
      const rows = await listSavedDecks(token);
      return Promise.all(rows.map(async row => ({
        id: row.id,
        data: { ...fromCodec(await decodeDeck(row.code)), name: row.name },
        updatedAt: row.updated_at,
      })));
    },
    enabled: !!token,
    staleTime: 0,
    gcTime: 0,
    retry: false,
    refetchOnWindowFocus: true,
  });
}
