import { createContext, useContext, type ReactNode } from "react";
import { createPortal } from "react-dom";

export const SettingsActionsContext = createContext<HTMLDivElement | null>(null);

/** Keep route-owned controls mounted when the header popover closes. */
export default function SettingsActions({ children }: { children: ReactNode }) {
  const target = useContext(SettingsActionsContext);
  return target ? createPortal(children, target) : children;
}
