// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { QueryClient, QueryClientProvider, useQuery } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { AuthProvider, useAuth, type AuthState } from "./AuthProvider";
import UserMenu from "./UserMenu";
import { AuthApiError, deleteAccount, getMe, login as loginApi, register as registerApi } from "../../api/auth";
vi.mock("react-i18next",()=>({useTranslation:()=>({t:(key:string)=>key,i18n:{language:"en"}})}));
vi.mock("../../api/auth",async original=>({...await original<typeof import("../../api/auth")>(),getMe:vi.fn(),deleteAccount:vi.fn(),login:vi.fn(),register:vi.fn()}));
let auth: AuthState;
function Probe(){auth=useAuth();return <span>{auth.user?.display_name??"signed out"}</span>;}
Object.assign(globalThis, { IS_REACT_ACT_ENVIRONMENT: true });

let host:HTMLDivElement;let root:Root;let cache:QueryClient;
beforeEach(()=>{vi.clearAllMocks();localStorage.clear();localStorage.setItem("dtcg.jwt","session-A");host=document.createElement("div");document.body.append(host);root=createRoot(host);cache=new QueryClient({defaultOptions:{queries:{retry:false}}});});
afterEach(async()=>{await act(async()=>root.unmount());cache.clear();host.remove();vi.restoreAllMocks();});
async function mount(){await act(async()=>root.render(<QueryClientProvider client={cache}><AuthProvider><Probe/></AuthProvider></QueryClientProvider>));}
async function switchTo(token:string|null){await act(async()=>{if(token)localStorage.setItem("dtcg.jwt",token);else localStorage.removeItem("dtcg.jwt");window.dispatchEvent(new StorageEvent("storage",{key:"dtcg.jwt",newValue:token}));});}

it("clears names and replay caches when another tab removes the session",async()=>{
 vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});await mount();
 cache.setQueryData(["replay","private","en"],{player0_name:"A"});
 await switchTo(null);expect(auth.token).toBeNull();expect(auth.user).toBeNull();expect(cache.getQueryData(["replay","private","en"])).toBeUndefined();
});
it("an old refresh failure cannot sign out the replacement session",async()=>{
 vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});await mount();
 let reject:(reason:unknown)=>void=()=>{};vi.mocked(getMe).mockImplementationOnce(()=>new Promise((_,r)=>{reject=r;}));
 let refreshing:Promise<void>;await act(async()=>{refreshing=auth.refreshMe();});
 vi.mocked(getMe).mockResolvedValue({email:"b@example.test",display_name:"B",email_verified:true});await switchTo("session-B");
 await act(async()=>{reject(new AuthApiError(401,"unauthorized"));await refreshing;});
 expect(auth.token).toBe("session-B");expect(auth.user?.display_name).toBe("B");expect(localStorage.getItem("dtcg.jwt")).toBe("session-B");
});
it("a deletion acknowledgement for an old session cannot sign out the new account",async()=>{
 vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});await mount();
 const oldLogout=auth.logout;await switchTo("session-B");
 await act(async()=>expect(oldLogout("session-A")).toBe(false));expect(auth.token).toBe("session-B");
});


it("removes a mounted replay's old name when another tab deletes the account", async () => {
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});
  let erased = false;
  function ReplayProbe() {
    const query = useQuery({ queryKey:["replay","owned","en"], queryFn: async () => {
      if (erased) throw new Error("not found");
      return { name: "A saved replay" };
    }});
    return <p>{query.data?.name ?? "no saved replay"}</p>;
  }
  await act(async () => root.render(<QueryClientProvider client={cache}><AuthProvider><Probe/><ReplayProbe/></AuthProvider></QueryClientProvider>));
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
  expect(host.textContent).toContain("A saved replay");
  erased = true;
  await switchTo(null);
  await act(async () => { await new Promise(resolve => setTimeout(resolve, 0)); });
  expect(host.textContent).not.toContain("A saved replay");
});


