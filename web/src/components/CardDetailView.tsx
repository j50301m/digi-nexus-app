import CardRevisionNote from "./CardRevisionNote";
import { useEffect, useRef, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { getCardDetail, imageUrl } from "../api/client";
import ZoomableImage from "./ZoomableImage";
import EffectText from "./EffectText";
import type { CardDetail, CardLocalizationDto, TextOrigin } from "../types";

/** Distinct languages present, in first-seen order. */
function languagesOf(card: CardDetail): string[] {
  const seen: string[] = [];
  for (const l of card.localizations) if (!seen.includes(l.language)) seen.push(l.language);
  return seen;
}

/** The alt-art prints for a language, sorted by parallel_id (base first). */
function artsOf(card: CardDetail, lang: string): CardLocalizationDto[] {
  return card.localizations
    .filter((l) => l.language === lang)
    .sort((a, b) => a.parallel_id - b.parallel_id);
}

/** Card detail body (data fetch + display). Shared by the full page and the modal. */
export default function CardDetailView({
  cardNumber,
  initialParallel = 0,
}: {
  cardNumber: string;
  initialParallel?: number;
}) {
  const { t, i18n } = useTranslation();

  const { data, isLoading, isError, error } = useQuery({
    queryKey: ["card", cardNumber],
    queryFn: () => getCardDetail(cardNumber),
  });

  // Which language's text to show (defaults to the UI locale) and which art.
  const [viewLang, setViewLang] = useState(i18n.language);
  const [parallel, setParallel] = useState(initialParallel);
  // Reset the chosen art only on an actual language change, not on first mount
  // (so the initial art from `?art=` survives).
  const mounted = useRef(false);
  useEffect(() => {
    if (!mounted.current) {
      mounted.current = true;
      return;
    }
    setViewLang(i18n.language);
    setParallel(0);
  }, [i18n.language]);

  if (isLoading) return <Centered>{t("detail.loading")}</Centered>;
  if (isError) {
    const msg =
      (error as Error).message === "not_found" ? t("detail.notFound") : t("detail.error");
    return <Centered>{msg}</Centered>;
  }
  if (!data) return <Centered>{t("detail.notFound")}</Centered>;

  const langs = languagesOf(data);
  // Effective language: requested, else English, else whatever exists.
  const lang = langs.includes(viewLang) ? viewLang : langs.includes("en") ? "en" : langs[0];
  const arts = artsOf(data, lang);
  const loc = arts.find((a) => a.parallel_id === parallel) ?? arts[0];
  const img = loc?.image_path;

  return (
    <div className="grid gap-6 md:grid-cols-[260px_1fr]">
      <div className="mx-auto w-full max-w-[260px]">
        {img ? (
          <ZoomableImage src={imageUrl(img)} alt={loc?.name} />
        ) : (
          <div className="flex aspect-[5/7] w-full items-center justify-center rounded-lg bg-surface-raised text-fg-muted">
            —
          </div>
        )}

        {/* artwork switcher — only when this language has alt-arts */}
        {arts.length > 1 && (
          <div className="mt-2">
            <div className="text-xs font-semibold text-fg-muted">{t("detail.artwork")}</div>
            <div className="mt-1 flex flex-wrap gap-1">
              {arts.map((a) => (
                <button
                  key={a.parallel_id}
                  onClick={() => setParallel(a.parallel_id)}
                  className={`chip ${loc?.parallel_id === a.parallel_id ? "chip-active" : ""}`}
                >
                  {a.parallel_id === 0 ? "P0" : `P${a.parallel_id}`}
                </button>
              ))}
            </div>
          </div>
        )}
      </div>

      <div className="min-w-0">
        <div className="font-mono text-sm text-fg-muted">
          {data.card_number}
          {loc && loc.parallel_id > 0 ? ` P${loc.parallel_id}` : ""}
        </div>
        <h1 className="text-2xl font-bold">{loc?.name ?? data.card_number}</h1>

        {/* language tabs */}
        <div className="mt-2 flex flex-wrap gap-1">
          {langs.map((l) => (
            <button
              key={l}
              onClick={() => {
                setViewLang(l);
                setParallel(0);
              }}
              className={`chip ${lang === l ? "chip-active" : ""}`}
            >
              {l}
            </button>
          ))}
        </div>

        <dl className="mt-4 grid grid-cols-2 gap-x-4 gap-y-1 text-sm">
          <Field label={t("detail.type")} value={data.card_type} />
          <Field label={t("detail.level")} value={data.level} />
          <Field label={t("detail.dp")} value={data.dp} />
          <Field label={t("detail.cost")} value={data.play_cost} />
          <Field label={t("detail.form")} value={data.form} />
          <Field label={t("detail.attribute")} value={data.attribute} />
          <Field label={t("detail.rarity")} value={loc?.rarity} />
          <Field label="Color" value={data.colors.join(" / ")} />
          <Field label="Type" value={loc?.digi_types?.join(" / ")} />
        </dl>

        <Effect label={t("detail.effect")} text={loc?.effect} origin={loc?.text_origins?.effect} />
        {loc?.effect && <CardRevisionNote note={loc.effect_note} />}
        <Effect label={t("detail.inherited")} text={loc?.inherited_effect} origin={loc?.text_origins?.inherited_effect} />
        <Effect label={t("detail.security")} text={loc?.security_effect} origin={loc?.text_origins?.security_effect} />
      </div>
    </div>
  );
}

function Centered({ children }: { children: React.ReactNode }) {
  return <div className="py-16 text-center text-fg-muted">{children}</div>;
}

function Field({ label, value }: { label: string; value?: string | number | null }) {
  if (value == null || value === "") return null;
  return (
    <div className="flex gap-1">
      <dt className="text-fg-muted">{label}:</dt>
      <dd className="font-medium capitalize">{value}</dd>
    </div>
  );
}

function Effect({ label, text, origin }: { label: string; text?: string | null; origin?: TextOrigin }) {
  if (!text) return null;
  return (
    <div className="mt-3">
      <div className="text-xs font-semibold text-fg-muted">{label}</div>
      {/* Reuse the battle EffectText so bracketed [timing] / ＜keyword＞ tags read as highlighted
          tags here too — same printed-effect presentation across detail + battle. */}
      <p className="whitespace-pre-line text-sm leading-relaxed">
        <EffectText text={text} origin={origin} />
      </p>
    </div>
  );
}
