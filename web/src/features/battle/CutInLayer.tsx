import { useEffect, useLayoutEffect, useRef, useState, type CSSProperties } from "react";
import { createPortal } from "react-dom";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { usePrefersReducedMotion } from "../../hooks/usePrefersReducedMotion";
import type { PresentationCue, CutInStyle } from "./presentationPlan";
import { trace } from "./presentationTrace";

type CutInCue = Extract<PresentationCue, { kind: "cutin" }>;

const SIDE_COLOR = {
  you: "ci--you",
  opp: "ci--opp",
  neutral: "ci--accent2",
} as const;

const KEY_COLOR: Record<string, string> = {
  victory: "ci--accent2",
  defeat: "ci--danger",
};

const STYLE_DUR: Record<CutInStyle, number> = {
  slash: 2050,
  impact: 2000,
  letter: 2150,
  glitch: 2000,
};
const BRISK_DUR_MS = 900;
const isPhaseKey = (key: string) => key === "breeding" || key === "main";
const isBrisk = (key: string) => isPhaseKey(key) || key === "attack";
const durFor = (key: string, style: CutInStyle) =>
  isBrisk(key) ? BRISK_DUR_MS : (STYLE_DUR[style] ?? STYLE_DUR.slash);
const IN_OUT_MS = { normal: 600, quick: 440 } as const;

/** Safety cap used by live/replay pacing when a background tab loses completion events. */
export const PRESENTATION_IDLE_CAP_MS = 9000;

interface Fire {
  id: number;
  key: string;
  style: CutInStyle;
  color: string;
}

/** Renderer for one runner-released cut-in cue. It owns only the cut-in's timer and reports
 * completion; queueing and cross-layer order live in the presentation runner. */
