import DeckBuilder from "../features/deck/DeckBuilder";
import { useAuth } from "../features/auth/AuthProvider";

/** Route entry for the deck builder — a thin shell composing the deck feature. */
export default function DeckBuilderPage() {
  const { token } = useAuth();
  return <DeckBuilder key={token ?? "guest"} />;
}
