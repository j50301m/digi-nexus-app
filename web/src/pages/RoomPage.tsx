// Online room route (deck pick + ready handshake) — thin shell over features/online.
import RoomPanel from "../features/online/RoomPanel";

export default function RoomPage() {
  return (
    <div className="mx-auto max-w-3xl p-4">
      <RoomPanel />
    </div>
  );
}