export default function CutInLayer({
  job,
  onComplete,
  onBusyChange,
  speed,
}: {
  job?: CutInCue | null;
  onComplete: (id: number) => void;
  onBusyChange?: (busy: boolean) => void;
  speed?: number;
}) {
  const { t } = useTranslation();
  const reduced = usePrefersReducedMotion();
  const spd = Math.max(speed ?? 1, 0.25);
  const anchorRef = useRef<HTMLSpanElement>(null);
  const timer = useRef<number | null>(null);
  const activeJob = useRef<number | null>(null);
  const onCompleteRef = useRef(onComplete);
  onCompleteRef.current = onComplete;
  const onBusyRef = useRef(onBusyChange);
  onBusyRef.current = onBusyChange;
  const [fire, setFire] = useState<Fire | null>(null);
  const [stageRect, setStageRect] = useState<{ x: number; y: number; w: number; h: number } | null>(null);
  const finish = (id: number) => {
    if (activeJob.current !== id) return;
    trace("cutin", `finish #${id}`);
    activeJob.current = null;
    if (timer.current != null) window.clearTimeout(timer.current);
    timer.current = null;
    setFire(null);
    setStageRect(null);
    onCompleteRef.current(id);
  };

  useLayoutEffect(() => {
    if (timer.current != null) window.clearTimeout(timer.current);
    timer.current = null;
    if (!job) {
      activeJob.current = null;
      setFire(null);
      setStageRect(null);
      onBusyRef.current?.(false);
      return;
    }
    if (reduced) {
      // Reset the visual state too: flipping reduced ON mid-animation must not leave the
      // previous cut-in's DOM frozen on screen while the queue moves on underneath it.
      activeJob.current = null;
      setFire(null);
      setStageRect(null);
      onBusyRef.current?.(false);
      onCompleteRef.current(job.id);
      return;
    }

    activeJob.current = job.id;
    trace("cutin", `start  #${job.id} ${job.fire.key}/${job.fire.side}`);
    onBusyRef.current?.(true);
    setFire({
      id: job.id,
      key: job.fire.key,
      style: job.fire.style,
      color: KEY_COLOR[job.fire.key] ?? SIDE_COLOR[job.fire.side],
    });
    const stage = anchorRef.current?.closest(".stage") as HTMLElement | null;
    if (stage) {
      const rect = stage.getBoundingClientRect();
      setStageRect({ x: rect.x, y: rect.y, w: rect.width, h: rect.height });
      if (job.fire.style === "impact") {
        stage.classList.remove("is-shake");
        void stage.offsetWidth;
        stage.classList.add("is-shake");
      }
    } else {
      setStageRect(null);
    }

    // Normal completion comes from the CSS animation itself. This timeout is only a watchdog
    // for a backgrounded tab or a lost animationend, so changing CSS duration cannot reorder
    // the next presentation cue.
    timer.current = window.setTimeout(() => {
      trace("cutin", `WATCHDOG #${job.id} — animationend never arrived (${PRESENTATION_IDLE_CAP_MS}ms)`);
      finish(job.id);
    }, PRESENTATION_IDLE_CAP_MS);
    return () => {
      if (timer.current != null) window.clearTimeout(timer.current);
      timer.current = null;
    };
  }, [job?.id, reduced, spd]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(
    () => () => {
      if (timer.current != null) window.clearTimeout(timer.current);
      onBusyRef.current?.(false);
    },
    [],
  );

  return (
    <>
      <span ref={anchorRef} className="hidden" aria-hidden="true" />
      {createPortal(
        <div
          className="cutin-layer"
          aria-hidden="true"
          style={
            (stageRect
              ? {
                  "--ci-x": `${stageRect.x}px`,
                  "--ci-y": `${stageRect.y}px`,
                  "--ci-w": `${stageRect.w}px`,
                  "--ci-h": `${stageRect.h}px`,
                }
              : undefined) as CSSProperties | undefined
          }
        >
          {fire && <CutIn key={fire.id} fire={fire} t={t} speed={spd} onComplete={() => finish(fire.id)} />}
        </div>,
        document.body,
      )}
    </>
  );
}

function CutIn({
  fire,
  t,
  speed,
  onComplete,
}: {
  fire: Fire;
  t: TFunction;
  speed: number;
  onComplete: () => void;
}) {
  const quick = isBrisk(fire.key);
  const dur = durFor(fire.key, fire.style) / speed;
  const hold = `${(Math.max(dur - (quick ? IN_OUT_MS.quick : IN_OUT_MS.normal), 200) / 1000).toFixed(2)}s`;
  const label = t(`play.cutin.${fire.key}.label`, { defaultValue: fire.key });
  const sub = t(`play.cutin.${fire.key}.sub`, { defaultValue: "" });
  const style = { ["--hold"]: hold } as CSSProperties;
  const cls = `ci ci-${fire.style} ${fire.color}${quick ? " ci--quick" : ""}`;
  const text = (
    <>
      <div className="label">{label}</div>
      {sub && <div className="sub">{sub}</div>}
    </>
  );

  if (fire.style === "impact") {
    return (
      <div className={cls} style={style} onAnimationEnd={completeAfterLastAnimation(onComplete)}>
        <div className="lines" />
        <div className="flash" />
        <div className="txt">{text}</div>
      </div>
    );
  }
  if (fire.style === "letter") {
    return (
      <div className={cls} style={style} onAnimationEnd={completeAfterLastAnimation(onComplete)}>
        <div className="bar top" />
        <div className="bar bot" />
        <div className="line" />
        <div className="txt">{text}</div>
      </div>
    );
  }
  if (fire.style === "glitch") {
    return (
      <div className={cls} style={style} onAnimationEnd={completeAfterLastAnimation(onComplete)}>
        <div className="hud">
          <span className="c1" />
          <span className="c2" />
          <span className="c3" />
          <span className="c4" />
        </div>
        <div className="scan" />
        <div className="frame">
          <div>
            <div className="label" data-t={label}>{label}</div>
            {sub && <div className="sub">{sub}</div>}
          </div>
        </div>
      </div>
    );
  }
  return (
    <div className={cls} style={style} onAnimationEnd={completeAfterLastAnimation(onComplete)}>
      <div className="band" />
      <div className="txt">{text}</div>
    </div>
  );
}

function completeAfterLastAnimation(onComplete: () => void) {
  return (event: React.AnimationEvent<HTMLDivElement>) => {
    if (event.currentTarget.getAnimations({ subtree: true }).every((animation) => animation.playState === "finished")) {
      onComplete();
    }
  };
}
