// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, afterEach, expect, it, vi } from 'vitest';
import '../i18n';
import CardCell from '../components/CardCell';
import CardImg from '../features/battle/CardImg';
import { clearDown, reportSiteAccessRequired } from '../lib/maintenance';
let host: HTMLDivElement, root: Root;
beforeEach(() => { vi.stubGlobal("fetch", vi.fn().mockResolvedValue(Response.json({ status: "ok" }))); vi.useFakeTimers(); vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => { clearDown(); root.unmount(); }); host.remove(); vi.useRealTimers(); vi.unstubAllGlobals(); });
it.each(['battle', 'search'])('retries %s card images after the same successful site recovery', async (kind) => {
    await act(async () => root.render(<MemoryRouter>{kind === 'battle' ? <CardImg number='sample' cards={{ sample: { name: 'Sample', card_type: 'Digimon', colors: [], image_path: 'cards/sample.png' } }}/> : <CardCell card={{ id: 'sample', card_number: 'sample', card_type: 'Digimon', colors: [], langs: { en: { name: 'Sample', image_path: 'cards/sample.png', digi_types: [], arts: [] } } }}/>}</MemoryRouter>));
    const image = host.querySelector('img')!;
    const url = image.src;
    await act(async () => image.dispatchEvent(new Event('error')));
    expect(host.querySelector('img')).toBeNull();
    await act(async () => reportSiteAccessRequired());
    await act(async () => clearDown());
    expect(host.querySelector('img')?.src).toBe(url);
});
