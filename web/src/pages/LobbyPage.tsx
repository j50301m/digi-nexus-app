// Online lobby route — thin shell over features/online.
import LobbyList from "../features/online/LobbyList";

export default function LobbyPage() {
  return (
    <div className="mx-auto max-w-3xl p-4">
      <LobbyList />
    </div>
  );
}