it("shows deletion success and removes the account menu through the real provider", async () => {
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"Former member",email_verified:true});
  vi.mocked(deleteAccount).mockResolvedValue({deleted:true});
  await act(async () => root.render(<QueryClientProvider client={cache}><AuthProvider><Probe/><UserMenu/></AuthProvider></QueryClientProvider>));
  await act(async () => host.querySelector<HTMLButtonElement>('button[aria-label="auth.accountMenu"]')!.click());
  await act(async () => Array.from(host.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')).find(button => button.textContent === "auth.accountSettings")!.click());
  const section=host.querySelector<HTMLElement>('section[aria-labelledby="delete-account-title"]')!;
  const password=section.querySelector<HTMLInputElement>('input[type="password"]')!;
  await act(async () => { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"value")!.set!.call(password,"public-password");password.dispatchEvent(new Event("input",{bubbles:true})); });
  await act(async () => section.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click());
  await act(async () => section.querySelector('form')!.dispatchEvent(new Event("submit",{bubbles:true,cancelable:true})));
  expect(deleteAccount).toHaveBeenCalledWith("session-A","public-password");
  expect(host.querySelector('[role="status"]')?.textContent).toBe("auth.delete.success");
  expect(host.textContent).not.toContain("Former member");expect(auth.user).toBeNull();expect(auth.token).toBeNull();
});


it.each(["register", "login"])("a stale %s response cannot replace a newer account", async kind => {
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});
  await mount();
  let finish!: (value: { token: string; verification_mail: "sent" }) => void;
  const result = new Promise<{ token: string; verification_mail: "sent" }>(resolve => { finish = resolve; });
  if (kind === "register") vi.mocked(registerApi).mockReturnValueOnce(result);
  else vi.mocked(loginApi).mockReturnValueOnce(result);
  let pending!: Promise<unknown>;
  act(() => { pending = (kind === "register" ? auth.register("old@example.test","password","Old") : auth.login("old@example.test","password")).catch(error => error); });
  await switchTo("session-B");
  await act(async () => { finish({token:"stale-session",verification_mail:"sent"}); expect(await pending).toMatchObject({ message:"session_changed" }); });
  expect(auth.token).toBe("session-B");
  expect(localStorage.getItem("dtcg.jwt")).toBe("session-B");
});

it("refreshes verification on returning from the email tab without reloading drafts", async () => {
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:false});
  await mount(); expect(auth.user?.email_verified).toBe(false);
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});
  vi.spyOn(document,"visibilityState","get").mockReturnValue("visible");
  await act(async () => { window.dispatchEvent(new Event("focus")); });
  expect(auth.user?.email_verified).toBe(true);
  expect(auth.token).toBe("session-A");
});

it("a late profile response cannot undo newer verification", async () => {
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:false});
  await mount();
  let finish!: (value: Awaited<ReturnType<typeof getMe>>) => void;
  vi.mocked(getMe).mockImplementationOnce(() => new Promise(resolve => { finish = resolve; }));
  let older!: Promise<void>;
  act(() => { older=auth.refreshMe(); });
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});
  await act(async () => { await auth.refreshMe(); });
  await act(async () => { finish({email:"a@example.test",display_name:"A",email_verified:false}); await older; });
  expect(auth.user?.email_verified).toBe(true);
});


it("retains the member session and cached edits when site access needs verification", async () => {
  const { SiteAccessRequired } = await import("../../lib/serverError");
  vi.mocked(getMe).mockResolvedValue({email:"a@example.test",display_name:"A",email_verified:true});
  await mount();
  cache.setQueryData(["deck", "draft"], {name:"unsaved draft"});
  vi.mocked(getMe).mockRejectedValueOnce(new SiteAccessRequired());
  await act(async () => { await auth.refreshMe(); });
  expect(auth.token).toBe("session-A");
  expect(localStorage.getItem("dtcg.jwt")).toBe("session-A");
  expect(cache.getQueryData(["deck", "draft"])).toEqual({name:"unsaved draft"});
});
