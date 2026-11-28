import { useTranslation } from "react-i18next";

export default function SearchDoc() {
  const { t } = useTranslation();
  return (
    <article>
      <h2 className="text-lg font-bold">{t("docs.search.title")}</h2>
      <p className="mt-2 text-sm text-fg-muted">{t("docs.search.intro")}</p>

      <Section title={t("docs.search.keyword.title")} body={t("docs.search.keyword.body")} />
      <Section title={t("docs.search.syntax.title")} body={t("docs.search.syntax.body")} />
      <Section title={t("docs.search.filters.title")} body={t("docs.search.filters.body")} />
      <Section title={t("docs.search.parallels.title")} body={t("docs.search.parallels.body")} />
      <Section title={t("docs.search.tips.title")} body={t("docs.search.tips.body")} />
    </article>
  );
}

function Section({ title, body }: { title: string; body: string }) {
  return (
    <section className="mt-5">
      <h3 className="text-sm font-semibold text-fg">{title}</h3>
      <p className="mt-1 whitespace-pre-line text-sm leading-relaxed text-fg-muted">{body}</p>
    </section>
  );
}
