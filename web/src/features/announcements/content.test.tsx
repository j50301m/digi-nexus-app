// @vitest-environment jsdom
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it, vi } from "vitest";
import { ANNOUNCEMENT_CONTENT_PATH, fetchAnnouncements, localizeNotices, parseAnnouncements } from "./content";

const origin = "https://diginexus.example";
const plannedTime = "2027-01-07T22:00:00+08:00";
const feed = `<main data-default-lang="zh-Hant" data-important="maintenance">
  <article id="maintenance" data-planned-time="${plannedTime}">
    <section lang="en"><h2>Scheduled maintenance</h2><p>Card library update</p></section>
    <section lang="zh-Hant"><h2>預定維護</h2><p>卡片資料更新</p></section>
  </article>
</main>`;

it("uses the requested translation and falls back per notice with the same planned time", () => {
  const parsed = parseAnnouncements(feed, origin);
  expect(parsed.importantId).toBe("maintenance");
  expect(localizeNotices(parsed, "en")).toMatchObject([{ title: "Scheduled maintenance", plannedTime }]);
  expect(localizeNotices(parsed, "ja")).toMatchObject([{ title: "預定維護", language: "zh-Hant", plannedTime }]);
  const utcTime = new Date(plannedTime).toISOString();
  expect(localizeNotices(parseAnnouncements(feed.replace(plannedTime, utcTime), origin), "en")[0].plannedTime)
    .toBe(utcTime);
});

it("renders rich text without scripts, unsafe links, event attributes or source navigation", () => {
  const parsed = parseAnnouncements(`<main data-default-lang="en"><article id="cards">
    <section lang="en"><h2>Card update</h2>
      <p style="display:none">A <strong>new set</strong></p>
      <ul><li>Example set</li></ul>
      <table><tr><th>Set</th><td>Example</td></tr></table>
      <a href="/cards/EX13-001">Browse</a>
      <a href="java&#x09;script:void(0)">Unsafe</a>
      <img src="https://images.example/card.webp" alt="New card" onerror="void(0)">
      <img src="data:image/svg+xml,bad" alt="Disallowed">
      <form action="/login"><input name="signup"></form>
      <script>void(0)</script><iframe src="/play"></iframe>
      <svg><foreignObject><p>Foreign markup</p></foreignObject></svg>
    </section></article></main>`, origin);
  const [notice] = localizeNotices(parsed, "en");
  const html = renderToStaticMarkup(<div>{notice.body}</div>);
  expect(html).toContain("<strong>new set</strong>");
  expect(html).toContain("<table>");
  expect(html).toContain('href="https://diginexus.example/cards/EX13-001"');
  expect(html).toContain('alt="New card"');
  expect(html).not.toMatch(/script|iframe|<form|<svg|Foreign markup|onerror=|style=|Disallowed/);
});

it.each([
  "unrelated HTML",
  feed.replace('data-important="maintenance"', 'data-important="missing"'),
  feed.replace('lang="zh-Hant"', 'lang="ja"'),
  feed.replace(plannedTime, "2027-02-30T22:00:00+08:00"),
  feed.replace(plannedTime, "2027-01-07T22:00:00"),
  feed + " ".repeat(65_536),
])("rejects a malformed document", (html) => {
  expect(() => parseAnnouncements(html, origin)).toThrow();
});

it("reads the same static URL without caching and recognizes replacement, missing and invalid content", async () => {
  const network = vi.fn()
    .mockResolvedValueOnce(new Response(feed))
    .mockResolvedValueOnce(new Response(feed.replace("Scheduled maintenance", "Updated plan")))
    .mockResolvedValueOnce(new Response(null, { status: 404 }))
    .mockResolvedValueOnce(new Response("<html>Access login</html>", { headers: { "content-type": "text/html" } }));
  vi.stubGlobal("fetch", network);
  const signal = new AbortController().signal;
  try {
    expect(localizeNotices(await fetchAnnouncements(signal), "en")[0].title).toBe("Scheduled maintenance");
    expect(localizeNotices(await fetchAnnouncements(signal), "en")[0].title).toBe("Updated plan");
    expect((await fetchAnnouncements(signal)).announcements).toEqual([]);
    await expect(fetchAnnouncements(signal)).rejects.toThrow();
    expect(network).toHaveBeenCalledWith(ANNOUNCEMENT_CONTENT_PATH, expect.objectContaining({
      cache: "no-store", redirect: "error",
    }));
  } finally {
    vi.unstubAllGlobals();
  }
});
