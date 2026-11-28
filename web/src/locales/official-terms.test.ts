/**
 * The front end writes the term the player reads on the card, in the language the
 * player picked.
 *
 * The engine side got this guard first (`cards/mod.rs::a_prompt_writes_the_official_term_for_its
 * _language`, 22 slot-scoped rules). Nothing looked at `locales/*.json`, and the battle HUD is the
 * text a player reads every second of a match: 18 zh-Hant strings said 「對手」 (official prints
 * 「對方」 4,731 times and 「對手」 22), the memory gauge was labelled 「記憶」 while the effect box
 * beside it quoted the card's own 「記憶體」, and the zh-Hant/zh-Hans cost words were SWAPPED —
 * 「費用」 in the traditional file (1 official use) and 「消耗值」 in the simplified one (0).
 *
 * Why a denylist and not a dictionary: there is no model of the language here, only a list of
 * spellings official text in that slot never prints, each against a spelling it prints in the
 * hundreds or thousands. That catches a regression of a KNOWN defect. It cannot catch a wrong term
 * nobody has written down yet, and it cannot catch a string that is right about vocabulary and
 * wrong about meaning.
 *
 * Why the slot scoping is the whole point: 「下方」 is correct zh-Hans (1,516 official uses) and
 * wrong zh-Hant (2, against 1,557 for 「下面」); 「行动卡」 is the traditional word wearing
 * simplified characters and official zh-Hans prints it zero times. A grep over all four files
 * would have to be either wrong or silent. The language comes from the FILE NAME, so a value in
 * `zh-Hans.json` is judged by the simplified rules and nothing else.
 *
 * Counts in `evidence` are over `storage/cards.jsonl` (4,399 cards; `effect` ∪ `inherited_effect`
 * ∪ `security_effect`, `name` deliberately excluded — including it inflates every memory count by
 * the ~30 cards with 「メモリー」 in their names, which is how "934" was once reported as "1053"),
 * measured 2026-08-27.
 */
