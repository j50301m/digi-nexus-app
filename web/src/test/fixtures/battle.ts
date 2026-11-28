// Shared battle fixtures for automated tests.
import type {
  Action,
  Decision,
  InstanceView,
  MatchState,
  Phase,
  PlayerSideView,
  PlayerView,
  StackSlotView,
} from "../../types";
import type { CardMap } from "../../features/battle/format";

/** A DigiXros material-spec heading the way the engine sends one: four languages, no i18n. */
const xrosSpec = (en: string, ja: string, zhHant: string, zhHans: string) => ({
  en,
  ja,
  zh_hant: zhHant,
  zh_hans: zhHans,
});

export type MockScene = "board" | "block" | "target" | "mulligan" | "cards" | "xros" | "grouped" | "groupedTie";

// A Tamer + an Option, always injected so the Tamer / Option-Delay lanes are demonstrable
// even when the (Digimon-heavy) card search doesn't return any.
const MOCK_TAMER = "MOCK-TAMER";
const MOCK_OPTION = "MOCK-OPTION";
const EXTRA_CARDS: CardMap = {
  [MOCK_TAMER]: {
    name: "Tamer (mock)",
    colors: ["blue"],
    card_type: "Tamer",
    play_cost: 3, // Tamers/Options have a play cost but no digivolve cost.
    effect: "[All Turns] [Once Per Turn] When one of your Digimon attacks, gain 1 memory.",
    security_effect: "[Security] Activate this Tamer's effects, then place it.",
  },
  [MOCK_OPTION]: {
    name: "Option · Delay (mock)",
    colors: ["green"],
    card_type: "Option",
    play_cost: 2,
    effect: "[Main] <Delay> · Trash this in your next turn to draw 2 cards.",
  },
};

/** A simple ~14-card fallback set (name tiles) so the page renders with no backend at all. */
export const FALLBACK_CARDS: CardMap = (() => {
  const colors = ["red", "blue", "yellow", "green", "black", "purple"];
  const m: CardMap = {};
  for (let i = 1; i <= 13; i++) {
    const level = 3 + (i % 4); // Lv.3..6
    m[`M-${i}`] = {
      name: `Digimon ${i}`,
      level,
      dp: 2000 + (i % 6) * 1000,
      // Vary cost so the hand cost/evo circles are demonstrable; a Lv.3 rookie has no digivolve cost.
      play_cost: 2 + (i % 6),
      digivolve_cost: level >= 4 ? level - 3 : null,
      colors: [colors[i % colors.length]],
      card_type: "Digimon",
      effect: `[On Play] Mock printed effect #${i}.`,
      inherited_effect: `[Your Turn] When attacking, mock inherited effect #${i}.`,
      security_effect: `[Security] Mock security effect #${i}.`,
    };
  }
  return m;
})();
export const FALLBACK_NUMS = Object.keys(FALLBACK_CARDS);

/** Pile entries are written bottom → top; a bare string is a face-up slot, an object spells out
 * a face-down one (`card` omitted = the opponent's view of it). */
function inst(iid: number, stack: (string | StackSlotView)[], extra: Partial<InstanceView> = {}): InstanceView {
  const slots: StackSlotView[] = stack.map((s) => (typeof s === "string" ? { card: s, face_down: false } : s));
  return {
    iid,
    suspended: false,
    played_this_turn: false,
    stack: { Visible: { stack: slots } },
    links: { Visible: [] },
    effective_dp: null,
    modifiers: [],
    ...extra,
  };
}

