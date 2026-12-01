import { emptyDeck, type DeckData } from "../../lib/deck";

export const STARTER_DECKS = [
  {
    set: "ST1", name: "ST-1 Gaia Red",
    counts: [4, 4, 4, 4, 4, 2, 4, 4, 2, 2, 4, 4, 4, 2, 2],
  },
  {
    set: "ST2", name: "ST-2 Cocytus Blue",
    // Current restriction: one Hammer Spark, two more Garurumon and one more Cocytus Breath.
    counts: [4, 4, 4, 4, 4, 4, 4, 4, 2, 2, 4, 1, 4, 2, 3],
  },
] as const;

export function starterDeck(set: string): DeckData | undefined {
  const template = STARTER_DECKS.find(entry => entry.set === set);
  if (!template) return;
  return {
    ...emptyDeck(template.name),
    eggs: [{ number: `${set}-01`, count: 4 }],
    main: template.counts.map((count, index) => ({
      number: `${set}-${String(index + 2).padStart(2, "0")}`,
      count,
    })),
  };
}
