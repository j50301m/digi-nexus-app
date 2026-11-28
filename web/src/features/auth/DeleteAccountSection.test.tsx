// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AuthState } from "./AuthProvider";
import { AuthApiError, deleteAccount } from "../../api/auth";
import DeleteAccountSection from "./DeleteAccountSection";
import en from "../../locales/en.json";
import ja from "../../locales/ja.json";
import hant from "../../locales/zh-Hant.json";
import hans from "../../locales/zh-Hans.json";

let locale = en;
vi.mock("react-i18next", () => ({ useTranslation: () => ({ t: (key: string) => key.split(".").reduce<unknown>((value, part) => value && typeof value === "object" ? Reflect.get(value, part) : undefined, locale) ?? key }) }));
vi.mock("../../api/auth", async (original) => ({ ...await original<typeof import("../../api/auth")>(), deleteAccount: vi.fn() }));
let token: string | null = "session-A";
const logout = vi.fn((expected?: string) => { if (expected !== undefined && expected !== token) return false; token = null; return true; });
const refreshMe = vi.fn();
const state: AuthState = { token: "session-A", user: { email:"test@example.test",display_name:"Test member",email_verified:true },restoring:false,login:vi.fn(),register:vi.fn(),logout,refreshMe,loginOpen:false,openLogin:vi.fn(),closeLogin:vi.fn() };
vi.mock("./AuthProvider", () => ({ useAuth: () => state }));

Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });

let host: HTMLDivElement;
let root: Root;
const onDeleted = vi.fn();
beforeEach(async () => { locale = en; token="session-A"; vi.clearAllMocks(); host=document.createElement("div");document.body.append(host);root=createRoot(host); await act(async()=>root.render(<DeleteAccountSection onDeleted={onDeleted}/>)); });
afterEach(async()=>{ await act(async()=>root.unmount()); host.remove(); });

async function fill() {
  const input=host.querySelector<HTMLInputElement>('input[type="password"]')!;
  await act(async()=>{ Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"value")!.set!.call(input,"current-password"); input.dispatchEvent(new Event("input",{bubbles:true})); });
  await act(async()=>host.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click());
}
async function submit() { await act(async()=>host.querySelector("form")!.dispatchEvent(new Event("submit",{bubbles:true,cancelable:true}))); }

it("requires password and explicit confirmation before an irreversible request",async()=>{
  expect(host.querySelector<HTMLButtonElement>('button[type="submit"]')!.disabled).toBe(true);
  await submit();expect(deleteAccount).not.toHaveBeenCalled();
  await fill();expect(host.querySelector<HTMLButtonElement>('button[type="submit"]')!.disabled).toBe(false);
  vi.mocked(deleteAccount).mockResolvedValue({deleted:true});await submit();
  expect(deleteAccount).toHaveBeenCalledWith("session-A","current-password");expect(logout).toHaveBeenCalledWith("session-A");expect(onDeleted).toHaveBeenCalledOnce();
});

describe.each([
  [new AuthApiError(401,"invalid_current_password"),()=>en.auth.error.wrongCurrentPassword],
  [new AuthApiError(409,"active_match"),()=>en.auth.delete.activeMatch],
  [new AuthApiError(503,"deletion_pending"),()=>en.auth.delete.pending],
  [new AuthApiError(503,"deletion_unconfirmed"),()=>en.auth.delete.error],
  [new Error("network lost"),()=>en.auth.delete.error],
] as const)("failed deletion",(error,text)=>{
  it("explains the outcome and keeps retry available without logging out",async()=>{
    vi.mocked(deleteAccount).mockRejectedValue(error);await fill();await submit();
    expect(host.querySelector('[role="alert"]')?.textContent).toBe(text());expect(logout).not.toHaveBeenCalled();expect(onDeleted).not.toHaveBeenCalled();
    expect(host.querySelector<HTMLButtonElement>('button[type="submit"]')!.disabled).toBe(false);
  });
});

it("does not log out a new session when an old deletion completes late",async()=>{
  let complete: (value:{deleted:boolean})=>void=()=>{};
  vi.mocked(deleteAccount).mockImplementation(()=>new Promise(resolve=>{complete=resolve;}));
  await fill();await submit();token="session-B";
  await act(async()=>complete({deleted:true}));expect(token).toBe("session-B");expect(onDeleted).not.toHaveBeenCalled();
});

it.each([en,ja,hant,hans])("shows the short deletion summary in every locale",async(copy)=>{
  locale=copy;await act(async()=>root.render(<DeleteAccountSection onDeleted={onDeleted}/>));
  expect(host.textContent).toContain(copy.auth.delete.consequences);
  expect(host.querySelector('input[type="password"]')?.getAttribute("autocomplete")).toBe("current-password");
});
