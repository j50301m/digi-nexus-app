/**
 * An `OverrideCardInfo` carries the card's printed JAPANESE name, because that same
 * string is the key the engine matches on (`name_is` / `name_contains`) and it is serialized into
 * saved games and replays. It is an identifier; every surface that SHOWS it has to translate it
 * first — including for a Japanese reader, whose answer happens to be the key itself.
 *
 * This lives in `lib/` rather than beside one of its callers because there is more than one such
 * surface — the inspector chip and the game log — and the first version of the fix covered only the
 * chip, which is how a zh-Hant player still read 「卡名 → Sukamon」 in their own log.
 *
 * Regenerate the table with `node tools/gen-card-names.mjs` when a card that renames another ships.
 * An unknown name falls through to the identifier: worse than a translation, better than a blank.
 */
import CARD_NAMES from "./card-names.json";
import TOKEN_NAMES from "./token-names.json";

type NameTable = Record<string, Record<string, string>>;

/**
 * Token names come from their creator cards. Other printed names come from
 * the card corpus. Both use this lookup for display.
 */
const SOURCES: NameTable[] = [CARD_NAMES as NameTable, TOKEN_NAMES as NameTable];

export function renamedTo(name: string, lang: string): string {
  // `i18n.language` can carry a region ("zh-Hant-TW"); the tables are keyed by the bare locale.
  const bare = lang.split("-").slice(0, 2).join("-");
  for (const table of SOURCES) {
    const row = table[name];
    if (row) return row[lang] ?? row[bare] ?? row.en ?? name;
  }
  return name;
}
