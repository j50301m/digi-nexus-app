import { useQuery } from "@tanstack/react-query";
import { useAuth } from "../auth/AuthProvider";
import { savedDeckQuery } from "./savedDecks";
import { useGuestDecks } from "./useGuestDecks";

export function useDeckChoices() {
  const { token } = useAuth();
  const query = useQuery(savedDeckQuery(token));
  const { drafts } = useGuestDecks();
  return {
    decks: token && !query.isError ? query.data ?? [] : [],
    drafts,
    hasAccount: !!token,
    loading: !!token && query.isPending,
    error: query.isError,
    retry: () => { void query.refetch(); },
  };
}
