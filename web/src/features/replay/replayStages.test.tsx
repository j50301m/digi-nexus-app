// @vitest-environment jsdom
import recorded from "../../test/fixtures/presentationReplay.json";
import { SEAT_SWAP_SETTLE_MS } from "../battle/presentedView";
import { act } from 'react';
import { createRoot,type Root } from 'react-dom/client';
import { QueryClient,QueryClientProvider } from '@tanstack/react-query';
import { beforeEach,afterEach,expect,it,vi } from 'vitest';
import type { MatchState,ReplayDetail,ClientEvent } from '../../types';
import type { PresentationCue } from '../../features/battle/presentationPlan';
import { buildMockState,FALLBACK_NUMS,FALLBACK_CARDS } from '../../test/fixtures/battle';
import { boardHash } from '../../features/battle/boardDelta';
const locale=vi.hoisted(()=>({language:'en'}));
vi.mock('react-i18next',()=>({useTranslation:()=>({t:(k:string)=>k,i18n:locale})}));
vi.mock('react-router-dom',()=>({Link:()=>null}));
vi.mock('../../api/replays',()=>({getReplay:vi.fn()}));
vi.mock('../../features/battle/GameLog',()=>({default:()=>null}));
vi.mock('../../features/battle/EventSpotlight',()=>({default:()=>null}));
vi.mock('../../features/battle/DecisionModal',()=>({default:()=>null}));
vi.mock('../../features/battle/HoverDetail',()=>({BattleHoverProvider:({children}:{children:unknown})=>children}));
const captures=vi.hoisted(()=>({jobs:[] as PresentationCue[],complete:((_id:number)=>{}),catchingUp:false,viewer:0}));
vi.mock('../../features/battle/BattleTable',()=>({handCountOf:()=>0,default:({state,presentationJobs,onPresentationComplete,boardCatchingUp}:{state:MatchState,presentationJobs:PresentationCue[],onPresentationComplete:(id:number)=>void,boardCatchingUp:boolean})=>{captures.viewer=state.view.viewer;captures.catchingUp=boardCatchingUp;captures.jobs=presentationJobs;captures.complete=onPresentationComplete;return <div data-memory={state.view.memory} data-jobs={presentationJobs.map(j=>j.id).join(',')}/>;}}));
import { getReplay } from '../../api/replays';
import { useReplay,type ReplayUi } from './useReplay';
import ReplayPlayer from './ReplayPlayer';
let reducedMotion = false;
let motionListeners = new Set<() => void>();
let host:HTMLDivElement,root:Root,qc:QueryClient,ui:ReplayUi;
function Harness(){ui=useReplay('r');return <ReplayPlayer ui={ui}/>;}
const drawn = (): ClientEvent => ({ Drew: { player: 0, n: 1 } });
function detail():ReplayDetail{
 const view=buildMockState(FALLBACK_NUMS,FALLBACK_CARDS,'board').view;
 const before={...view,memory:1};const middle={...view,memory:2};const final={...view,memory:3};
 return {id:'r',player0_name:'A',player1_name:'B',winner:null,created_at:0,first:0,cards:FALLBACK_CARDS,frames:[{seq:0,turn_count:5,actor:0,action:null,board:before,events:[]},{seq:1,turn_count:5,actor:0,action:null,board:final,events:[drawn(),drawn()],boards:[{events_len:1,kind:'Settled',patch:{set:middle},board_hash:boardHash(middle)}]},{seq:2,turn_count:5,actor:0,action:null,board:final,events:[]}]};
}
beforeEach(()=>{reducedMotion=false;motionListeners=new Set();locale.language='en';vi.useFakeTimers();vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT',true);vi.stubGlobal('matchMedia',()=>({get matches(){return reducedMotion;},addEventListener(_event:string,cb:()=>void){motionListeners.add(cb);},removeEventListener(_event:string,cb:()=>void){motionListeners.delete(cb);}}));vi.mocked(getReplay).mockResolvedValue(detail());qc=new QueryClient({defaultOptions:{queries:{retry:false,gcTime:Infinity,staleTime:Infinity}}});host=document.createElement('div');document.body.append(host);root=createRoot(host);});
afterEach(()=>{act(()=>root.unmount());qc.clear();host.remove();vi.restoreAllMocks();vi.unstubAllGlobals();vi.useRealTimers();});
async function begin(){await act(async()=>root.render(<QueryClientProvider client={qc}><Harness/></QueryClientProvider>));await act(async()=>{await vi.advanceTimersByTimeAsync(10);});await act(async()=>ui.togglePlay());expect(ui.cursor).toBe(1);expect(captures.jobs).toHaveLength(1);return captures.jobs[0].id;}
it('control: completing the current stage starts the next while playing',async()=>{const first=await begin();await act(async()=>captures.complete(first));expect(captures.jobs).toHaveLength(1);expect(captures.jobs[0].id).not.toBe(first);expect(host.querySelector('[data-memory]')?.getAttribute('data-memory')).toBe('2');});
it('new agreed behavior: pause lets the current stage settle but does not start the next stage',async()=>{const first=await begin();await act(async()=>ui.togglePlay());expect(ui.playing).toBe(false);await act(async()=>captures.complete(first));expect(host.querySelector('[data-memory]')?.getAttribute('data-memory')).toBe('2');expect(captures.jobs).toHaveLength(0);});


it("stays paused past the safety deadline and resumes the next stage", async () => {
 const first = await begin();
 await act(async () => ui.togglePlay());
 await act(async () => captures.complete(first));
 await act(async () => { await vi.advanceTimersByTimeAsync(20000); });
 expect(ui.cursor).toBe(1);
 expect(captures.jobs).toHaveLength(0);
 expect(host.querySelector('[data-memory]')?.getAttribute('data-memory')).toBe('2');
 await act(async () => ui.togglePlay());
 expect(captures.jobs).toHaveLength(1);
 await act(async () => captures.complete(captures.jobs[0].id));
 expect(ui.cursor).toBe(2);
});

it("flipping during a stage preserves the cursor and unplayed stages", async () => {
 const first = await begin();
 await act(async () => ui.toggleFlip());
 expect(ui.flipped).toBe(true);
 expect(ui.cursor).toBe(1);
 expect(captures.viewer).toBe(0);
 expect(captures.jobs[0].id).toBe(first);
 await act(async () => captures.complete(first));
 expect(ui.cursor).toBe(1);
 expect(captures.viewer).toBe(1);
 expect(captures.jobs).toHaveLength(1);
 expect(captures.jobs[0].id).not.toBe(first);
});
it("flipping at a paused boundary does not resume playback", async () => {
 const first = await begin();
 await act(async () => ui.togglePlay());
 await act(async () => captures.complete(first));
 await act(async () => ui.toggleFlip());
 expect(ui.cursor).toBe(1);
 expect(captures.viewer).toBe(1);
 expect(captures.jobs).toHaveLength(0);
 expect(ui.playing).toBe(false);
});
it.each([false, true])("adopts cached translated metadata without replaying stages (paused=%s)", async paused => {
 const first = await begin();
 if (paused) await act(async () => ui.togglePlay());
 qc.setQueryData(['replay','r','ja'], detail());
 await act(async () => { locale.language='ja';root.render(<QueryClientProvider client={qc}><Harness/></QueryClientProvider>); });
 expect(captures.jobs[0].id).toBe(first);
 await act(async () => captures.complete(first));
 if (paused) {
   expect(captures.jobs).toHaveLength(0);
   await act(async () => ui.togglePlay());
 }
 expect(captures.jobs).toHaveLength(1);
 await act(async () => captures.complete(captures.jobs[0].id));
 expect(ui.cursor).toBe(2);
 expect(captures.catchingUp).toBe(false);
});

it("keeps a paused boundary intact when reduced motion is enabled", async () => {
 const first = await begin();
 await act(async () => ui.togglePlay());
 await act(async () => captures.complete(first));
 await act(async () => { reducedMotion = true; motionListeners.forEach(cb => cb()); });
 expect(host.querySelector('[data-memory]')?.getAttribute('data-memory')).toBe('2');
 expect(ui.cursor).toBe(1);
 expect(captures.jobs).toHaveLength(0);
});
it.each([false, true])("finishes the verified recorded timeline without safety recovery (flipped=%s)", async flipped => {
 const replay: ReplayDetail = JSON.parse(JSON.stringify(recorded));
 vi.mocked(getReplay).mockResolvedValue(replay);
 await act(async () => root.render(<QueryClientProvider client={qc}><Harness/></QueryClientProvider>));
 await act(async () => { await vi.advanceTimersByTimeAsync(10); });
 if (flipped) await act(async () => ui.toggleFlip());
 await act(async () => ui.togglePlay());
 const bound = replay.frames.reduce((n, frame) => n + frame.events.length * 5 + 10, 0);
 let empty = 0;
 for (let i = 0; i < bound && (ui.cursor < ui.frameCount - 1 || captures.jobs.length); i++) {
   if (captures.jobs.length) {
     await act(async () => captures.complete(captures.jobs[0].id));
     empty = 0;
   } else {
     await act(async () => { await vi.advanceTimersByTimeAsync(SEAT_SWAP_SETTLE_MS + 1); });
     if (++empty > 2) break;
   }
 }
 expect(ui.cursor).toBe(ui.frameCount - 1);
 expect(captures.jobs).toHaveLength(0);
 expect(captures.catchingUp).toBe(false);
});
it.each([false, true])("shows the verdict from the displayed perspective (flipped=%s)", async flipped => {
 const replay = detail(); replay.winner = 1;
 replay.frames[2].events = [{ MemoryChanged: { to: 3 } }];
 vi.mocked(getReplay).mockResolvedValue(replay);
 const first = await begin();
 if (flipped) await act(async () => ui.toggleFlip());
 await act(async () => captures.complete(first));
 await act(async () => captures.complete(captures.jobs[0].id));
 const verdict = captures.jobs.find(cue => cue.kind === "cutin");
 expect(verdict?.kind === "cutin" ? verdict.fire.key : null).toBe(flipped ? "victory" : "defeat");
});