function decisionFor(scene: MockScene, topYou: string, srcYou: string, handCards: string[]): Decision | null {
  switch (scene) {
    case "board":
      return null;
    case "block":
      // The opponent (iid 11) is attacking the player; pick one of your Blockers (iid 1).
      return {
        chooser: 0,
        kind: { ChooseDigimon: { options: [1], min: 0, max: 1 } },
        prompt: { source: null, timing: null, intent: "Block", attack: { attacker: 11, target: "Player" } },
      };
    case "target":
      // An inherited [When Attacking] effect choosing an opponent Digimon.
      return {
        chooser: 0,
        kind: { ChooseDigimon: { options: [11, 12], min: 1, max: 1 } },
        prompt: { source: topYou, timing: "WhenAttacking", intent: "Choose", inherited_from: srcYou },
      };
    case "mulligan":
      return { chooser: 0, kind: "YesNo", prompt: { source: null, timing: null, intent: "Mulligan" } };
    case "cards":
      // A mixed-zone pick — the modal partitions into Hand / Trash sections.
      return {
        chooser: 0,
        kind: {
          ChooseCards: {
            options: handCards.slice(0, 3),
            min: 1,
            max: 1,
            zones: ["Hand", "Hand", "Trash"],
          },
        },
        prompt: { source: topYou, timing: "OnPlay", intent: "Choose" },
      };
    case "grouped":
      // An OVERLAPPING mandatory grouped reveal-add (both slots list card 0): the picker runs
      // in assignment mode — the tile picks for the section it was clicked in, its twin in the
      // other section reads "taken", and confirm demands the max-matching two adds.
      return {
        chooser: 0,
        kind: {
          ChooseGrouped: {
            options: handCards.slice(0, 3),
            groups: [
              { label: { Key: "ghost" }, eligible: [0, 1], min: 1, max: 1 },
              { label: { Key: "liberator" }, eligible: [0], min: 1, max: 1 },
            ],
            zones: [],
            min_total: 0,
          },
        },
        prompt: { source: topYou, timing: "OnPlay", intent: "Choose" },
      };
    case "groupedTie":
      // BOTH requirements' sole candidate is the SAME card (the BT5-009 "one Shoutmon DX
      // revealed" endgame): the forced preselect assigns it to the first section, the second
      // stays at 0/1 — legally complete (max matching = 1), so confirm is enabled while the
      // drained section's badge must NOT read as met (a green 0/1 contradicts its number).
      return {
        chooser: 0,
        kind: {
          ChooseGrouped: {
            options: handCards.slice(0, 2),
            groups: [
              { label: { Key: "shoutmon" }, eligible: [0], min: 1, max: 1 },
              { label: { Key: "blitz" }, eligible: [0], min: 1, max: 1 },
            ],
            zones: [],
            min_total: 0,
          },
        },
        prompt: { source: topYou, timing: "OnPlay", intent: "Choose" },
      };
    case "xros":
      // The DigiXros material pick — per-spec groups, zone tags, ≥1 overall.
      return {
        chooser: 0,
        kind: {
          ChooseGrouped: {
            options: handCards.slice(0, 4),
            groups: [
              { label: { Text: xrosSpec("[Greymon]", "[グレイモン]", "[暴龍獸]", "[暴龙兽]") }, eligible: [0, 1], min: 0, max: 1 },
              { label: { Text: xrosSpec("[Xros Heart] Lv.4", "[クロスハート] Lv.4", "[Xros Heart] Lv.4", "[Xros Heart] Lv.4") }, eligible: [2], min: 0, max: 1 },
              { label: { Key: "wildcard" }, eligible: [3], min: 0, max: 1 },
            ],
            zones: ["Hand", "Battle", "UnderTamer", "Battle"],
            min_total: 1,
          },
        },
        prompt: { source: topYou, timing: null, intent: "Choose" },
      };
  }
}

