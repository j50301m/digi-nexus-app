// The public-room lobby: a POLLED, paginated room list over HTTP — the page
// being viewed re-polls every few seconds (no WS push; a stale join resolves through the
// server's RoomFull/RoomNotFound errors). Create/join still ride the authenticated WS.
// Tri-state by the frontend hard rule: loading (skeleton), empty (call to action), error
// (readable message + retry).
import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { getLobbyRooms } from "../../api/lobby";
import { useDebounce } from "../../hooks/useDebounce";
import { useAuth } from "../auth/AuthProvider";
import type { RoomSummary } from "../../types";
import CreateRoomDialog from "./CreateRoomDialog";
import JoinPasswordDialog from "./JoinPasswordDialog";
import LockIcon from "../../components/ui/LockIcon";
import { OnlineSyncRetry, useOnline } from "./OnlineProvider";

const PAGE_SIZE = 20; // mirrors the server default page size
const POLL_MS = 5000;

export default function LobbyList() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { state, errorText, createRoom, joinRoom, clearError } = useOnline();
  const { token } = useAuth();
  const [createOpen, setCreateOpen] = useState(false);
  const [joinTarget, setJoinTarget] = useState<RoomSummary | null>(null);
  const [search, setSearch] = useState("");
  const [offset, setOffset] = useState(0);
  const q = useDebounce(search.trim(), 400);

  // A new search always starts from its first page.
  useEffect(() => {
    setOffset(0);
  }, [q]);

  const page = useQuery({
    queryKey: ["lobbyRooms", offset, q],
    queryFn: () => getLobbyRooms(token as string, { offset, q }),
    enabled: !!token,
    refetchInterval: POLL_MS, // pauses while the tab is hidden (TanStack default)
    placeholderData: keepPreviousData,
  });

  // Rooms churn fast: if the page under us emptied out (e.g. every room on page 3
  // closed), fall back to the last page that still exists.
  const total = page.data?.total ?? 0;
  const lastOffset = total === 0 ? 0 : Math.floor((total - 1) / PAGE_SIZE) * PAGE_SIZE;
  useEffect(() => {
    // isPlaceholderData guard (review P2): during a q flip this data still belongs to the
    // PREVIOUS query — clamping against its total would race the reset-to-0 effect above
    // and could silently strand a fresh search on the wrong page. Only clamp once the data
    // is genuinely for the current key.
    if (page.data && !page.isPlaceholderData && offset > lastOffset) setOffset(lastOffset);
  }, [page.data, page.isPlaceholderData, offset, lastOffset]);

  // Navigate into the room screen as soon as the server seats us (create or join). In an
  // effect — navigation is a side effect, never run during render.
  const roomId = state.room?.room_id;
  useEffect(() => {
    if (roomId) navigate(`/lobby/${roomId}`, { replace: true });
  }, [roomId, navigate]);

  if (state.conn === "closed") {
    return (
      <div className="panel flex flex-col items-start gap-2 p-4">
        <p className="text-danger-text">{t("online.disconnected")}</p>
        <button type="button" className="btn btn-accent" onClick={() => window.location.reload()}>
          {t("online.reconnect")}
        </button>
      </div>
    );
  }

  const connecting = state.conn !== "open" || state.sync !== "ready";
  const rooms = page.data?.rooms;
  const pageNo = Math.floor(offset / PAGE_SIZE) + 1;
  const pageCount = Math.max(1, Math.ceil(total / PAGE_SIZE));

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-wrap items-center gap-2">
        <h1 className="page-title">{t("online.lobby.title")}</h1>
        <div className="ml-auto flex items-center gap-2">
          <button
            type="button"
            className="btn btn-accent"
            disabled={connecting}
            onClick={() => setCreateOpen(true)}
          >
            ＋ {t("online.lobby.create")}
          </button>
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder={t("online.lobby.searchPlaceholder")}
          aria-label={t("online.lobby.searchPlaceholder")}
          className="field w-64"
        />
      </div>

      {errorText && <p className="text-sm text-danger-text">{errorText}</p>}

      {page.isPending ? (
        // HUD skeleton while the first page loads.
        <div role="status" aria-label={t("online.lobby.connecting")} className="flex flex-col gap-2">
          {[0, 1, 2].map((i) => (
            <div key={i} className="h-14 animate-pulse rounded-lg border border-border bg-surface-raised" />
          ))}
        </div>
      ) : page.isError ? (
        <div className="panel flex flex-col items-start gap-2 p-4">
          <p className="text-danger-text">{t("online.lobby.loadError")}</p>
          <button type="button" className="btn btn-accent" onClick={() => void page.refetch()}>
            {t("play.retry")}
          </button>
        </div>
      ) : rooms && rooms.length === 0 ? (
        <div className="empty-state">{q ? t("online.lobby.noResults") : t("online.lobby.empty")}</div>
      ) : (
        // Dim stale content while the next page/search is in flight (SearchPage precedent) —
        // without it a slow page turn looks like a dead click.
        <ul className={`flex flex-col gap-2 ${page.isPlaceholderData ? "opacity-60" : ""}`}>
          {rooms?.map((r) => (
            <li
              key={r.room_id}
              className="panel flex items-center gap-3 p-3 transition-colors hover:border-border-strong hover:bg-surface-raised"
            >
              <div className="min-w-0 flex-1">
                <p className="truncate font-semibold">
                  {r.has_password && (
                    <span
                      aria-hidden="true"
                      title={t("online.lobby.locked")}
                      className="mr-1.5 inline-flex align-[-2px] text-fg-muted"
                    >
                      <LockIcon />
                    </span>
                  )}
                  {r.name}
                  {r.has_password && <span className="sr-only"> — {t("online.lobby.locked")}</span>}
                </p>
                <p className="text-sm text-fg-muted">
                  {r.host_name} · <span className="stat">{r.seats_filled}/2</span>
                </p>
              </div>
              <button
                type="button"
                className="btn btn-accent"
                disabled={connecting}
                onClick={() => {
                  if (r.has_password) {
                    clearError();
                    setJoinTarget(r);
                  } else {
                    joinRoom(r.room_id);
                  }
                }}
              >
                {t("online.lobby.join")}
              </button>
            </li>
          ))}
        </ul>
      )}

      {total > PAGE_SIZE && (
        <div className="flex items-center justify-center gap-3">
          <button
            type="button"
            className="btn btn-ghost"
            disabled={offset === 0}
            onClick={() => setOffset(Math.max(0, offset - PAGE_SIZE))}
          >
            ← {t("online.lobby.prevPage")}
          </button>
          <span className="stat text-sm text-fg-muted">
            {t("online.lobby.pageInfo", { page: pageNo, pages: pageCount, total })}
          </span>
          <button
            type="button"
            className="btn btn-ghost"
            disabled={offset >= lastOffset}
            onClick={() => setOffset(Math.min(lastOffset, offset + PAGE_SIZE))}
          >
            {t("online.lobby.nextPage")} →
          </button>
        </div>
      )}
      {createOpen && (
        <CreateRoomDialog
          syncRecovery={<OnlineSyncRetry />}
          disabled={connecting}
          defaultName={state.displayName ? `${state.displayName}'s Room` : ""}
          onCreate={(name, password) => createRoom(name || undefined, password)}
          onClose={() => setCreateOpen(false)}
        />
      )}
      {joinTarget && (
        <JoinPasswordDialog
          syncRecovery={<OnlineSyncRetry />}
          disabled={connecting}
          roomName={joinTarget.name}
          // UNFILTERED (review P1): a locked-room join can also bounce with RoomFull /
          // RoomNotFound — the dialog must surface those too, or the scrim hides the
          // lobby banner and onClose wipes the verdict before it is ever seen.
          errorText={errorText}
          onJoin={(password) => {
            clearError();
            joinRoom(joinTarget.room_id, password);
          }}
          onClose={() => {
            clearError();
            setJoinTarget(null);
          }}
        />
      )}
    </div>
  );
}