import { describe, expect, it } from "vitest";
import { readdirSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const LANGS = ["en", "ja", "zh-Hant", "zh-Hans"] as const;
type Lang = (typeof LANGS)[number];

/**
 * One spelling a locale value must not use, scoped to ONE language file.
 *
 * `unlessFollowedBy` is what separates a TRUNCATION from the official word it truncates: official
 * zh-Hans writes 「选项卡牌」 and never bare 「选项卡」, so the ban has to read the character AFTER
 * the match or it would condemn every correct site too. `probeBad` / `probeGood` are hand-written
 * rather than derived from `banned` / `official`: a probe built out of the needle agrees with a
 * typo'd needle by construction, which is exactly how 「選項卡」 survived four review rounds with
 * every guard green.
 */
type TermRule = {
  lang: Lang;
  banned: string;
  unlessFollowedBy: string[];
  official: string;
  evidence: string;
  probeBad: string;
  probeGood: string;
};

const TERM_RULES: TermRule[] = [
  // ── zh-Hant ────────────────────────────────────────────────────────────────────────────────
  {
    lang: "zh-Hant",
    banned: "對手",
    unlessFollowedBy: [],
    official: "對方",
    evidence: "對方 4731 / 對手 22（那 22 例全是《突進》括號說明與 3 張單卡，同義句其餘全寫對方）",
    probeBad: "等待對手…",
    probeGood: "等待對方…",
  },
  {
    lang: "zh-Hant",
    banned: "下方",
    unlessFollowedBy: [],
    official: "下面",
    evidence: "下面 1557 / 下方 2（BT5-094・EX2-028，同構句其餘 31 張寫下面）",
    probeBad: "馴獸師下方",
    probeGood: "馴獸師下面",
  },
  {
    // Not just the truncation 「選項卡」: official zh-Hant calls the card type 行動卡, and the one
    // corpus hit for 選項 is BT25-104's 「行動選項」 (the Option half of a DUAL card), never a card
    // type. A menu choice is a legitimate use of the everyday word — hence the named exemption.
    lang: "zh-Hant",
    banned: "選項",
    unlessFollowedBy: [],
    official: "行動卡",
    evidence: "行動卡 170 / 選項 1（BT25-104「行動選項中1項」，指 DUAL 卡的行動面）",
    probeBad: "選擇要廢除的手牌選項卡",
    probeGood: "選擇要廢除的手牌行動卡",
  },
  {
    // The memory noun. The lone bare 「記憶」 in the corpus is ST3-07's 「記憶-2」, an official typo
    // whose 613 same-shaped siblings all write 記憶體.
    lang: "zh-Hant",
    banned: "記憶",
    unlessFollowedBy: ["體"],
    official: "記憶體",
    evidence: "記憶體 934 / 不接「體」的記憶 1（ST3-07「記憶-2」）",
    probeBad: "記憶 → 3",
    probeGood: "記憶體 → 3",
  },
  {
    lang: "zh-Hant",
    banned: "點記憶體",
    unlessFollowedBy: [],
    official: "記憶體+N",
    evidence: "記憶體+ 643 / 點記憶體 0（官方沒有量詞「點」）",
    probeBad: "使此馴獸師休息以獲得 1 點記憶體？",
    probeGood: "使此馴獸師休息，記憶體+1？",
  },
  {
    lang: "zh-Hant",
    banned: "記憶體值",
    unlessFollowedBy: [],
    official: "記憶體+N",
    evidence: "記憶體值 0（繁中「值」黏 DP：DP值+ 666，不黏記憶體）",
    probeBad: "支付 3 記憶體值",
    probeGood: "支付 3 消耗值",
  },
  {
    // The cost noun, and the exact mirror of the zh-Hans row below — the two files had these
    // SWAPPED. 費用 survives in the About page, where it means a server bill in real money.
    lang: "zh-Hant",
    banned: "費用",
    unlessFollowedBy: [],
    official: "消耗值",
    evidence: "消耗值 4051（登場消耗值 525／進化消耗值 340）/ 費用 1",
    probeBad: "{{value}} 費用",
    probeGood: "{{value}} 消耗值",
  },
  {
    lang: "zh-Hant",
    banned: "花費",
    unlessFollowedBy: [],
    official: "消耗值",
    evidence: "進化消耗值 340 / 花費 0",
    probeBad: "進化花費",
    probeGood: "進化消耗值",
  },
  {
    lang: "zh-Hant",
    banned: "攻擊目標",
    unlessFollowedBy: [],
    official: "攻擊對象",
    evidence: "攻擊對象 213 / 攻擊目標 0（簡中恰好相反：攻击目标 96）",
    probeBad: "（原攻擊目標：X，已被變更）",
    probeGood: "（原攻擊對象：X，已被變更）",
  },
  {
    // Not the breeding AREA: 育成區 is official zh-Hant (99). Only the DECK has another name.
    lang: "zh-Hant",
    banned: "育成卡",
    unlessFollowedBy: [],
    official: "數碼蛋卡組",
    evidence: "數碼蛋卡組 12 / 育成卡組 0（en 同病：Digi-Egg deck 12 / egg deck 0）",
    probeBad: "育成卡組",
    probeGood: "數碼蛋卡組",
  },
  {
    // The Unsuspend phase. 疲勞 is not a word this game has in any language; the official hk
    // glossary (■階段相關) names the phase 活動階段 and the state 活動狀態.
    lang: "zh-Hant",
    banned: "疲勞",
    unlessFollowedBy: [],
    official: "活動",
    evidence: "疲勞 0；官方 hk glossary：活動階段／活動狀態（活動 742）",
    probeBad: "解疲勞",
    probeGood: "活動",
  },
  // ── zh-Hans ────────────────────────────────────────────────────────────────────────────────
  {
    lang: "zh-Hans",
    banned: "对手",
    unlessFollowedBy: [],
    official: "对方",
    evidence: "对方 4826 / 对手 0（比繁中更絕對：簡中官方一次都沒寫過）",
    probeBad: "等待对手…",
    probeGood: "等待对方…",
  },
  {
    // The MIRROR of the zh-Hant 下方 row, and the reason a denylist has to be read in both
    // directions: the split on this word is exact and opposite.
    lang: "zh-Hans",
    banned: "下面",
    unlessFollowedBy: [],
    official: "下方",
    evidence: "下方 1516 / 下面 0（繁中恰好相反：下面 1557 / 下方 2）",
    probeBad: "驯兽师下面",
    probeGood: "驯兽师下方",
  },
  {
    lang: "zh-Hans",
    banned: "上面",
    unlessFollowedBy: [],
    official: "上方",
    evidence: "上方 1471 / 上面 0",
    probeBad: "卡组最上面的卡牌",
    probeGood: "卡组最上方的卡牌",
  },
  {
    lang: "zh-Hans",
    banned: "选项卡",
    unlessFollowedBy: ["牌"],
    official: "选项卡牌",
    evidence: "选项卡牌 171 / 不帶「牌」的选项卡 0",
    probeBad: "{{who}}使用选项卡",
    probeGood: "{{who}}使用选项卡牌",
  },
  {
    lang: "zh-Hans",
    banned: "行动卡",
    unlessFollowedBy: [],
    official: "选项卡牌",
    evidence: "选项卡牌 171 / 行动卡 0（Option 的簡繁是兩個詞根，不可互推）",
    probeBad: "不受对方行动卡效果影响",
    probeGood: "不受对方选项卡牌效果影响",
  },
  {
    // 「值」黏在哪個詞上，簡繁相反：簡中黏記憶體（内存值），繁中黏 DP（DP值）。
    lang: "zh-Hans",
    banned: "内存",
    unlessFollowedBy: ["值"],
    official: "内存值",
    evidence: "内存值 1023 / 不接「值」的内存 0（1023/1023 全接值）",
    probeBad: "内存 → 3",
    probeGood: "内存值 → 3",
  },
  {
    lang: "zh-Hans",
    banned: "消耗",
    unlessFollowedBy: [],
    official: "费用",
    evidence: "费用 4016（登场费用 504／进化费用 262）/ 消耗 0；繁中鏡像：消耗值 4051 / 費用 1",
    probeBad: "进化消耗",
    probeGood: "进化费用",
  },
  {
    lang: "zh-Hans",
    banned: "花费",
    unlessFollowedBy: [],
    official: "费用",
    evidence: "进化费用 262 / 花费 0",
    probeBad: "进化花费",
    probeGood: "进化费用",
  },
  {
    // The breeding area, a split as exact as 下面/下方 and one this project got wrong in the same
    // direction: 育成 is the traditional (and Japanese) morpheme, official zh-Hans writes 养成区
    // 99 times — the same 99/87 as zh-Hant 育成區, i.e. the identical card set.
    lang: "zh-Hans",
    banned: "育成",
    unlessFollowedBy: [],
    official: "养成",
    evidence: "养成区 99 例/87 卡 / 育成 0（繁中鏡像：育成區 99 例/87 卡）",
    probeBad: "跳过育成",
    probeGood: "跳过养成",
  },
  {
    lang: "zh-Hans",
    banned: "安全",
    unlessFollowedBy: [],
    official: "安防",
    evidence: "安防 2553 / 安全 0（繁中鏡像：安全區 2332，安防 0）",
    probeBad: "安全区最上方的卡牌",
    probeGood: "安防区最上方的卡牌",
  },
  {
    // The possessive 「的」 in 我方／对方／双方の回合, one needle for all three persons: 「方回合」
    // matches 我方回合／对方回合／双方回合 and cannot match 「方的回合」. The timing chips sit right
    // beside an effect box quoting the card's own 【我方的回合】, so the omission is visible.
    lang: "zh-Hans",
    banned: "方回合",
    unlessFollowedBy: [],
    official: "…方的回合",
    evidence: "方的回合 3409 / 方回合 0（繁中相反：方回合 3408 / 方的回合 0）",
    probeBad: "对方回合结束时",
    probeGood: "对方的回合结束时",
  },
  {
    lang: "zh-Hant",
    banned: "方的回合",
    unlessFollowedBy: [],
    official: "…方回合",
    evidence: "方回合 3408 / 方的回合 0",
    probeBad: "對方的回合結束時",
    probeGood: "對方回合結束時",
  },
  {
    lang: "zh-Hans",
    banned: "疲劳",
    unlessFollowedBy: [],
    official: "活跃",
    evidence: "疲劳 0 / 活跃状态 658（簡中無官方 glossary，取自卡面）",
    probeBad: "解疲劳",
    probeGood: "活跃",
  },
  // ── ja ─────────────────────────────────────────────────────────────────────────────────────
  {
    lang: "ja",
    banned: "育成デッキ",
    unlessFollowedBy: [],
    official: "デジタマデッキ",
    evidence: "デジタマデッキ 12 / 育成デッキ 0（育成エリア 119 是另一個詞，仍然正確）",
    probeBad: "育成デッキ",
    probeGood: "デジタマデッキ",
  },
  {
    // 「獲得」 is a dictionary word this game does not use in ja — zero uses in 4,399 cards, while
    // 「〜を得る」 has 526. The zh slots are the opposite way round (獲得 605 / 获得 597 are both
    // official), which is exactly why the ban is scoped to one slot.
    lang: "ja",
    banned: "獲得",
    unlessFollowedBy: [],
    official: "得る",
    evidence: "獲得 0（ja 全卡）／を得る 526；zh 兩語的獲得／获得 605／597 都是官方詞",
    probeBad: "{{card}} が {{keyword}} を獲得",
    probeGood: "{{card}} が {{keyword}} を得た",
  },
  {
    // Official ja attaches a SIGN to memory, never a verb: 「メモリー+1」/「メモリーを+1する」/
    // 「メモリーを-3することで」 — so the allowed tails are the signs.
    lang: "ja",
    banned: "メモリーを",
    unlessFollowedBy: ["+", "-", "＋", "プラス", "相手側"],
    official: "メモリー+N",
    evidence: "メモリー+ 508 /「メモリーを」167 例の続きは +・-・プラス・相手側 のみ、数字は 0",
    probeBad: "メモリーを1得る",
    probeGood: "メモリー+1",
  },
  // ── en ─────────────────────────────────────────────────────────────────────────────────────
  {
    lang: "en",
    banned: "colour",
    unlessFollowedBy: [],
    official: "color",
    evidence: "color 308 / colour 0（官方英文全站美式拼法）",
    probeBad: "colour → {{colors}}",
    probeGood: "color → {{colors}}",
  },
  {
    // Case-sensitive on purpose: the official name 「Digi-Egg deck」 contains 「Egg deck」, not
    // 「egg deck」, so the correct spelling walks straight past this needle.
    lang: "en",
    banned: "egg deck",
    unlessFollowedBy: [],
    official: "Digi-Egg deck",
    evidence: "Digi-Egg deck 12 / egg deck 0（zh 同病：數碼蛋卡組 12 / 育成卡組 0）",
    probeBad: "egg deck",
    probeGood: "Digi-Egg deck",
  },
];

/**
 * A string that breaks a rule and is allowed to. Named to one key AND one rule AND one exact hit
 * count, so an exemption that outlives its string turns the suite red instead of quietly widening
 * the hole it was cut for — the failure mode a blanket key-level skip list has.
 */
type Exemption = { lang: Lang; key: string; banned: string; hits: number; why: string };

const EXEMPTIONS: Exemption[] = [
  {
    lang: "zh-Hant",
    key: "online.guard.verifyBody",
    banned: "下方",
    hits: 1,
    why: "「下方按鈕」是按鈕在畫面上的方位，不是「某張卡下面」那個遊戲術語。",
  },
  {
    lang: "zh-Hant",
    key: "play.decision.option",
    banned: "選項",
    hits: 1,
    why: "選擇器裡的 a choice（ja 對應「選択肢」、en「Option」是選項不是卡種），不是行動卡。",
  },
  {
    lang: "zh-Hant",
    key: "about.supportBody",
    banned: "費用",
    hits: 1,
    why: "「伺服器費用」是真實世界的錢，不是卡片的登場／進化消耗值。",
  },
  {
    lang: "zh-Hant",
    key: "about.d3",
    banned: "費用",
    hits: 1,
    why: "同上：贊助與伺服器費用，不是遊戲內的消耗值。",
  },
];

/** Every leaf string in one locale file, as `dotted.key.path` → value. */
function flatten(node: unknown, path: string, out: [string, string][]): void {
  if (typeof node === "string") out.push([path, node]);
  else if (node && typeof node === "object")
    for (const [k, v] of Object.entries(node)) flatten(v, path ? `${path}.${k}` : k, out);
}

const DIR = fileURLToPath(new URL(".", import.meta.url));

/** The locale files on disk, keyed by the language their FILE NAME declares. */
function localeFiles(): Map<string, [string, string][]> {
  const out = new Map<string, [string, string][]>();
  for (const name of readdirSync(DIR).sort()) {
    if (!name.endsWith(".json")) continue;
    const rows: [string, string][] = [];
    flatten(JSON.parse(readFileSync(DIR + name, "utf8")), "", rows);
    out.set(name.slice(0, -".json".length), rows);
  }
  return out;
}

/** How many times `text` breaks `rule`. A plain substring walk: one string can break it twice. */
function hits(rule: TermRule, text: string): number {
  let n = 0;
  let from = 0;
  for (;;) {
    const at = text.indexOf(rule.banned, from);
    if (at < 0) return n;
    const tail = text.slice(at + rule.banned.length);
    if (!rule.unlessFollowedBy.some((ok) => tail.startsWith(ok))) n++;
    from = at + rule.banned.length;
  }
}

/** Every rule `text` breaks in slot `lang`, by index into `TERM_RULES`. */
function ruleHits(lang: string, text: string): number[] {
  const out: number[] = [];
  TERM_RULES.forEach((rule, k) => {
    if (rule.lang === lang && hits(rule, text) > 0) out.push(k);
  });
  return out;
}

describe("locale terms", () => {
  // Positive and negative controls run BEFORE the corpus walk: a needle typo'd into something
  // that matches nothing would otherwise leave every assertion below green for the wrong reason.
  it.each(TERM_RULES.map((r, k) => [k, r.lang, r.banned, r] as const))(
    "rule %i [%s] «%s» catches its own probe and clears the official wording",
    (k, _lang, _banned, rule) => {
      expect(ruleHits(rule.lang, rule.probeBad), `probeBad ${JSON.stringify(rule.probeBad)}`).toContain(k);
      expect(
        ruleHits(rule.lang, rule.probeGood),
        `the OFFICIAL wording ${JSON.stringify(rule.probeGood)} tripped a ${rule.lang} rule — the ` +
          `table is now banning the thing it asks for`,
      ).toEqual([]);
      // Slot scoping. The same offending line in any OTHER language file must be ignored, or the
      // gate is a four-file grep wearing a table: 「下方」 is right in zh-Hans and wrong in zh-Hant.
      for (const other of LANGS) {
        if (other === rule.lang) continue;
        expect(
          ruleHits(other, rule.probeBad),
          `rule ${k} (${rule.lang} «${rule.banned}») also fired in the [${other}] slot`,
        ).not.toContain(k);
      }
    },
  );

  it("reads every locale file, and each one still has its strings", () => {
    const files = localeFiles();
    // The language comes from the file name; a new locale must arrive with rules or be added here.
    expect([...files.keys()]).toEqual([...LANGS].sort());
    for (const [lang, rows] of files) {
      // A MEASUREMENT, not a token floor: 736 strings per file on 2026-08-27. `> 0` would survive
      // the flattener returning only the first branch it walks into.
      expect(rows.length, `${lang}.json`).toBeGreaterThanOrEqual(700);
    }
    const total = [...files.values()].reduce((n, rows) => n + rows.length, 0);
    expect(total, "strings scanned across all locales (2,944 when this floor was set)")
      .toBeGreaterThanOrEqual(2900);
    // Every language must actually be governed by something, or a file can rot behind a green
    // suite: en/ja looked clean until 「egg deck」/「育成デッキ」 turned up in both.
    for (const lang of LANGS) {
      expect(TERM_RULES.filter((r) => r.lang === lang).length, `rules for ${lang}`).toBeGreaterThan(0);
    }
  });

  it("every exemption still covers exactly the string it was cut for", () => {
    const files = localeFiles();
    for (const ex of EXEMPTIONS) {
      const rule = TERM_RULES.find((r) => r.lang === ex.lang && r.banned === ex.banned);
      expect(rule, `exemption names a rule that no longer exists: ${ex.lang} «${ex.banned}»`).toBeDefined();
      const row = files.get(ex.lang)?.find(([key]) => key === ex.key);
      expect(row, `exemption names a missing key: ${ex.lang} ${ex.key}`).toBeDefined();
      expect(
        hits(rule as TermRule, (row as [string, string])[1]),
        `exemption ${ex.lang} ${ex.key} «${ex.banned}» is stale — the string no longer breaks the ` +
          `rule it was excused from, so delete the exemption (${ex.why})`,
      ).toBe(ex.hits);
    }
  });

  it("writes the official term for its language", () => {
    const files = localeFiles();
    const excused = (lang: string, key: string, banned: string) =>
      EXEMPTIONS.some((e) => e.lang === lang && e.key === key && e.banned === banned);
    const offenders: string[] = [];
    for (const [lang, rows] of files) {
      for (const [key, value] of rows) {
        for (const rule of TERM_RULES) {
          if (rule.lang !== lang || excused(lang, key, rule.banned)) continue;
          const n = hits(rule, value);
          if (n > 0)
            offenders.push(
              `${key} [${lang}] «${rule.banned}»×${n} — official writes «${rule.official}» (${rule.evidence})`,
            );
        }
      }
    }
    expect(
      offenders.sort(),
      "locale term(s) official text in that language never prints. Copy the wording from " +
        "`storage/cards.jsonl` (same language) or `docs/official-terms.md`; if the ban itself is " +
        "wrong, change the row in TERM_RULES and say why in the spec — do not work around it",
    ).toEqual([]);
  });
});

/**
 * The sum-capped window's cap line and per-candidate badge are LABELS a player matches against the
 * card that opened the window, so each Chinese and Japanese one is QUOTED from the printed face
 * instead of assembled out of words that are individually correct. The denylist above cannot see
 * this class: 「Lv. 合计」 is a Latin abbreviation plus a word official text prints thousands of
 * times, and no card prints it in either script — 「DP 合計」 and 「DP值合计」 are the same shape.
 * Counts are over `storage/cards.jsonl` (4,399 cards; effect ∪ inherited_effect ∪ security_effect),
 * measured 2026-09-03.
 *
 * English is the one language whose labels are not a quote: official English writes the effect
 * sentence ("N levels' total worth"), never a heading, so its four keys keep one parallel form.
 */
type SumCapLabel = { lang: Lang; key: string; label: string; evidence: string };

const SUM_CAP_LABELS: SumCapLabel[] = [
  // ── en: the parallel form, not a quote ─────────────────────────────────────────────────────
  { lang: "en", key: "play.decision.sumCapDp", label: "Total DP {{sum}} / {{cap}}", evidence: "parallel with play cost / level" },
  { lang: "en", key: "play.decision.sumCapPlayCost", label: "Total play cost {{sum}} / {{cap}}", evidence: "official writes «play cost» 530×" },
  { lang: "en", key: "play.decision.sumCapLevel", label: "Total level {{sum}} / {{cap}}", evidence: "«level» is the official English word (1,065×)" },
  { lang: "en", key: "play.decision.sumValueDp", label: "{{value}} DP", evidence: "the badge is the bare figure + unit" },
  { lang: "en", key: "play.decision.sumValuePlayCost", label: "Play cost {{value}}", evidence: "official writes «play cost» 530×" },
  { lang: "en", key: "play.decision.sumValueLevel", label: "Level {{value}}", evidence: "official writes «level», never «Lv.» in en text" },
  // ── ja ─────────────────────────────────────────────────────────────────────────────────────
  { lang: "ja", key: "play.decision.sumCapDp", label: "DP合計 {{sum}} / {{cap}}", evidence: "faces: DP合計 7 / DP 合計 0" },
  { lang: "ja", key: "play.decision.sumCapPlayCost", label: "登場コスト合計 {{sum}} / {{cap}}", evidence: "faces: 登場コスト合計 24" },
  { lang: "ja", key: "play.decision.sumCapLevel", label: "Lv.合計 {{sum}} / {{cap}}", evidence: "faces: Lv.合計 3 / レベル合計 0 (レベル 0 anywhere)" },
  { lang: "ja", key: "play.decision.sumValueDp", label: "{{value}} DP", evidence: "the badge is the bare figure + unit" },
  { lang: "ja", key: "play.decision.sumValuePlayCost", label: "登場コスト {{value}}", evidence: "faces: 登場コスト 524" },
  { lang: "ja", key: "play.decision.sumValueLevel", label: "Lv.{{value}}", evidence: "faces: Lv. 2,247 / レベル 0" },
  // ── zh-Hant ────────────────────────────────────────────────────────────────────────────────
  { lang: "zh-Hant", key: "play.decision.sumCapDp", label: "DP值合計 {{sum}} / {{cap}}", evidence: "faces: DP值合計 7 / DP 合計 0" },
  { lang: "zh-Hant", key: "play.decision.sumCapPlayCost", label: "登場消耗值合計 {{sum}} / {{cap}}", evidence: "faces: 登場消耗值合計 5" },
  { lang: "zh-Hant", key: "play.decision.sumCapLevel", label: "Lv.合計 {{sum}} / {{cap}}", evidence: "faces: Lv.合計 3 / Lv. 合計 0 (等級 1, Lv. 2,223)" },
  { lang: "zh-Hant", key: "play.decision.sumValueDp", label: "{{value}} DP", evidence: "the badge is the bare figure + unit" },
  { lang: "zh-Hant", key: "play.decision.sumValuePlayCost", label: "登場消耗值 {{value}}", evidence: "faces: 登場消耗值 525 (費用 1)" },
  { lang: "zh-Hant", key: "play.decision.sumValueLevel", label: "Lv.{{value}}", evidence: "faces: Lv. 2,223 / 等級 1" },
  // ── zh-Hans ────────────────────────────────────────────────────────────────────────────────
  { lang: "zh-Hans", key: "play.decision.sumCapDp", label: "DP合计 {{sum}} / {{cap}}", evidence: "faces: DP合计 14 / DP值合计 0" },
  { lang: "zh-Hans", key: "play.decision.sumCapPlayCost", label: "登场费用合计 {{sum}} / {{cap}}", evidence: "faces: 登场费用合计 25" },
  { lang: "zh-Hans", key: "play.decision.sumCapLevel", label: "Lv.数值合计 {{sum}} / {{cap}}", evidence: "faces: Lv.数值合计 3 / Lv.合计 0 / Lv. 合计 0" },
  { lang: "zh-Hans", key: "play.decision.sumValueDp", label: "{{value}} DP", evidence: "the badge is the bare figure + unit" },
  { lang: "zh-Hans", key: "play.decision.sumValuePlayCost", label: "登场费用 {{value}}", evidence: "faces: 登场费用 504" },
  { lang: "zh-Hans", key: "play.decision.sumValueLevel", label: "Lv.{{value}}", evidence: "faces: Lv. 2,237" },
];

describe("sum-capped labels", () => {
  it.each(SUM_CAP_LABELS.map((r) => [r.lang, r.key, r] as const))(
    "[%s] %s is the wording the card face prints",
    (_lang, _key, row) => {
      const rows = localeFiles().get(row.lang);
      const found = rows?.find(([k]) => k === row.key);
      expect(found, `${row.lang}.json has no play.decision.${row.key.split(".").pop()}`).toBeDefined();
      expect(
        (found as [string, string])[1],
        `${row.lang} ${row.key}: ${row.evidence}. A label the player cannot find on any card ` +
          `cannot be tied to the effect that opened the window — change the ruling in the spec ` +
          `before changing this row`,
      ).toBe(row.label);
    },
  );

  it("covers every sum-capped label key in every language", () => {
    const keys = [...new Set(SUM_CAP_LABELS.map((r) => r.key))].sort();
    expect(keys.length, "the six cap-line / badge keys").toBe(6);
    for (const lang of LANGS)
      expect(SUM_CAP_LABELS.filter((r) => r.lang === lang).map((r) => r.key).sort(), `${lang} rows`).toEqual(keys);
  });
});

/**
 * The window that asks whether to carry out an optional STEP inside an effect that is already
 * resolving — "you may suspend 1 Digimon" in the middle of a mandatory trigger. Two verbs are
 * wrong for it, and both were tried.
 *
 * 「執行」/「执行」 is a printed keyword: all 15 traditional corpus uses of 執行 are ＜執行＞
 * (Execute), none the verb, so the title read as if that keyword's own window had opened.
 * Simplified never prints 执行 at all.
 *
 * 「發揮」/「发挥」 is the ACTIVATION verb: official traditional renders "Activate" as 發揮
 * (BT1-094), and §15-1-6 says a "you may" inside a mandatory trigger is NOT an activation —
 * answering it no skips that step alone and the rest of the effect still runs. Only
 * `Ctx::activation_gate` earns `play.intent.MayActivate`. The engine pins the same rule from the
 * other side (`cards/EX10/EX10_054.rs`:
 * `the_leading_yesno_of_a_mandatory_trigger_is_not_an_activation`).
 *
 * User ruling, 2026-09-05: the step window says the neutral verb 「進行」/「进行」, matching en
 * "Carry out" and ja 「行う」 — a plain card-text verb (470 traditional / 692 simplified corpus
 * uses, never a keyword). Both windows are pinned here word for word, so neither can drift into
 * the other's verb.
 * Clarifies the noun as an optional processing step, matching the approved
 * segment-only refusal contract; the neutral 進行/进行 verb remains unchanged.
 */
const WINDOW_TITLES = [
  {
    lang: "zh-Hant",
    key: "play.intent.OptionalStep",
    label: "要進行這項可選處理嗎?",
    banned: ["執行", "發揮"],
    evidence: "執行 is the ＜執行＞ keyword (15 faces, 0 as the verb); 發揮 is how official traditional prints Activate",
  },
  {
    lang: "zh-Hans",
    key: "play.intent.OptionalStep",
    label: "要进行这项可选处理吗?",
    banned: ["执行", "发挥"],
    evidence: "执行 never appears on a face; 发挥 is the traditional Activate verb's simplified pair",
  },
  {
    lang: "zh-Hant",
    key: "play.intent.MayActivate",
    label: "要發動這個效果嗎?",
    banned: ["執行"],
    evidence: "§15-1-6: only an activation gate opens this window, and its verb is 發動",
  },
  {
    lang: "zh-Hans",
    key: "play.intent.MayActivate",
    label: "要发动这个效果吗?",
    banned: ["执行"],
    evidence: "§15-1-6: only an activation gate opens this window, and its verb is 发动",
  },
] as const;

const TITLE_LANGS = [...new Set(WINDOW_TITLES.map((r) => r.lang))];

describe("the optional-step window is not the activation window", () => {
  it.each(WINDOW_TITLES.map((r) => [r.lang, r.key, r] as const))(
    "[%s] %s reads exactly as ruled, and never says a verb that belongs elsewhere",
    (_lang, _key, row) => {
      const found = localeFiles()
        .get(row.lang)
        ?.find(([k]) => k === row.key);
      expect(found, `${row.lang}.json has no ${row.key}`).toBeDefined();
      const value = (found as [string, string])[1];
      expect(
        value,
        `${row.lang} ${row.key}: ${row.evidence}. A player reading the title must not take an ` +
          `optional step inside a resolving effect for a printed keyword, nor for an activation`,
      ).toBe(row.label);
      for (const banned of row.banned)
        expect(value.includes(banned), `${row.lang} ${row.key} must not say ${banned}`).toBe(false);
    },
  );

  it.each(TITLE_LANGS)(
    "[%s] the step window and the activation window ask DIFFERENT questions",
    (lang) => {
      const rows = localeFiles().get(lang);
      const step = rows?.find(([k]) => k === "play.intent.OptionalStep") as [string, string];
      const activation = rows?.find(([k]) => k === "play.intent.MayActivate") as [string, string];
      expect(step, `${lang}.json has no play.intent.OptionalStep`).toBeDefined();
      expect(activation, `${lang}.json has no play.intent.MayActivate`).toBeDefined();
      expect(
        step[1],
        `${lang}: §15-1-6 — a "you may" inside a mandatory trigger is not an activation ` +
          `(the engine pins it in EX10-054), so the two windows must not read the same`,
      ).not.toBe(activation[1]);
    },
  );

  it("pins both windows in both Chinese locales", () => {
    for (const lang of TITLE_LANGS)
      expect(
        WINDOW_TITLES.filter((r) => r.lang === lang)
          .map((r) => r.key)
          .sort(),
        `${lang} rows`,
      ).toEqual(["play.intent.MayActivate", "play.intent.OptionalStep"]);
  });
});
