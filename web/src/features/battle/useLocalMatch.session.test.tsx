// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { QueryClient, QueryClientProvider, onlineManager } from '@tanstack/react-query';
import { beforeEach, afterEach, expect, it, vi } from 'vitest';
import type { MatchState } from '../../types';
vi.mock('react-i18next', () => ({ useTranslation: () => ({ t: (k: string) => k, i18n: { language: 'en' } }) }));
vi.mock('../auth/AuthProvider', () => ({ useAuth: () => ({ token: null }) }));
vi.mock('../../api/client', () => ({ getMatchState: vi.fn(), getMatchLog: vi.fn(), postAction: vi.fn(), postAnswer: vi.fn(), postConcede: vi.fn() }));
import { getMatchState, getMatchLog, postAction, postAnswer, postConcede } from '../../api/client';
import { useLocalMatch, type LocalMatch } from './useLocalMatch';
let root: Root, host: HTMLDivElement, qc: QueryClient, ui: LocalMatch;
const state = (id: string, memory = 1): MatchState => ({ match_id: id, to_act: 0, view: { viewer: 0, turn: 0, phase: 'Main', memory, players: [{}, {}] }, cards: {}, legal_actions: [], decision: null, events: [], board_seq: 1, board_base_seq: 0, board_deltas: [] } as unknown as MatchState);
function Harness({ id }: {
    id: string;
}) { ui = useLocalMatch(id); return <div data-match={ui.state?.match_id} data-memory={ui.state?.view.memory} data-pending={ui.pending}/>; }
async function render(id: string) { await act(async () => { root.render(<QueryClientProvider client={qc}><Harness id={id}/></QueryClientProvider>); }); await act(async () => { await vi.advanceTimersByTimeAsync(10); }); }
beforeEach(() => { vi.useFakeTimers(); vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true); vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener() { }, removeEventListener() { } })); vi.mocked(getMatchState).mockImplementation(async (id) => state(id)); vi.mocked(getMatchLog).mockResolvedValue({ viewer: 0, cards: {}, entries: [] }); qc = new QueryClient({ defaultOptions: { queries: { retry: false, staleTime: Infinity, gcTime: Infinity } } }); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => root.unmount()); qc.clear(); host.remove(); vi.restoreAllMocks(); vi.unstubAllGlobals(); vi.useRealTimers(); });
it('control: an action reply updates its original match', async () => { let resolve!: (s: MatchState) => void; vi.mocked(postAction).mockImplementationOnce(() => new Promise(r => resolve = r)); await render('a'); await act(async () => ui.onAct('Pass')); await act(async () => { resolve(state('a', 5)); await vi.advanceTimersByTimeAsync(10); }); expect(ui.state?.match_id).toBe('a'); expect(ui.state?.view.memory).toBe(5); });
it('ignores an old action response after navigating to a different cached match', async () => { let resolve!: (s: MatchState) => void; vi.mocked(postAction).mockImplementationOnce(() => new Promise(r => resolve = r)); await render('a'); await act(async () => ui.onAct('Pass')); qc.setQueryData(['match', 'b', 'en'], state('b', 2)); await render('b'); expect(ui.state?.match_id).toBe('b'); await act(async () => { resolve(state('a', 5)); await vi.advanceTimersByTimeAsync(10); }); expect(ui.state?.match_id).toBe('b'); expect(ui.state?.view.memory).toBe(2); });
it('does not repopulate cache after the owning controller is unmounted', async () => { let resolve!: (s: MatchState) => void; vi.mocked(postAction).mockImplementationOnce(() => new Promise(r => resolve = r)); await render('a'); await act(async () => ui.onAct('Pass')); await act(async () => root.render(null)); qc.clear(); await act(async () => { resolve(state('a', 5)); await vi.advanceTimersByTimeAsync(10); }); expect(qc.getQueryData(['match', 'a', 'en'])).toBeUndefined(); });

it.each(["action", "answer", "concede"] as const)("does not send a queued %s after changing matches", async kind => {
    await render("a");
    const send = kind === "action" ? postAction : kind === "answer" ? postAnswer : postConcede;
    vi.mocked(send).mockReset();
    vi.mocked(send).mockResolvedValue(state("a", 5));
    onlineManager.setOnline(false);
    try {
        await act(async () => {
            if (kind === "action") ui.onAct("Pass");
            else if (kind === "answer") ui.onAnswer({ Number: 0 });
            else ui.concede(0);
            await vi.advanceTimersByTimeAsync(10);
        });
        expect(send).not.toHaveBeenCalled();
        expect(ui.pending).toBe(true);
        qc.setQueryData(["match", "b", "en"], state("b", 2));
        await render("b");
        expect(ui.pending).toBe(false);
        await act(async () => { onlineManager.setOnline(true); await vi.advanceTimersByTimeAsync(10); });
        expect(send).not.toHaveBeenCalled();
    } finally { onlineManager.setOnline(true); }
});
