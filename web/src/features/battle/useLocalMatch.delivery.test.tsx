// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { beforeEach, afterEach, expect, it, vi } from 'vitest';
import { buildMockState, FALLBACK_CARDS, FALLBACK_NUMS } from '../../test/fixtures/battle';
import type { MatchState } from '../../types';
vi.mock('react-i18next', () => ({ useTranslation: () => ({ t: (k: string) => k, i18n: { language: 'en' } }) }));
vi.mock('react-router-dom', () => ({ Link: () => null }));
vi.mock('../auth/AuthProvider', () => ({ useAuth: () => ({ token: null }) }));
vi.mock('../../api/client', () => ({ getMatchState: vi.fn(), getMatchLog: vi.fn(), postAction: vi.fn(), postAnswer: vi.fn(), postConcede: vi.fn() }));
vi.mock('./GameLog', () => ({ default: () => null }));
vi.mock('./EventSpotlight', () => ({ default: () => null }));
vi.mock('./DecisionModal', () => ({ default: () => null }));
vi.mock('./HoverDetail', () => ({ BattleHoverProvider: ({ children }: {
        children: unknown;
    }) => children }));
vi.mock('./BattleTable', () => ({ handCountOf: () => 0, default: ({ state, presentationJobs }: {
        state: MatchState;
        presentationJobs: unknown[];
    }) => <div data-testid="board" data-memory={state.view.memory} data-jobs={presentationJobs.length}/> }));
import { getMatchState, getMatchLog, postAction } from '../../api/client';
import { useLocalMatch, type LocalMatch } from './useLocalMatch';
import MatchView from './MatchView';
let ui: LocalMatch | null = null, clock = 1000;
let root: Root, host: HTMLDivElement, qc: QueryClient;
const initial = (): MatchState => ({ ...buildMockState(FALLBACK_NUMS, FALLBACK_CARDS, 'board'), match_id: 'audit', board_seq: 1, board_base_seq: 0, board_deltas: [], events: [], decision: null });
function Harness() { const local = useLocalMatch('audit'); ui = local; return local.state ? <MatchView controller={local} state={local.state} standalone/> : null; }
const tick = () => act(async () => { await new Promise(r => setTimeout(r, 1)); });
beforeEach(() => {
    vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true);
    vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener() { }, removeEventListener() { } }));
    vi.spyOn(Date, 'now').mockImplementation(() => clock);
    clock = 1000;
    vi.mocked(getMatchState).mockResolvedValue(initial());
    vi.mocked(getMatchLog).mockResolvedValue({ viewer: 0, cards: {}, entries: [] });
    qc = new QueryClient({ defaultOptions: { queries: { retry: false, staleTime: Infinity, gcTime: Infinity } } });
    host = document.createElement('div');
    document.body.append(host);
    root = createRoot(host);
});
afterEach(() => { act(() => root.unmount()); qc.clear(); host.remove(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
async function run(nextClock: number) {
    await act(async () => root.render(<QueryClientProvider client={qc}><Harness /></QueryClientProvider>));
    await tick();
    await tick();
    const prior = ui!.nonce;
    const current = initial();
    current.view.memory = 4;
    current.board_seq = 2;
    current.board_base_seq = 1;
    current.events = [{ MemoryChanged: { to: 4 } }];
    vi.mocked(postAction).mockResolvedValue(current);
    clock = nextClock;
    await act(async () => ui!.onAct('Pass'));
    await tick();
    await tick();
    expect(ui!.state?.view.memory).toBe(4);
    return { prior, nonce: ui!.nonce, memory: host.querySelector('[data-testid="board"]')?.getAttribute('data-memory'), jobs: host.querySelector('[data-testid="board"]')?.getAttribute('data-jobs') };
}
it('control: a later wall-clock timestamp releases the new board immediately', async () => { const result = await run(1001); expect(result.memory).toBe('4'); });
it('does not freeze a legitimate reply arriving in the same wall-clock millisecond', async () => { const result = await run(1000); expect(result.memory).toBe('4'); });
