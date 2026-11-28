import type { ReactNode } from "react";
import type { Option } from "./OptionCard";

/** Source sections change presentation only; option values and selection constraints stay intact. */
export default function OptionGrid({ options, children }: { options: Option[]; children: (option: Option) => ReactNode }) {
  const groups = new Map<string, { title?: string; options: Option[] }>();
  for (const option of options) {
    const key = option.source?.key ?? "ungrouped";
    const group = groups.get(key) ?? { title: option.source?.title, options: [] };
    group.options.push(option);
    groups.set(key, group);
  }
  return <>{[...groups].map(([key, group]) => group.title ? (
    <section key={key} className="pick-section" aria-label={group.title}>
      <header className="pick-section__head"><span className="pick-section__title normal-case">{group.title}</span></header>
      <div className="opts">{group.options.map(children)}</div>
    </section>
  ) : <div key={key} className="opts">{group.options.map(children)}</div>)}</>;
}
