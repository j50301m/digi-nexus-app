import { useTranslation } from "react-i18next";
import type { CardRevision, TextOrigin } from "../types";

export default function CardRevisionNote({ note, origin, interactive = true }: {
  note?: CardRevision | null;
  origin?: TextOrigin | null;
  interactive?: boolean;
}) {
  const { t } = useTranslation();
  const translation = origin?.kind === "unofficial_translation" ? origin : null;
  if (!note && !translation) return null;
  return (
    <span className="mt-2 block text-sm font-normal leading-relaxed text-fg-muted">
      <span className="font-medium text-fg">{translation ? t("cardRevision.unofficialTranslation") : t("cardRevision.label")}</span>{" "}
      {note && t(`cardRevision.${note.kind}`)}
      {interactive && <> <a className="rounded underline underline-offset-2 hover:text-fg focus-visible:ring-2 focus-visible:ring-accent"
        href={translation?.reference.source_url ?? note?.source_url} target="_blank" rel="noreferrer">{t(translation ? "cardRevision.officialSource" : "cardRevision.source")}</a></>}
    </span>
  );
}
