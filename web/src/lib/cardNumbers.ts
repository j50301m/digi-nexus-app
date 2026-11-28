/** Additional rule card numbers, supplied by the engine registry. */
export type CardNumberAliases = Readonly<Record<string, readonly string[]>>;

export function cardNumbers(number: string, aliases: CardNumberAliases): string[] {
  return [...new Set([number, ...(aliases[number] ?? [])])];
}

export function aliasesFromMetas(metas: Record<string, { alsoCardNumbers?: readonly string[] }>, known: CardNumberAliases = {}): CardNumberAliases {
  return { ...Object.fromEntries(Object.entries(metas).map(([number, meta]) => [number, meta.alsoCardNumbers ?? []])), ...known };
}

/** Each physical copy contributes once to each number it answers to. */
export function countCopies(
  entries: Iterable<{ number: string; count: number }>,
  aliases: CardNumberAliases = {},
): Map<string, number> {
  const counts = new Map<string, number>();
  for (const entry of entries) {
    for (const number of cardNumbers(entry.number, aliases))
      counts.set(number, (counts.get(number) ?? 0) + entry.count);
  }
  return counts;
}