/** Build a fixture [`MatchState`] from available card numbers + their display data. */
export function buildMockState(nums: string[], baseCards: CardMap, scene: MockScene): MatchState {
  const cards: CardMap = { ...baseCards, ...EXTRA_CARDS };
  const pool = nums.length >= 13 ? nums : FALLBACK_NUMS;
  const n = (i: number) => pool[i % pool.length];

  const you: PlayerSideView = {
    is_viewer: true,
    trash: [n(0), n(1), n(2)],
    battle: [
      // A Digimon with a 3-card stack + live DP and modifiers (DP chip, granted keyword, restriction).
      inst(1, [n(0), n(1), n(2)], {
        effective_dp: 5000,
        // Two "change the original DP" effects landed this turn; only the later one is
        // in force, so the first must read as struck through rather than as a rival number.
        modifiers: [
          { Superseded: { BaseDp: 1000 } },
          { BaseDp: 3000 },
          // Card-info chips carry their value. The bare `Restrict` forms below them are
          // what a replay frozen still holds — both shapes must render.
          { OverrideColors: ["White"] },
          { NameOverride: "スカモン" },
          // Struck — this card has a printed DP and a "change the original DP" on top, so
          // the treat-as number is the base of nothing. The engine never emits it un-struck here.
          { Superseded: { TreatedAsDigimon: 3000 } },
          { Restrict: "OverrideColors" },
          { Restrict: "NameOverride" },
          { Restrict: "TreatedAsDigimon" },
          { Restrict: "MinDp" },
          { MinDp: 1000 },
          { AddTiming: { from: "OnDeletion", added: "EndOfAttack" } },
          { AddTrait: ["Three Musketeers", "三銃士", "三槍手", "三枪手"] },
          { Dp: 2000 },
          { Keyword: { name: "Blocker", value: null } },
          { Restrict: "Attack" },
        ],
      }),
      // A DP-less card carrying modifiers — BT18-078 recolours "1 of your opponent's
      // Digimon or Tamers", and this lane used to render an empty chip row for it. The struck DP
      // delta is the rule the widened list had to re-apply: with no DP, it applies to nothing.
      // Face-down cards under a Tamer are slots of its own pile (bottom first), so the mock
      // board exercises the mixed face-up/face-down list the inspector renders.
      inst(2, [{ card: n(9), face_down: true }, { face_down: true }, MOCK_TAMER], {
        modifiers: [
          { OverrideColors: ["White"] },
          { Restrict: "Attack" },
          { Superseded: { Dp: 2000 } },
        ],
      }), // Tamer lane
      inst(4, [MOCK_OPTION]), // Option/Delay lane
    ],
    breeding: [inst(3, [n(3)])],
    hand: { Owned: [n(4), n(5), n(6), n(7), n(8)] },
    deck_count: 30,
    egg_deck_count: 4,
    security_count: 5,
    // A face-up card at the BOTTOM (the EX12-072 / ST22-10 idiom) — demos the pile paint
    // order (it must sit UNDER every back) and the security-order popup.
    security_faceup: [{ from_top: 4, card: n(9) }],
    hidden_count: 0,
  };

  const opp: PlayerSideView = {
    is_viewer: false,
    trash: [n(9)],
    battle: [
      inst(11, [n(10)], { suspended: true, effective_dp: 4000 }), // suspended → 90° tapped demo
      inst(12, [n(11), n(12)], { effective_dp: 12000 }),
    ],
    breeding: [],
    hand: { Hidden: { count: 5 } },
    deck_count: 34,
    // 0 on purpose — demos the exhausted egg deck rendering as an empty slot.
    egg_deck_count: 0,
    security_count: 5,
    security_faceup: [],
    hidden_count: 0,
  };

  const view: PlayerView = {
    viewer: 0,
    turn: 0,
    phase: "Main" as Phase,
    memory: 3,
    turn_count: 5,
    winner: null,
    players: [you, opp],
  };

  const legal_actions: Action[] = [
    { PlayFromHand: { player: 0, idx: 0 } },
    { UseOption: { player: 0, hand_idx: 2 } },
    { Digivolve: { player: 0, hand_idx: 1, target: 1 } },
    { Link: { player: 0, source: 1, target: 1 } }, // same hand→target as Digivolve ⇒ ambiguity menu
    // A DNA line onto the same target ⇒ the menu also offers "DNA: 1 + 3 → hand card".
    { DnaDigivolve: { player: 0, hand_idx: 1, sources: [1, 3] } },
    { Attack: { attacker: 1, target: "Player" } },
    { Attack: { attacker: 1, target: { Digimon: 11 } } },
    { ActivateMain: { iid: 2 } },
    "AdvancePhase",
    "Pass",
  ];

  return {
    match_id: "mock",
    to_act: 0,
    view,
    decision: decisionFor(scene, n(2), n(1), [n(4), n(5), n(6), n(7), n(8)]),
    legal_actions,
    winner: null,
    cards,
    events: [],
  };
}
