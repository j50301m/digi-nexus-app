import { useQuery } from "@tanstack/react-query";
import { useAuth } from "../auth/AuthProvider";
import { savedDeckQuery } from "./savedDecks";

export function useDeckChoices() {
  const { token } = useAuth();
  const query = useQuery(savedDeckQuery(token));
  return {
    decks: token && !query.isError ? query.data ?? [] : [],
    loading: !!token && query.isPending,
    error: query.isError,
    retry: () => { void query.refetch(); },
  };
}
