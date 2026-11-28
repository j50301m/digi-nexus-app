import { lazy, Suspense } from "react";
import { Routes, Route, Navigate, useLocation, type Location } from "react-router-dom";
import Layout from "./components/Layout";
import { KeywordGlossaryProvider } from "./components/KeywordGlossaryPopover";
import { AuthProvider } from "./features/auth/AuthProvider";
import LoginModal from "./features/auth/LoginModal";
import MaintenanceOverlay from "./components/MaintenanceOverlay";
import { DeckSyncProvider } from "./features/deck/useDeckSync";
import { ANNOUNCEMENTS_PATH } from "./features/announcements/content";
import { useVisitorReporting } from "./features/status/useStatusReporting";
import SearchPage from "./pages/SearchPage";

// Route-level code splitting: each page is its own lazily-loaded chunk so the initial bundle stays
// small (the battle table alone pulls in dnd-kit). The Layout shell + SearchPage (the landing route)
// load eagerly; every other route loads on navigation, behind the Suspense fallback below.
const DetailPage = lazy(() => import("./pages/DetailPage"));
const DeckBuilder = lazy(() => import("./pages/DeckBuilder"));
const PlayHubPage = lazy(() => import("./pages/PlayHubPage"));
const PlayPage = lazy(() => import("./pages/PlayPage"));
const PlayTable = lazy(() => import("./pages/PlayTable"));
const AboutPage = lazy(() => import("./pages/AboutPage"));
const AnnouncementsPage = lazy(() => import("./pages/AnnouncementsPage"));
const CardModal = lazy(() => import("./components/CardModal"));
const DocsLayout = lazy(() => import("./pages/docs/DocsLayout"));
const SearchDoc = lazy(() => import("./pages/docs/SearchDoc"));
// Online play: the provider owns the one WebSocket shared by lobby/room/match.
const OnlineProvider = lazy(() =>
  import("./features/online/OnlineProvider").then((m) => ({ default: m.OnlineProvider })),
);
const AuthVerifyPage = lazy(() => import("./pages/AuthVerifyPage"));
const AuthResetPage = lazy(() => import("./pages/AuthResetPage"));
const LobbyPage = lazy(() => import("./pages/LobbyPage"));
const RoomPage = lazy(() => import("./pages/RoomPage"));
const OnlinePlayPage = lazy(() => import("./pages/OnlinePlayPage"));
// Replays: full-information playback of a finished match + the member history list.
const ReplayPage = lazy(() => import("./pages/ReplayPage"));
const ReplayHistoryPage = lazy(() => import("./pages/ReplayHistoryPage"));

export default function App() {
  useVisitorReporting();
  const location = useLocation();
  const state = location.state as { background?: Location } | null;
  const background = state?.background;

  return (
    <AuthProvider>
      <DeckSyncProvider>
      <KeywordGlossaryProvider>
      {/* Base routes — render the search page in the background when a modal is open. The Suspense
          for these lazy routes lives inside <Layout> (around its <Outlet>) so the nav shell stays. */}
      <Routes location={background ?? location}>
        <Route element={<Layout />}>
          <Route path="/" element={<SearchPage />} />
          <Route path="/decks" element={<DeckBuilder />} />
          {/* Battle hub: /play lands on the hub; the start form lives at /play/local
              ("local" is a reserved segment — match ids are UUIDs, no collision). */}
          <Route path="/play" element={<PlayHubPage />} />
          <Route path="/play/local" element={<PlayPage />} />
          <Route path="/play/:matchId" element={<PlayTable />} />
          <Route path="/about" element={<AboutPage />} />
          <Route path={ANNOUNCEMENTS_PATH} element={<AnnouncementsPage />} />
          {/* Replays: history list (auth) + full-information playback by id. */}
          <Route path="/replays" element={<ReplayHistoryPage />} />
          <Route path="/replay/:replayId" element={<ReplayPage />} />
          {/* Online play: one WS connection lives across these three routes (provider layout). */}
          <Route element={<OnlineProvider />}>
            <Route path="/lobby" element={<LobbyPage />} />
            <Route path="/lobby/:roomId" element={<RoomPage />} />
            <Route path="/online/:matchId" element={<OnlinePlayPage />} />
          </Route>
          {/* Mailed-link landings: email verification + password reset. */}
          <Route path="/auth/verify" element={<AuthVerifyPage />} />
          <Route path="/auth/reset" element={<AuthResetPage />} />
          <Route path="/cards/:cardNumber" element={<DetailPage />} />
          <Route path="/docs" element={<DocsLayout />}>
            <Route index element={<Navigate to="search" replace />} />
            <Route path="search" element={<SearchDoc />} />
          </Route>
        </Route>
      </Routes>

      {/* Modal route — only when navigated from a background location. A null fallback keeps the
          background page visible while the modal chunk loads (no full-page blank). */}
      {background && (
        <Suspense fallback={null}>
          <Routes>
            <Route path="/cards/:cardNumber" element={<CardModal />} />
          </Routes>
        </Suspense>
      )}

      {/* Member login/register popup — summoned from the header (and route guards later). */}
      <LoginModal />

      {/* Server-outage veil — topmost, covers every route. */}
      <MaintenanceOverlay />
      </KeywordGlossaryProvider>
      </DeckSyncProvider>
    </AuthProvider>
  );
}
