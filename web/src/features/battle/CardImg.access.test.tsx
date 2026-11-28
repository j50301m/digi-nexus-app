// @vitest-environment jsdom
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import CardImg from '../../features/battle/CardImg';
import { clearDown, getDown } from '../../lib/maintenance';
let host: HTMLDivElement, root: Root;
beforeEach(() => { vi.useFakeTimers(); vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true); host = document.createElement('div'); document.body.append(host); root = createRoot(host); });
afterEach(() => { act(() => { clearDown(); root.unmount(); }); host.remove(); vi.unstubAllGlobals(); vi.useRealTimers(); });
async function failImage() { await act(async () => root.render(<CardImg number="sample" cards={{ sample: { name: 'Sample', card_type: 'Digimon', colors: [], image_path: 'cards/sample.png' } }}/>)); await act(async () => host.querySelector('img')!.dispatchEvent(new Event('error'))); }
it('an image-only Access failure discovers the verification gate', async () => { const request = vi.fn().mockResolvedValue(new Response(null, { status: 401, headers: { 'x-diginexus-gateway-auth': 'required' } })); vi.stubGlobal('fetch', request); await failImage(); expect(getDown()).toBe('verification'); });
it('control: an ordinary missing image does not become a site outage', async () => { vi.stubGlobal('fetch', vi.fn().mockResolvedValue(Response.json({ status: 'ok' }))); await failImage(); expect(getDown()).toBeNull(); expect(host.querySelector('img')).toBeNull(); });
