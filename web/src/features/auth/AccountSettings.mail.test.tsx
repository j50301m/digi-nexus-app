// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { beforeEach, afterEach, expect, it, vi } from "vitest";
import i18n from "../../i18n";
import { updateMe } from "../../api/auth";
import AccountSettings from "./AccountSettings";
const refreshMe = vi.fn();
vi.mock("./AuthProvider", () => ({ useAuth: () => ({ token: "fixture-session", user: { email: "old@example.test", display_name: "Fixture", email_verified: true }, refreshMe }) }));
vi.mock("../../api/auth", async original => ({ ...await original<typeof import("../../api/auth")>(), updateMe: vi.fn() }));
let host: HTMLDivElement; let root: Root;
beforeEach(async () => {
  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  vi.clearAllMocks(); await i18n.changeLanguage("en");
  host=document.createElement("div");document.body.append(host);root=createRoot(host);
});
afterEach(() => { act(() => root.unmount()); host.remove(); vi.unstubAllGlobals(); });
it.each(["unavailable", "rate_limited"] as const)("reports email update success separately from %s mail", async verification_mail => {
  vi.mocked(updateMe).mockResolvedValue({email:"new@example.test",display_name:"Fixture",email_verified:false,verification_mail});
  act(() => root.render(<AccountSettings onClose={() => {}} onDeleted={() => {}} />));
  const setter=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,"value")!.set!;
  for (const [id,value] of [["as-email","new@example.test"],["as-email-pw","public-password"]]) {
    act(() => { const input=host.querySelector<HTMLInputElement>(`#${id}`)!;setter.call(input,value);input.dispatchEvent(new Event("input",{bubbles:true})); });
  }
  await act(async () => { host.querySelector("#as-email")!.closest("form")!.dispatchEvent(new Event("submit",{bubbles:true,cancelable:true})); });
  expect(host.textContent).toContain(i18n.t("auth.emailUpdatedMailPending"));
  expect(updateMe).toHaveBeenCalledWith("fixture-session",{change:"email",current_password:"public-password",email:"new@example.test"},"en");
});
