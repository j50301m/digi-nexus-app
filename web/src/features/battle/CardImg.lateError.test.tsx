// @vitest-environment jsdom
import {act} from 'react';import {createRoot,type Root} from 'react-dom/client';import {beforeEach,afterEach,expect,it,vi} from 'vitest';
import CardImg from '../../features/battle/CardImg';import {clearDown,reportSiteAccessRequired,getDown} from '../../lib/maintenance';
let host:HTMLDivElement,root:Root;
beforeEach(()=>{vi.useFakeTimers();vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT',true);vi.stubGlobal('fetch',vi.fn().mockResolvedValue(Response.json({status:'ok'})));host=document.createElement('div');document.body.append(host);root=createRoot(host);});
afterEach(()=>{act(()=>{clearDown();root.unmount();});host.remove();vi.unstubAllGlobals();vi.useRealTimers();});
const mount=()=>act(async()=>root.render(<CardImg number='sample' cards={{sample:{name:'Sample',card_type:'Digimon',colors:[],image_path:'cards/sample.png'}}}/>));
it.each([true,false])('handles an error for an image request begun before recovery=%s',async before=>{
 if(before)await mount();await act(async()=>reportSiteAccessRequired());await act(async()=>clearDown());if(!before)await mount();
 const old=host.querySelector('img')!;const url=old.src;await act(async()=>old.dispatchEvent(new Event('error')));
 expect(getDown()).toBeNull();
 if(before){expect(host.querySelector('img')?.src).toBe(url);expect(host.querySelector('img')).not.toBe(old);}else expect(host.querySelector('img')).toBeNull();
});
