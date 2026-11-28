// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { beforeEach, afterEach, expect, it, vi } from 'vitest';
import type { MatchState } from '../../types';
vi.mock('react-i18next', () => ({ useTranslation: () => ({ t: (k: string) => k, i18n: { language: 'en' } }) }));
vi.mock('../../api/auth', async (original) => ({ ...await original<typeof import('../../api/auth')>(), getMe: vi.fn() }));
import { AuthProvider, useAuth, type AuthState } from '../auth/AuthProvider';
import { getMe } from '../../api/auth';
let auth: AuthState;
vi.mock('../../api/client', () => ({ getMatchState: vi.fn(), getMatchLog: vi.fn(), postAction: vi.fn(), postAnswer: vi.fn(), postConcede: vi.fn() }));
import { getMatchState, getMatchLog, postAction } from '../../api/client';
import { useLocalMatch, type LocalMatch } from './useLocalMatch';
let root: Root, host: HTMLDivElement, qc: QueryClient, ui: LocalMatch;
const state = (id: string, memory = 1): MatchState => ({ match_id: id, to_act: 0, view: { viewer: 0, turn: 0, phase: 'Main', memory, players: [{}, {}] }, cards: {}, legal_actions: [], decision: null, events: [], board_seq: 1, board_base_seq: 0, board_deltas: [] } as unknown as MatchState);
function Harness({ id }: {
    id: string;
}) { auth = useAuth(); ui = useLocalMatch(id); return <div data-match={ui.state?.match_id} data-memory={ui.state?.view.memory} data-pending={ui.pending}/>; }
async function render(id: string) { await act(async () => { root.render(<QueryClientProvider client={qc}><AuthProvider><Harness id={id}/></AuthProvider></QueryClientProvider>); }); await act(async () => { await vi.advanceTimersByTimeAsync(10); }); }
beforeEach(() => { vi.useFakeTimers(); vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true); vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener() { }, removeEventListener() { } })); vi.mocked(getMatchState).mockImplementation(async (id) => state(id)); vi.mocked(getMatchLog).mockResolvedValue({ viewer: 0, cards: {}, entries: [] }); qc = new QueryClient({ defaultOptions: { queries: { retry: false, staleTime: Infinity, gcTime: Infinity } } }); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); qc.clear(); host.remove(); vi.restoreAllMocks(); vi.unstubAllGlobals(); vi.useRealTimers(); });
it('keeps a new session clean when an old session action resolves late', async () => {
    localStorage.setItem('dtcg.jwt', 'session-A');
    vi.mocked(getMe).mockResolvedValue({ email: 'a@example.test', display_name: 'A', email_verified: true });
    let resolve!: (s: MatchState) => void;
    vi.mocked(postAction).mockImplementationOnce(() => new Promise(r => resolve = r));
    await render('a');
    expect(auth.token).toBe('session-A');
    await act(async () => ui.onAct('Pass'));
    vi.mocked(getMatchState).mockRejectedValue(new Error('unauthorized'));
    await act(async () => { auth.logout(); await vi.advanceTimersByTimeAsync(10); });
    expect(auth.token).toBeNull();
    expect(qc.getQueryData(['match', 'a', 'en'])).toBeUndefined();
    await act(async () => { resolve(state('a', 5)); await vi.advanceTimersByTimeAsync(10); });
    expect(qc.getQueryData(['match', 'a', 'en'])).toBeUndefined();
});
