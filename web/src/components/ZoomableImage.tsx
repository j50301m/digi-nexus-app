import ApiImage from "./ApiImage";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";

/** Card image with a hover/touch magnifier loupe and click-to-enlarge lightbox. */
export default function ZoomableImage({ src, alt }: { src: string; alt?: string }) {
  const { t } = useTranslation();
  const [lens, setLens] = useState<{ x: number; y: number } | null>(null);
  const [open, setOpen] = useState(false);
  const boxRef = useRef<HTMLDivElement>(null);
  const touchMoved = useRef(false);

  // Cursor/touch position as a percentage within the image box.
  const move = (clientX: number, clientY: number) => {
    const el = boxRef.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    const x = Math.min(100, Math.max(0, ((clientX - r.left) / r.width) * 100));
    const y = Math.min(100, Math.max(0, ((clientY - r.top) / r.height) * 100));
    setLens({ x, y });
  };

  return (
    <>
      <div
        ref={boxRef}
        role="button"
        tabIndex={0}
        aria-label={t("detail.enlarge")}
        title={t("detail.enlarge")}
        className="zoom-box"
        onMouseMove={(e) => move(e.clientX, e.clientY)}
        onMouseLeave={() => setLens(null)}
        onTouchStart={(e) => {
          touchMoved.current = false;
          const tch = e.touches[0];
          move(tch.clientX, tch.clientY);
        }}
        onTouchMove={(e) => {
          touchMoved.current = true;
          const tch = e.touches[0];
          move(tch.clientX, tch.clientY);
        }}
        onTouchEnd={() => setLens(null)}
        onKeyDown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            setOpen(true);
          }
        }}
        onClick={() => {
          if (touchMoved.current) {
            touchMoved.current = false;
            return; // a drag-to-zoom, not a tap — don't open the lightbox
          }
          setOpen(true);
        }}
      >
        <ApiImage
          src={src}
          alt={alt}
          draggable={false}
          className="h-full w-full object-contain"
        />
        {lens && (
          <div
            className="zoom-loupe"
            style={{
              ["--loupe-img" as string]: `url(${src})`,
              ["--loupe-x" as string]: `${lens.x}%`,
              ["--loupe-y" as string]: `${lens.y}%`,
            }}
          />
        )}
        <div aria-hidden className="zoom-hint">
          ⤢
        </div>
      </div>

      {open && (
        <Lightbox src={src} alt={alt} closeLabel={t("detail.close")} onClose={() => setOpen(false)} />
      )}
    </>
  );
}

/** Full-screen enlarged view, stacked above the detail modal. */
function Lightbox({
  src,
  alt,
  closeLabel,
  onClose,
}: {
  src: string;
  alt?: string;
  closeLabel: string;
  onClose: () => void;
}) {
  const closeRef = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    const trigger = document.activeElement;
    closeRef.current?.focus();
    return () => {
      if (trigger instanceof HTMLElement && trigger.isConnected) trigger.focus();
    };
  }, []);

  return (
    <div
      className="lightbox"
      role="dialog"
      aria-modal="true"
      aria-label={alt}
      onClick={onClose}
      onKeyDown={(e) => {
        // The lightbox has one control; keep its keys out of the parent modal.
        if (e.key === "Tab" || e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          if (e.key === "Escape") onClose();
          else closeRef.current?.focus();
        }
      }}
    >
      <ApiImage
        src={src}
        alt={alt}
        onClick={(e) => e.stopPropagation()}
        className="max-h-[92vh] max-w-full object-contain"
      />
      <button ref={closeRef} type="button" onClick={onClose} aria-label={closeLabel} className="lightbox__close">
        ✕
      </button>
    </div>
  );
}
