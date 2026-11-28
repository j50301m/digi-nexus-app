import { createElement, type ReactNode } from "react";

export const ANNOUNCEMENTS_PATH = "/announcements";
export const ANNOUNCEMENT_CONTENT_PATH = "/_content/announcements.html";
const MAX_BYTES = 64 * 1024;
const LANGUAGES = new Set(["en", "ja", "zh-Hant", "zh-Hans"]);
const SLUG = /^[a-z0-9][a-z0-9-]{0,63}$/;
const MARKUP = new Set([
  "h3", "h4", "h5", "h6", "p", "ul", "ol", "li", "strong", "em", "b", "i", "code", "pre",
  "blockquote", "br", "hr", "a", "img", "table", "caption", "thead", "tbody", "tfoot", "tr", "th", "td",
]);
const CONTAINERS = new Set(["div", "span"]);

interface Translation {
  language: string;
  title: string;
  body: ReactNode[];
}

interface Announcement {
  id: string;
  plannedTime?: string;
  translations: Map<string, Translation>;
}

export interface AnnouncementFeed {
  defaultLanguage: string;
  importantId: string | null;
  announcements: Announcement[];
}

export function noticeAnchor(id: string): string {
  return `notice-${id}`;
}

export function noticeLink(id: string): string {
  return `${ANNOUNCEMENTS_PATH}#${noticeAnchor(id)}`;
}

export function localizeNotices(feed: AnnouncementFeed, language: string) {
  return feed.announcements.map(({ id, plannedTime, translations }) => ({
    id,
    plannedTime,
    ...(translations.get(language) ?? translations.get(feed.defaultLanguage)!),
  }));
}

export function displayPlannedTime(timestamp: string, language: string): string {
  return new Intl.DateTimeFormat(language, {
    year: "numeric", month: "short", day: "numeric", hour: "numeric", minute: "2-digit",
    timeZoneName: "shortOffset",
  }).format(new Date(timestamp));
}

function allowedUrl(value: string | null, base: URL): string | undefined {
  if (!value?.trim()) return;
  try {
    const url = new URL(value, base);
    if (url.username || url.password) return;
    if (url.protocol === "https:" || (url.protocol === "http:" && url.origin === base.origin)) {
      return url.href;
    }
  } catch {
    return;
  }
}

function safeNodes(nodes: Iterable<Node>, base: URL, depth = 0): ReactNode[] {
  if (depth > 32) return [];
  return Array.from(nodes, (node, key) => {
    if (node.nodeType === Node.TEXT_NODE) return node.textContent;
    if (!(node instanceof HTMLElement)) return null;
    const tag = node.localName;
    if (!MARKUP.has(tag) && !CONTAINERS.has(tag)) return null;
    if (tag === "img") {
      const src = allowedUrl(node.getAttribute("src"), base);
      const alt = node.getAttribute("alt");
      return src && alt !== null
        ? <img key={key} src={src} alt={alt} loading="lazy" referrerPolicy="no-referrer" />
        : null;
    }
    if (tag === "br" || tag === "hr") return createElement(tag, { key });
    const children = safeNodes(node.childNodes, base, depth + 1);
    if (tag === "a") {
      const href = allowedUrl(node.getAttribute("href"), base);
      return href
        ? <a key={key} href={href} referrerPolicy="no-referrer">{children}</a>
        : <span key={key}>{children}</span>;
    }
    if (tag === "table") {
      return <div className="focus-ring-visible overflow-x-auto" tabIndex={0} key={key}><table>{children}</table></div>;
    }
    return createElement(tag, { key }, children);
  });
}

function validTime(value: string): boolean {
  const parts = /^(\d{4})-(\d{2})-(\d{2})T\d{2}:\d{2}(?::\d{2}(?:\.\d{1,3})?)?(?:Z|[+-]\d{2}:\d{2})$/.exec(value);
  if (!parts || !Number.isFinite(Date.parse(value))) return false;
  const utcDate = new Date(`${parts[1]}-${parts[2]}-${parts[3]}T00:00:00Z`);
  return utcDate.getUTCDate() === Number(parts[3]);
}

function invalidContent(): never {
  throw new Error("Invalid announcement content");
}

export function parseAnnouncements(html: string, origin: string): AnnouncementFeed {
  if (new TextEncoder().encode(html).length > MAX_BYTES) return invalidContent();

  // Parse in a template so markup never becomes live. Recreate only the allowed elements and attributes.
  const template = document.createElement("template");
  template.innerHTML = html;
  const main = template.content.firstElementChild;
  const defaultLanguage = main?.getAttribute("data-default-lang");
  if (main?.localName !== "main" || !defaultLanguage || !LANGUAGES.has(defaultLanguage)
      || template.content.children.length !== 1) return invalidContent();

  const base = new URL(ANNOUNCEMENTS_PATH, origin);
  const ids = new Set<string>();
  const announcements = Array.from(main.children, (article) => {
    if (article.localName !== "article" || !SLUG.test(article.id) || ids.has(article.id)) {
      return invalidContent();
    }
    ids.add(article.id);
    const plannedTime = article.getAttribute("data-planned-time") ?? undefined;
    if (plannedTime !== undefined && !validTime(plannedTime)) return invalidContent();
    const translations = new Map<string, Translation>();
    for (const section of article.children) {
      const language = section.getAttribute("lang");
      const heading = section.firstElementChild;
      const title = heading?.children.length === 0 ? heading.textContent?.trim() : undefined;
      if (section.localName !== "section" || !language || !LANGUAGES.has(language)
          || translations.has(language) || heading?.localName !== "h2" || !title || title.length > 160) {
        return invalidContent();
      }
      const body = safeNodes(Array.from(section.childNodes).filter((node) => node !== heading), base);
      translations.set(language, { language, title, body });
    }
    if (!translations.has(defaultLanguage)) return invalidContent();
    return { id: article.id, plannedTime, translations };
  });
  const importantId = main.getAttribute("data-important");
  if (importantId !== null && !ids.has(importantId)) return invalidContent();
  return { defaultLanguage, importantId, announcements };
}

export async function fetchAnnouncements(signal: AbortSignal): Promise<AnnouncementFeed> {
  const response = await fetch(ANNOUNCEMENT_CONTENT_PATH, {
    signal: AbortSignal.any([signal, AbortSignal.timeout(5000)]),
    cache: "no-store",
    redirect: "error",
  });
  if (response.status === 404) return { defaultLanguage: "en", importantId: null, announcements: [] };
  const type = response.headers.get("content-type")?.split(";")[0].trim();
  if (!response.ok || type !== "text/plain") return invalidContent();
  return parseAnnouncements(await response.text(), window.location.origin);
}
