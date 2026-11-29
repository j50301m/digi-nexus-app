export interface EffectRef { card: string; id: string }
export interface CardRevision {
  kind: "rule_conversion" | "draw_memory_order" | "ex4_073_repeat" | "lm_020_immunity";
  source_url: string;
}
export interface TextReference { card: string; language: Locale; field: "effect" | "inherited_effect" | "security_effect"; source_url: string; source_sha256: string }
export type TextOrigin = { kind: "official_correction"; reference: TextReference } | { kind: "unofficial_translation"; reference: TextReference; reviewed_by: string; reviewed_at: string; text_sha256: string };
export type TextOrigins = Partial<Record<TextReference["field"], TextOrigin>>;
export interface EffectTextDisplay { heading?: string; text: string; note?: CardRevision; origin?: TextOrigin }

export type Locale = "en" | "ja" | "zh-Hant" | "zh-Hans";

/** One alt-art print's image (mirrors backend `ArtImage`). */
export interface ArtImage {
  parallel_id: number;
  image_path?: string | null;
  rarity?: string | null;
}

/** One language's display data for a card (mirrors backend `Localized`). */
export interface Localized {
  name: string;
  effect?: string | null;
  inherited_effect?: string | null;
  security_effect?: string | null;
  digi_types: string[];
  image_path?: string | null;
  /** Every print (incl. base) for this language, sorted by parallel_id. */
  arts: ArtImage[];
}

/** A search result: one per card (by card_number), carrying all languages. */
export interface SearchDoc {
  id: string;
  card_number: string;
  colors: string[];
  card_type: string;
  level?: number | null;
  dp?: number | null;
  play_cost?: number | null;
  attribute?: string | null;
  form?: string | null;
  rarity?: string | null;
  langs: Record<string, Localized>;
  /** §2-3-4-6: the copy cap this card prints for its own card number; absent when it prints none. */
  deck_copy_limit?: number | null;
  also_card_numbers?: string[];
}

export interface SearchPage {
  hits: SearchDoc[];
  total: number;
  page: number;
  limit: number;
}

export interface SearchParams {
  q?: string;
  colors: string[];
  cardTypes: string[];
  attributes: string[];
  rarities: string[];
  levels: number[];
  costs: number[];
  page: number;
  limit: number;
}

// ---- detail (GET /v1/cards/{number}) ----

export interface DigivolveRequirement {
  colors: string[];
  level: number | null;
  /** `null` when the official page's cost cell carried no readable number. */
  cost: number | null;
}

export interface CardLocalizationDto {
  text_origins?: TextOrigins;
  effect_note?: CardRevision;
  language: string;
  parallel_id: number;
  rarity?: string | null;
  name: string;
  effect?: string | null;
  inherited_effect?: string | null;
  security_effect?: string | null;
  digi_types: string[];
  image_path?: string | null;
}

export interface CardDetail {
  card_number: string;
  colors: string[];
  card_type: string;
  level?: number | null;
  dp?: number | null;
  play_cost?: number | null;
  attribute?: string | null;
  form?: string | null;
  digivolve_requirements: DigivolveRequirement[];
  /** All prints across all languages; each carries its own parallel_id/rarity. */
  localizations: CardLocalizationDto[];
  /** §2-3-4-6: the copy cap this card prints for its own card number; absent when it prints none. */
  deck_copy_limit?: number | null;
  also_card_numbers?: string[];
}

// ---- battle / match (mirrors backend engine-core + DTOs) ----
//
// These mirror serde's *externally-tagged* enum encoding exactly: a unit variant
// is the bare string ("AdvancePhase"), a single-field tuple variant is
// `{ Variant: value }`, and a struct variant is `{ Variant: { ...fields } }`.
// The frontend never constructs rules — it echoes whatever the server lists in
// `legal_actions` back verbatim — so these types only need to round-trip JSON.

export type Phase = "Unsuspend" | "Draw" | "Breeding" | "Main";

/** The memory cost an action would pay, computed by the engine (all reductions/
 * surcharges included). `min === max` ⇒ exact; they differ when the cost depends on choices
 * made after the action starts (a multi-line digivolve, a DigiXros's material count). */
export interface ActionCost {
  min: number;
  max: number;
}

export type HandView = { Owned: string[] } | { Hidden: { count: number } };
/** One slot of a field instance's pile (mirrors engine `StackSlotView`). `card` is absent when
 * the slot is face down and the viewer may not identify it (§4-7-9/10 — the opponent); the
 * owner's own view and the omniscient replay carry the id with `face_down` still set. */
export interface StackSlotView {
  card?: string;
  face_down: boolean;
}
// The single-variant wrappers stay because every live frame and every persisted replay frame
//  is serialized in this shape.
export type StackView = { Visible: { stack: StackSlotView[] } };
export type LinksView = { Visible: string[] };

/** A serializable display projection of one active engine `Modifier` (mirrors engine
 * `ModifierView`). `name`/tags are stable machine identifiers — map via `play.kw.*` /
 * `play.immune.*` / `play.restrict.*`, falling back to the raw tag. */
export type ModifierView =
  | { DigivolveToLevel: number }
  | { AttackUnsuspendedLevelAtMost: number }
  | { Dp: number }
  | { BaseDp: number } // (BT1-105 Blast Fire): the original DP was changed to this value
  | { Keyword: { name: string; value: number | null } }
  | { Immune: string }
  | { UnderCardGuard: PromptText }
  | { Restrict: string }
  | { Color: string } // NEW-5: "also treated as [colour]" — tag is the colour name
  | { PlayCost: number } // N2 (BT16-060): a turn play-cost debuff on a board Digimon
  // The wrapped contribution LOST its §15-12 competition (a later "change the original
  // DP", a persistent override) — still listed, but not the one in force. Only the server can say:
  // the class that decides (timed vs persistent) never crosses the wire.
  | { Superseded: ModifierView }
  // The three card-info chips that used to be value-less `Restrict` tags. A replay frozen
  //  still carries those tags, so the `Restrict` branch must keep handling them.
  | { OverrideColors: string[] }
  | { NameOverride: string }
  | { TreatedAsDigimon: number }
  // The DP floor's value. A replay frozen before it carries `{Restrict:"MinDp"}`.
  | { MinDp: number }
  | { AddTrait: [string, string, string, string] }
  | { AddTiming: { from: string; added: string } };

export interface ProtectedSource {
  position: number;
  opponent_only: boolean;
  name?: PromptText | null;
  alias: boolean;
}
export interface DpReduction {
  source: string;
  source_owner: number;
  effect_ref?: EffectRef | null;
  invoked_from?: string | null;
  when?: string | null;
  granted: boolean;
  inherited: boolean;
  link: boolean;
  persistent_index?: number | null;
  delta: number;
  count: number;
}
export interface DpExplanation {
  card: CardRef;
  before: number;
  after: number;
  reductions: DpReduction[];
}
export type LeaveReason = "EffectMove" | "EffectTrash" | "OptionOnTop" | "DigimonWithoutDp" | "FaceDown";

export interface InstanceView {
  lasting_effects?: InstanceEffectView[];
  acquired_effects?: { source: string; position: number; copies: number; effects: EffectRef[] }[];
  protected_sources?: ProtectedSource[];
  iid: number;
  suspended: boolean;
  played_this_turn: boolean;
  /** The ONE real pile, bottom → top: the last slot is the active top card, every slot below it
   * is a digivolution card (§4-3-2, face-down ones included — so the count is
   * `stack.length - 1`). A Tamer's face-down stored cards are slots of this same pile. */
  stack: StackView;
  links: LinksView;
  /** Effective field DP (printed + active modifiers), or null when the card has no DP. */
  effective_dp: number | null;
  /** Modifiers active in this instance’s current field zone, for the inspector. */
  modifiers: ModifierView[];
}

/** One FACE-UP card in a security stack — public to both seats (mirrors engine
 * `SecurityFaceUp`). `from_top` 0 = the top of the stack (the next card a check reveals). */
export interface SecurityFaceUp {
  from_top: number;
  card: string;
}

export interface PlayerSideView {
  is_viewer: boolean;
  trash: string[];
  trash_count?: number;
  battle: InstanceView[];
  breeding: InstanceView[];
  hand: HandView;
  /** Physical total; absent in older frozen replays. */
  hand_count?: number;
  declared_cards?: { card: string; from: CardZone }[];
  deck_count: number;
  egg_deck_count: number;
  security_count: number;
  /** Face-up security cards (public, both seats); face-down cards stay count-only. */
  security_faceup: SecurityFaceUp[];
  hidden_count: number;
}

export type FieldEffectCondition = "DigiBurst" | { Any: FieldEffectCondition[] } | { Color: string } | { LevelAtMost: number } | { LevelAtLeast: number } | { DigivolutionCardsAtMost: number } | { PlayCostAtMost: number } | { DpAtMost: number } | { Suspended: boolean } | { Trait: PromptText } | { Keyword: { name: string; value: number | null } };

export type FieldEffectExpiry = { TurnEnd: { turn_count: number; player: number } } | "AttackEnd" | { NextUnsuspend: { player: number } } | "Permanent" | "EveryTurnEnd";
export interface FieldEffectOrigin {
  granted_by?: FieldEffectOrigin[];
  card: string;
  controller?: number | null;
  effect_ref: EffectRef | null;
  actor?: number | null;
  source_instance?: number | null;
  granter?: number | null;
  acquired?: boolean;
  inherited?: boolean;
  link?: boolean;
  granted?: boolean;
  invoked_from?: string | null;
}
export interface InstanceEffectView {
  kind: "Modifier" | "GrantedEffect" | { SkipUnsuspend: { dp_at_most: number | null } } | { Processing: PromptText };
  state: "Active" | "Inactive" | "Scheduled";
  origin: FieldEffectOrigin | null;
  expiry: FieldEffectExpiry | null;
  repeated: boolean;
  modifiers: ModifierView[];
  granted_effect: EffectRef | null;
}

export interface FieldEffectView {
  kind: string;
  affected: number[];
  subject: string;
  expiry: FieldEffectExpiry;
  origin: FieldEffectOrigin | null;
  modifiers: ModifierView[];
  conditions: FieldEffectCondition[];
  value: number | null;
  granted_effect: EffectRef | null;
}

export type GameResult = { kind: "win"; player: 0 | 1 } | { kind: "draw" };

export interface PlayerView {
  field_effects?: FieldEffectView[];
  viewer: number;
  turn: number;
  phase: Phase;
  /** §4-1 shared marker, from player 0's view (+ = toward p0). Flip the sign for the viewer. */
  memory: number;
  turn_count: number;
  winner?: number | null;
  result?: GameResult | null;
  players: [PlayerSideView, PlayerSideView];
  assembly_notes?: [string, PromptText][];
}

export type AttackTarget = "Player" | { Digimon: number };
export type XrosMaterial = { Hand: number } | { Battle: number };
/** §10-1-1 link source: a bare number = hand index; a map = battle iid. */
export type LinkSource = number | { battle: number };

export interface MaterialPreview { costs: (number | null)[]; destination: Zone }

export type Action =
  | "AdvancePhase"
  | "Pass"
  | "OpenTurn"
  | { PlayFromHand: { player: number; idx: number } }
  | { ActivateMain: { iid: number } }
  | { ActivateHandMain: { player: number; hand_idx: number } }
  | { ActivateTrashMain: { player: number; trash_idx: number } }
  | { Digivolve: { player: number; hand_idx: number; target: number } }
  | { UseOption: { player: number; hand_idx: number } }
  | { Link: { player: number; source: LinkSource; target: number } }
  | { Attack: { attacker: number; target: AttackTarget } }
  | { DigiXros: { player: number; hand_idx: number; materials: XrosMaterial[] } }
  // §7-3 Assembly initiation template — `trash_indices` stays empty; the engine collects
  // the materials interactively via decisions after the action is submitted.
  | { Assembly: { player: number; hand_idx: number; trash_indices: number[] } }
  | { DnaDigivolve: { player: number; hand_idx: number; sources: [number, number] } }
  | { BurstDigivolve: { player: number; hand_idx: number; target: number; tamer: number } }
  | { AppFusion: { player: number; hand_idx: number; target: number; link_from: number } };

export type Answer =
  | { Iids: number[] }
  | { Indices: number[] }
  | { Number: number }
  | { Bool: boolean }
  // The answer to a `ChooseRevealedRoles` window — one option-index set per role,
  // parallel to the kind's `roles` (an empty set = that role takes nothing).
  | { RoleIndices: number[][] }
  | { Optional: Answer | null }
  | { LoopCount: string };

/** Which value a field sum-capped pick adds up (engine `SumAxis`). Display only on the client:
 * the per-candidate numbers arrive in the decision's `values`. */
export type SumAxis = "Dp" | "PrintedPlayCost" | "Level";

export type DecisionKind = { Optional: { selection: SelectionKind } } | SelectionKind;

export type SelectionKind =
  | "DeclareLoopCount"
  | "Confirm"
  | { ChooseDigimon: { options: number[]; min: number; max: number; allow_none?: boolean } }
  // Choose EXACTLY `count` field Digimon from `options` (by iid) WITH REPETITION — the same
  // instance up to its parallel `caps` entry (ST24-06 under-Tamer trash: one window, each
  // stored-holding Tamer selectable up to its stored count). Answered with `{ Iids }` (a
  // length-`count` multiset; duplicates allowed).
  | { ChooseDigimonMulti: { options: number[]; count: number; caps: number[] } }
  // Choose any number of field cards (`options`, by iid) whose total on `axis` is `dp_cap` or
  // less (ST7-12 total DP; BT8-105 total printed play cost; BT17-051 total level). `values` is
  // parallel to `options` — each candidate's value on that axis, computed by the engine — and is
  // what the window adds up; `axis` only names the unit. The empty set is always legal; the
  // engine re-validates the chosen subset's sum. Answered with `{ Iids }`.
  // `values` is parallel to `options` (each candidate's value on `axis`, engine-read). Optional
  // because a step serialized by an older engine carries neither `values` nor `axis`.
  | { ChooseDigimonSumCapped: { options: number[]; values?: number[]; dp_cap: number; axis?: SumAxis } }
  // `zones` (when present) is parallel to `options`: each candidate's source zone, so a pick that
  // spans hand+trash (ST23-15) can tag every option and keep two copies of one card distinct.
  // `hidden` (when present) is parallel to `options`: a `true` entry marks a face-down card the
  // chooser may not identify (§4-7-9/10 — an opponent's face-down digivolution card), and its
  // `options` entry is the engine's HIDDEN_OPTION placeholder `"?"` rather than a card number.
  // Such an option is still selectable — the player picks a position, not a card.
  // `piles` (when present) is parallel to `options`: the iid of the field instance whose pile the
  // option sits in, each host's slots contiguous and listed bottom first. It marks the pick as one
  // over the cards UNDER instances, so the window can number each tile by its position in its own
  // pile, group by host, and name those cards after the host's card type (§4-3-2/§4-8 — only the
  // cards under a Digimon are digivolution cards).
  // `positions` (when present) is parallel too: the option's REAL slot in that pile, 0 = the
  // bottom. A pick that offers only SOME of a pile sends it, because counting the options would
  // then number the tiles differently from the pile the inspector shows. Absent ⇒ count.
  | {
      ChooseCards: {
        locations?: (PickLocation | null)[];
        options: string[];
        min: number;
        max: number;
        allow_none?: boolean;
        zones?: CardZone[];
        name_keys?: string[];
        hidden?: boolean[];
        piles?: number[];
        positions?: number[];
      };
    }
  // Choose any number of ZONE cards (`options`, by card number) whose total value (`values`,
  // parallel — each card's printed play cost) is `cap` or less (BT24-078 "play up to 4 play
  // cost's total worth from your trash"). Empty always legal. Answered with `{ Indices }`.
  | { ChooseCardsSumCapped: { min_count?: number; max_count?: number; owners?: number[]; locations?: (PickLocation | null)[]; piles?: number[]; positions?: number[]; options: string[]; zones?: CardZone[]; values: number[]; cap: number; min_total?: number; axis?: SumAxis } }
  | { ChooseMaterials: MaterialChoice & { requirements: GroupLabel[]; min: number; optional?: boolean; preview?: MaterialPreview } }
  | { OrderCards: MaterialChoice & { selected: number[] } }
  // Pick from `options` under PER-GROUP count constraints — one labelled group per requirement
  // ("add 1 green Digimon AND 1 green Tamer among these 3"). Each group lists the eligible option
  // indices + its min/max; the engine pre-computed eligibility. Answered with `{ Indices }`.
  // `combos` (when present,): the answer must be EXACTLY one of these index sets
  // (order-insensitive) — cross-group dependencies (the DNA window); grey options that extend
  // the current selection into no combo.
  // `headings_always`: print a group's heading even when it is the only group — the prompt is the
  // engine's "choose the materials" and the heading is where the line's requirement is stated.
  | { ChooseGrouped: {
        allow_none?: boolean; options: string[]; groups: PickGroup[]; locations?: (PickLocation | null)[]; zones?: CardZone[]; zone_limits?: PickZoneLimit[]; min_total?: number; combos?: number[][]; color_sets?: string[][]; headings_always?: boolean } }
  // `sense`: what the magnitude MEANS for the declaring player — a hint for automated
  // answerers (the bot), not a legality claim; every value in [min, max] stays legal.
  | { ChooseNumber: { min: number; max: number; sense: NumberSense } }
  // Mode labels are 4-language PromptTexts (card-authored display text), or a
  // language-neutral slug repeated in every field for engine-system modes (breeding
  // `hatch`/`move`/`nothing`, attack-window `decline`/`player`/`<iid>`).
  // `target_iids` (parallel to labels, absent for plain mode picks): the field Digimon a
  // mode targets, so attack-window targets render as the actual card, not a bare iid.
  | { ChooseMode: { labels: PromptText[]; decline?: number | null; target_iids?: (number | null)[] } }
  | "YesNo"
  // Number(i < options.length) chooses the next effect without overriding batch refusal.
  // Number(options.length) chooses default order without changing refusal authorization.
  // Number(options.length + 1) authorizes batch refusal only when prompt.pending_skip.can_skip.
  // The server owns optional-part refusal, required processing, and authorization lifetime.
  | { ChoosePendingEffect: { options: PendingEffectView[] } }
  // (§15-8-5-4): several immediate reactions can respond to ONE pending
  // leave-family event (deletion / bounce / to-security / digivolution-card trash) —
  // pick which ONE activates. Answered with `{ Number: n }`: `n < options.length`
  // activates option n (its activation gate pre-answered YES; its own sub-picks still
  // ask); `n === options.length` activates none (the event proceeds).
  | { ChooseReaction: { options: ReactionOption[] } }
  // ONE window for a reveal that used to be asked as SERIAL questions ("add 2 [Blue
  // Flare] cards to your hand AND play 1 [Kiriha Aonuma] among them" — BT10-097). `options` is
  // the whole reveal in list order (every revealed card is a tile, as in a grouped reveal pick);
  // each role is one of the old questions with its own label and count constraints. Cross-role
  // exclusivity is unconditional — one card satisfies at most one role — and the engine
  // re-validates role-by-role, so the UI's live greying is a hint, never the rule. Answered
  // with `{ RoleIndices }`, one index set per role, parallel to `roles`.
  | { ChooseRevealedRoles: { options: string[]; roles: RevealRole[]; optional?: boolean } };

/** One role of a `ChooseRevealedRoles` window (mirrors engine `RevealRole`): one of the questions
 * the effect used to ask serially over the same reveal. `label` is the role's own card-authored
 * 4-language question text (what taking a card here DOES); `groups` mirrors `ChooseGrouped` — a
 * single-requirement role is a one-group role. */
export interface RevealRole {
  label: PromptText;
  groups: PickGroup[];
}

/** One reaction offered by a `ChooseReaction` menu (mirrors engine `ReactionOption`).
 * Display only — the answer is the option's index. */
export interface ReactionOption {
  effect_ref?: EffectRef | null;
  /** The acting face: the leaving card for its own keywords, the responder's face for a
   * worded card-effect box. */
  card: string;
  /** Current visible slot; never a persistent card identifier. */
  copy_position?: PromptText | null;
  iid?: number | null;
  /** An engine-fixed keyword tag (localize via `play.kw.*` — same keys as board chips)
   * or a worded effect box with its coarse timing. */
  label: { Keyword: string } | { Effect: EffectTiming | null };
  /** For an inherited box: the under-card it is printed on; for a granted box: the donor. */
  inherited_from?: string | null;
  /** §4-3-5: `inherited_from` is a LINK CARD, not a digivolution source — a `[Link Effect]`
   * comes from a card plugged in sideways. Never call it a digivolution source, and quote the
   * link card's PRINTED effect (its `inherited_effect` never holds that box). */
  link?: boolean;
  granted?: boolean;
  /** The player whose effect installed a granted box — tints hostile grants. */
  granter?: number | null;
}

/** One pending effect offered by a `ChoosePendingEffect` picker (mirrors engine
 * `PendingEffectView`). Display only — the answer is the option's index. */
export interface PendingEffectView {
  processing_label?: PromptText;
  effect_ref?: EffectRef | null;
  /** The acting instance's current face (or the effect's own card when off-field). */
  card: string;
  /** Current visible slot; never a persistent card identifier. */
  copy_position?: PromptText | null;
  iid?: number | null;
  timing?: EffectTiming | null;
  /** For an inherited box: the under-card it is printed on (quote ITS inherited effect).
   * For a granted box: the DONOR card (quote its printed effect — the grant sentence). */
  inherited_from?: string | null;
  /** §4-3-5: `inherited_from` is a LINK CARD, not a digivolution source — a `[Link Effect]`
   * comes from a card plugged in sideways. Never call it a digivolution source, and quote the
   * link card's PRINTED effect (its `inherited_effect` never holds that box). */
  link?: boolean;
  /** The box was granted (installed) by `inherited_from`'s effect. */
  granted?: boolean;
  /** The player whose effect installed a granted box — tints hostile grants. */
  granter?: number | null;
  /** An engine-fixed keyword pending riding the deletion batch ("Fortitude" /
   * "Ascension" — a `play.kw.*` identifier, same convention as `ReactionLabel.Keyword`).
   * Rendered as the ＜keyword＞ tag; such an option has no quotable effect box. */
  keyword?: string | null;
}

/** A group heading (mirrors engine `GroupLabel`): either an i18n slug the UI looks up
 * (`play.group.<Key>`) or text the engine already wrote in all four languages, read the same way
 * every `PromptText` is. One column, two meanings — the tag says which. */
export type GroupLabel = { Key: string } | { Text: PromptText };

/** One count-constrained group within a `ChooseGrouped` decision (mirrors engine `PickGroup`). */
export interface PickGroup {
  label: GroupLabel;
  eligible: number[];
  min: number;
  max: number;
}

export interface PickLocation {
  iid: number;
  position: number | null;
}

export interface PickZoneLimit {
  zone: CardZone;
  max: number;
}

/** Coarse timing label for a prompt / EffectActivated (mirrors engine `EffectTiming`). */
export type EffectTiming =
  | "OnPlay"
  | "OnDigivolve"
  | "WhenAttacking"
  | "OnDeletion"
  | "Security"
  | "Main"
  | "Counter"
  | "Prevent"
  | "AllTurns"
  | "StartOfYourTurn"
  | "StartOfYourMain"
  | "StartOfOpponentTurn"
  | "StartOfOpponentMain"
  | "EndOfYourTurn"
  | "EndOfOpponentTurn"
  | "EndOfAttack";

/** The category of a pending pick (mirrors engine `PickIntent`). Display only — derived
 * from the pick primitive / system decision, NOT a per-card verb (the modal shows the
 * source card's effect text for that). Unit variants are bare strings; `Search` carries
 * the zone being searched. */
/** Why picking an option accomplishes nothing (mirrors engine `NoEffectReason`).
 * Every variant is read off something that already knows — never re-derived here. */
export type NoEffectReason =
  /** §15-1-3 / §15-15-5: the target carries protection this op asks about. */
  | "Immune"
  /** §16-12: the top card is at the level floor, so no digivolution card can be taken. */
  | "BelowFloor"
  /** §16-12: the target holds no digivolution cards at all. */
  | "NothingToPeel"
  /** It would resolve, and the very next §17 check undoes it (DP stays 0). */
  | "UndoneImmediately"
  /** It activates (§15-1-4..6) and processes nothing. What that COSTS is a
   * property of the window, not of this reason — see `noEffect.ts`. */
  | "ResolvesToNothing"
  /** §15-7-5: answering YES on a "by X, Y" gate really pays X, and Y then does nothing. Not
   * `ResolvesToNothing` — here the cost IS paid, which a player may want for its own sake. */
  | "PaidForNothing";

/** Mirrors engine `WarningKind` (externally tagged: unit variants are bare strings). */
export type WarningKind = "SourceLeaves" | "EnteredDies" | { NoEffect: NoEffectReason };

/** A predicted, display-only consequence of answering the open decision a particular way
 * (mirrors engine `ChoiceWarning`). `option` null/absent = answering YES on a gate; a number
 * = picking that option index. */
export interface ChoiceWarning {
  blocked?: BlockedProcessing | null;
  source_zone?: Zone | null;
  option?: number | null;
  kind: WarningKind;
  card?: string | null;
}

export interface BlockedProcessing {
  action: "EffectPlay" | "PlayCostReduction" | "DigivolveCostReduction";
  source?: { controller?: number | null; card: string; turn: "Always" | "YourTurn" | "OpponentTurn" } | null;
}

// Which end of a declared number's range serves the declarer.
// AgainstOpponent = spent on the opponent, more is better (＜De-Digivolve x＞);
// SelfCost = paid from your own resources with nothing scaling off it;
// Tradeoff = a cost that buys a proportional benefit; Position = an index, not a magnitude.
export type NumberSense = "AgainstOpponent" | "SelfCost" | "Tradeoff" | "Position";

export type PickIntent =
  | "Choose"
  | "MayActivate"
  // A yes/no asked after the effect's first question: the effect has already activated and stays
  // activated either way, so this decides one optional processing, not whether the effect happens.
  | "OptionalStep"
  // A yes/no put to the player who is NOT the effect's controller: they pick which half of the
  // effect lands on them, not whether it happens.
  | "AnswerOpponentEffect"
  | { Search: CardZone }
  | "DeclareNumber"
  | "DeDigivolve"
  | "DigivolveCost"
  | "ModeChoice"
  | "Block"
  | "Mulligan"
  | "ArtsDigivolve"
  | "Breeding";

/** Display-only context for a decision: which card's effect is asking, at what timing,
 * and what for (mirrors engine `DecisionPrompt`). Never affects rules. Backend always
 * sends `source`/`timing` (as `null` when absent), so they are present-but-nullable. */
/** Display-only attack context on a block decision (mirrors engine `AttackContext`):
 * who is attacking what, for the indicator line. */
export interface AttackContext {
  /** The attacker's face card — frozen at declaration if it already left the field. */
  attacker_card?: string | null;
  /** The target Digimon's face card at pause time (absent for a player target). */
  target_card?: string | null;
  /** The revealed Security Digimon the attacker is battling at pause time (§13-1-8-3). */
  security_battle?: string | null;
  /** Both sides' DP in that battle. Engine-supplied on purpose — the security
   * side includes the defender's security buffs, which never reach the client, so a DP read
   * off the printed card would be wrong precisely when the comparison decides the game. */
  security_battle_dp?: { attacker: number; security: number } | null;
  /** The DECLARED target when a switch moved the attack — show "originally
   * attacking X" so chained redirect windows stay readable. Absent if it never moved. */
  original_target?: AttackTarget | null;
  original_target_card?: string | null;
  attacker: number;
  target: AttackTarget;
}

/** One card a reveal turned face up, as the dialog draws it. Replaced two
 * position-aligned arrays — the reveal row can now say which copy is which, why a card is greyed
 * out, and why a card printed Lv.5 is being offered for a Lv.6 slot. All display-only. */
export interface RevealedView {
  ordinal?: number | null;
  card: string;
  /** Which slot of the pick's own options this card is; absent when it was not offered. Lets the
   * SAME ordinal appear on the reveal row and on the picker tile below it, which is the only way
   * to tell two copies of one card apart in the row the player actually clicks. */
  option_index?: number;
  /** An earlier pick in this same effect already took this card — a fact, unlike "doesn't
   * qualify", which is an inference and is wrong for exactly this case. */
  taken?: boolean;
  /** This question filtered the reveal and this card did not pass. Decided by the
   * engine, because only the asking side knows whether a filter ran at all — a grouped pick
   * gives every revealed card an `option_index` while filtering one level down in its groups,
   * and a reveal that merely explains the question filtered nothing. Absent = the
   * card is available, which is both the common case and the safe default. */
  unavailable?: boolean;
  /** Reveal-scoped extra level (BT17-068 is Lv.5 and also Lv.6 while revealed). The engine sends
   * the fact; the sentence is built here, from the locale files. */
  also_level?: number;
  /** Reveal-scoped extra name (BT15-060 answers to [Omnimon] only while revealed). */
  also_named?: string[];
}

/** Public references for a protection keyword's actual sacrifice and eligible recipients. */
export interface PreventionContext {
  payer: CardRef;
  targets: CardRef[];
  choose_one: boolean;
}

export interface DecisionPrompt {
  /** Option indices whose click order sets top-to-bottom placement at each destination. */
  selection_order?: number[];
  processing_label?: PromptText | null;
  cause_effect_ref?: EffectRef | null;
  effect_ref?: EffectRef | null;
  reveal_rest?: "DeckBottom" | "DeckTop" | "Trash" | "Hand" | null;
  assembly_notes?: [string, CardZone, PromptText][];
  /** The server rejected this answer without consuming it. */
  answer_rejection?: "CannotCompletePayment" | null;
  /** Server-proven unpayable answer for YesNo; the other answer may still be uncertain. */
  unavailable_bool_answer?: boolean | null;
  untrashable_options?: number[];
  /** Server-owned batch refusal state; absence grants no skip action. */
  pending_skip?: {
    /** Unfinished refusal authorization remains effective for this chooser. */
    active: boolean;
    /** This decision permits new authorization, not a repeat of the same active skip. */
    can_skip: boolean;
    ineffective_options?: number[];
  } | null;
  minimum_cost_option?: number;
  /** Cards delivered only to the authorized chooser for this private inspection. */
  inspection?: { zone: CardZone; cards: RevealedView[] } | null;
  source: string | null;
  /** Printed top box invoked as the source actor's effect; not an inherited or granted box. */
  invoked_from?: string | null;
  timing: EffectTiming | null;
  intent: PickIntent;
  /** Display only: choosing a Counter spends this attack's one counter opportunity. */
  counter_window?: boolean;
  /** Present on any decision raised while an attack is in flight (block, ＜Raid＞ and
   * every mid-attack pick — the engine fills it on pause), absent outside an attack. */
  attack?: AttackContext | null;
  /** When the asking effect is inherited, the digivolution-source card it's printed on
   * (show its inherited-effect text + "from X"); absent for a top/printed effect. */
  inherited_from?: string | null;
  /** §4-3-5: `inherited_from` is a LINK CARD, not a digivolution source — a `[Link Effect]`
   * comes from a card plugged in sideways. Never call it a digivolution source, and quote the
   * link card's PRINTED effect (its `inherited_effect` never holds that box). */
  link?: boolean;
  /** What THIS pick is for: a card-specific already-localized prompt (mirrors engine `PromptText`) —
   * pick the active language's field, NOT i18n. Absent ⇒ the generic intent label suffices. */
  label?: PromptText | null;
  /** The field instance (iid) whose effect raised this pick, so the UI can point at the
   * exact Digimon when several copies of one card are on the board. Absent for an off-field source
   * or an engine-system decision. Display only. */
  source_iid?: number | null;
  /** Display only; the printed source remains separate from the keyword's payment holder. */
  prevention?: PreventionContext | null;
  /** The card whose RESOLVING EFFECT made this decision happen, when that effect is
   * controlled by someone other than the chooser (＜Guard＞ interrupting the opponent's deletion op
   * names the opponent's card). Engine-authoritative — stamped as the pause unwinds through the
   * effect-application frames; absent for the chooser's own triggers. Display only. */
  cause?: string | null;
  /** Printed box borrowed by the causing actor, whose identity remains in `cause`. */
  cause_invoked_from?: string | null;
  /** Which player's card `cause` is (the causing effect's controller; for a granted
   * box, the recorded granter — a cross-side curse is caused by the CURSING player's card even
   * though the granted box runs as the cursed player's own). Absent = the engine did NOT claim
   * a side (blame split across both, a granter already gone, old wire data) — say none. */
  cause_owner?: number | null;
  /** Every card that reduced the Digimon's DP when a rule deletion raised this
   *  decision. `cause` above holds the single one when there IS only one (so its box can be
   *  quoted); with several it is absent and this list is what the dialog summarises. */
  cause_cards?: string[];
  dp_explanations?: DpExplanation[];
  /** The causing box's timing, stamped WITH `cause` — a mid-effect pause delivers no
   * events, so the prompt itself is the only channel that can say which box of `cause` is acting. */
  cause_timing?: EffectTiming | null;
  /** The causing box was GRANTED by `cause` (quote its printed effect, which holds
   * the granted text). */
  cause_granted?: boolean;
  /** The causing box is an INHERITED one printed on `cause` (quote its inherited box). */
  cause_inherited?: boolean;
  /** §4-3-5: the causing box is a `[Link Effect]` and `cause` is the LINK CARD it is printed on —
   * quote that card's PRINTED effect WHOLE (its `inherited_effect` never holds that box, and a card printing
   * two boxes of the same timing cannot be cropped by timing without quoting the other one). */
  cause_link?: boolean;
  /** The display-only consequences of the possible answers. Two producers, one list: the
   * engine stamps what only the asking site knows (the §11-3 counter window's and the §15-4-3
   * picker's inert options, the futile prevents), and the delivery layer APPENDS the
   * dry-run probe's findings. `option` null/absent = answering YES (a gate); a number =
   * picking `options[i]`. */
  warnings?: ChoiceWarning[];
  /** Every card this reveal turned face up, deck-top first, each entry carrying
   * what the dialog needs to describe it. The pick's options hold only the ones that qualify,
   * so this is what lets the dialog show what was passed over. Revealed cards are public
   * (§3-1-2). Display only — the answer is still an index into the pick's own options. */
  revealed?: RevealedView[];
  /** The deletion this decision is about. The paid prevent keywords have no
   * printed text, so without this the window asks for two digivolution cards while saying
   * nothing about what it would be stopping. */
  cause_deletion?: "Battle" | "Effect" | "DpZero" | "Overclock" | null;
}

/** Four already-localized UI strings authored in a card (mirrors engine `PromptText`). */
export interface PromptText {
  en: string;
  ja: string;
  zh_hant: string;
  zh_hans: string;
}

export interface Decision {
  chooser: number;
  kind: DecisionKind;
  prompt: DecisionPrompt;
}

/** A non-field zone (mirrors engine `op::Zone`). */
export type Zone =
  | "Hand"
  | "Trash"
  | "DeckTop"
  | "DeckBottom"
  | "Security"
  | "EggDeck"
  | "Breeding"
  | "BattleArea";
/** A non-field card collection a choice can draw from (mirrors engine `decision::CardZone`). */
export type CardZone = "Resolving" | "Hand" | "Trash" | "Security" | "Deck" | "EggDeck" | "Battle" | "UnderTamer" | "Under" | "Link";
/** Why a Digimon was deleted (mirrors engine `op::Cause`). */
export type Cause = "Battle" | "Effect" | "DpZero" | "Overclock";

/** A reference to a card in a log event (mirrors engine `CardRef`): its name (`card`, the
 * printed number; absent/null = hidden/face-down) and, when it is a field instance, its
 * `iid` (for linking back to the board). The uniform way every event names a card. */
export interface CardRef {
  iid?: number | null;
  card?: string | null;
}

/** A keyword as the engine serializes it (mirrors `Kw`, externally-tagged): a bare string
 * for the unit variants, or `{ SecurityAttack: n }` for the one that carries a value. Map a
 * name via `play.kw.*` (see `keywordLabel` in `features/battle/format.ts`). */
export type Kw =
  | "Blocker"
  | "Rush"
  | "Reboot"
  | "Jamming"
  | "Piercing"
  | "Retaliation"
  | "Raid"
  | "Evade"
  | "Barrier"
  | "Blitz"
  | "Alliance"
  | "Vortex"
  | "Collision"
  | "Progress"
  | "Ascension"
  // Round 3: the ＜Fortitude＞ replay's KeywordActivated attribution line.
  | "Fortitude"
  | "Execute"
  | "Guard"
  // Display-only log tags (an accepted ＜Decode＞/＜Partition＞ reaction) —
  // never grantable engine-side.
  | "Decode"
  | "Partition"
  | "Engage"
  | { SecurityAttack: number };

/** An attack/block restriction (mirrors `Restriction`). Map via `play.restrict.*`. */
export type Restriction =
  | { DigivolveToLevel: number }
  | "Attack"
  | "Block"
  | "AttackPlayers"
  | "Unblockable"
  | "UnblockableByNoDigivolutionCards" // (BT1-034 Ikkakumon)
  | "Unsuspend"
  | "Digivolve"
  | "OnlyAttackSuspended"
  | "AttackDigimon"
  | "Suspend"
  | "WhenDigivolvingEffects"
  | "WhenAttackingEffects"
  | "OnPlayEffects"
  | "AttackTargetChange";

/** One step-by-step fact the engine produced resolving an action (mirrors engine
 * `ClientEvent`). Externally-tagged like the other engine enums. Every card is a [`CardRef`]. */
export type ClientEvent =
  | { LoopStopped: { player: number; repetitions: string } }
  | { CardsInspected: { viewer: number; player: number; zone: "Hand" | "Deck" | "EggDeck" | "Security"; cards: (string | null)[] } }
  | { TurnEndBeforeUnsuspend: { player: number } }
  | { TurnEndPostponed: { player: number } }
  // `granted`: the box was GRANTED by `inherited_from`'s effect (not printed on the actor) —
  // the UI quotes the DONOR's printed effect, never its unrelated inherited box.
  // `prevent_kw` (a `play.kw.*` tag) is set when the activation is an engine-fixed §16 self-protect
  // prevent keyword (Evade/Barrier/ArmorPurge/Scapegoat/Fragment) — these have no printed box, so the
  // UI names the keyword + shows its glossary reminder instead of an empty effect line.
  | { EffectActivated: { processing_label?: PromptText | null; effect_ref?: EffectRef | null; source: CardRef; owner: number; invoked_from?: CardRef | null; timing?: EffectTiming | null; inherited_from?: CardRef | null; granted?: boolean; link?: boolean; prevent_kw?: string | null } }
  | { EffectUnaffected: { card: CardRef; source: CardRef } }
  // §15-7-2: `source`'s "by X" cost was not executed, so the processing after it did not happen.
  | { ProcessingConditionUnmet: { source: CardRef; owner: number } }
  // §15-7-5: the opposite — the "by X" cost WAS executed in full, and the processing after it
  // then did nothing. The board alone cannot show the difference, so the log says it.
  | { PaidForNothing: { source: CardRef; owner: number } }
  // §8-1-2-6: the chosen digivolution line no longer held after the §15-8-5 window, so `card`
  // went back where it came from and nothing digivolved. `source` is the effect that tried.
  // `from` is the Digimon that was digivolving — carried for the thumbnail, so two same-name
  // sources are told apart; the sentence names the effect and the card that went back.
  | { DigivolutionRequirementLost: { source: CardRef; from: CardRef; card: CardRef; owner: number } }
  | { Played: { player: number; card: CardRef } }
  | { Digivolved: { card: CardRef; from?: string | null } }
  | { DigivolutionAdded: { host: CardRef; card: CardRef; from?: CardRef } }
  | { Drew: { player: number; n: number } }
  | { MemoryChanged: { to: number } }
  | {
      Deleted: {
        card: CardRef;
        cause: Cause;
        by?: string | null;
        attack_id?: number | null;
        /** Display only: the cards whose effects reduced this Digimon to 0 DP, when a
         *  §17 rule check deleted it. Empty for every other cause — and note that `by` stays
         *  null here on purpose: that one is the engine's rules channel. */
        dp_explanation?: DpExplanation | null; by_cards?: string[];
      };
    }
  | { DpChanged: { card: CardRef; to: number | null } }
  | { SuspendChanged: { card: CardRef; suspended: boolean } }
  | { LeftField: { reason?: LeaveReason | null; card: CardRef; to: Zone; attack_id?: number | null } }
  | { KeywordChanged: { card: CardRef; keyword: Kw } }
  | { KeywordActivated: { card: CardRef; keyword: Kw; inherited_from?: CardRef | null; attack_id?: number | null } }
  | { Restricted: { card: CardRef; restriction: Restriction } }
  // `switched`: a re-announcement of the in-flight attack's NEW target (＜Raid＞ / effect
  // switch) — rendered as a target update, never as a second attack.
  | { AttackReady: { attack_id: number; attacker: CardRef; target: CardRef | null; proceeds: boolean } }
  | { AttackDeclared: { attack_id?: number | null; owner?: number | null; attacker: CardRef; target?: CardRef | null; switched?: boolean; by_blitz?: boolean } }
  | { Blocked: { attack_id?: number | null; attacker: CardRef; blocker: CardRef } }
  // C1 (BT25-020/057/058): an effect made `attacker` battle `target` — a §14 battle
  // with no attack declaration.
  | { BattleByEffect: { attacker: CardRef; target: CardRef; comparison: "Rules" | "DigivolutionCards" } }
  | { SecurityCardPubliclyRevealed: { player: number; card: CardRef; source?: CardRef | null; controller: number; effect_ref?: EffectRef | null } }
  | { RevealedSecurityReturnedFaceDown: { player: number; card: CardRef; source?: CardRef | null; controller: number; effect_ref?: EffectRef | null } }
  | { SecurityChecked: { attack_id?: number | null; player: number; revealed: CardRef } }
  | { SecurityCardMoved: { attack_id?: number | null; player: number; card: string; to: Zone; to_iid?: number | null } }
  // Field moves retain their source instance identity, including breeding promotions.
  | { Moved: { player: number; from: Zone; to: Zone; cards: (string | null)[]; from_iid?: number | null } }
  | { SecurityDpModified: { player: number; delta: number } }
  | { SecurityShuffled: { player: number } }
  | { SecurityRevealedAll: { player: number; cards: string[] } }
  // N5 (BT20-050/052/055/086): a hidden security card was flipped face up — now public.
  | { SecurityCardFlippedFaceUp: { player: number; card: CardRef } }
  // N1 (BT23-043/045): a face-up security card was flipped back face down — hidden again.
  | { SecurityCardFlippedFaceDown: { player: number; card: CardRef } }
  | { LinkAdded: { host: CardRef; card: CardRef } }
  | { Revealed: { player: number; cards: string[] } }
  | { CardDeclared: { player: number; card: string; from: CardZone } }
  // `de_digivolve`: the trash PEELED from the top (＜De-Digivolve＞) — `cards` is the peel
  // order (old top first) and `card` the settled new top, so the log renders the chain.
  | { StackTrashed: { card: CardRef; cards: string[]; de_digivolve?: boolean } }
  // §16-12: a ＜De-Digivolve＞ legally trashed nothing (no digivolution cards / top ≤ Lv.3).
  | { DeDigivolveNoEffect: { card: CardRef } }
  // M1 (BT11-043 KingSukamon): a Digimon's original card info was overridden by an effect
  // (name → [Sukamon], colour → white, DP → 3000). `name`/`dp` omitted when unchanged; `colors`
  // omitted (or empty) when the colour is unchanged.
  | { CardInfoChanged: { card: CardRef; name?: string | null; colors?: string[]; dp?: number | null } };

export interface CardDisplay {
  text_origins?: TextOrigins;
  effect_note?: CardRevision;
  effect_texts?: Record<string, EffectTextDisplay>;
  name: string;
  image_path?: string | null;
  level?: number | null;
  dp?: number | null;
  colors: string[];
  card_type: string;
  /** Localized attribute (Vaccine/Data/Virus…), form (Rookie/Champion…), and type(s) / trait(s)
   * ("種族", e.g. ["Beast"]). Shown in the inspector meta line; omitted when the card has none. */
  attribute?: string | null;
  form?: string | null;
  digi_types?: string[] | null;
  /** Printed base play cost / cheapest printed digivolve cost (from the engine registry). Optional:
   * omitted when the card has neither (e.g. a Digi-Egg). The hand draws cost/evo circles only when
   * present. */
  play_cost?: number | null;
  digivolve_cost?: number | null;
  /** Printed effect text in the active language (shown in the decision/effect popup). */
  effect?: string | null;
  inherited_effect?: string | null;
  security_effect?: string | null;
}

/** A structural JSON edit — the game-agnostic patch format the board stream uses. Mirrors
 * `live_match::JsonDelta`; `web/src/features/battle/boardDelta.ts` applies it. */
export type JsonDelta =
  | { set: unknown }
  | { obj: Record<string, JsonDelta> }
  | { arr: { at: Record<string, JsonDelta>; len: number; tail?: unknown[] } };

/** One board a push passed THROUGH, as a patch on that push's authoritative `view`.
 * Mirrors `live_match::BoardDelta`. */
export interface BoardDelta {
  /** This board's place in the match's monotone board stream. */
  seq: number;
  /** The board this patch applies to — always the push's `board_seq` (i.e. its `view`). */
  base_seq: number;
  /** How many of the push's delivered `events` had fully landed on this board. */
  events_len: number;
  /** `Settled` = a rules batch closed here; `TurnHandover` = the turn flipped. */
  kind: "Settled" | "TurnHandover";
  patch: JsonDelta;
  /** The server's hash of this board — the client's proof it applied the patch correctly. */
  board_hash: string;
}

export interface MatchState {
  revision?: number;
  text_review_required?: boolean;
  match_id: string;
  to_act: number;
  /** While the engine is paused: WHO is choosing (identity only — never the choice itself).
   * Lets the watching client show "opponent is deciding…" instead of dead air. */
  pending_chooser?: number | null;
  /** Public attack pause; carries no private choice options. Absent on older servers. */
  pending_attack?: boolean;
  /** While paused: intent is visible only to the chooser, except Mulligan, which is public
   * to both seats for the simultaneous-mulligan pre-prompt and waiting hints. */
  pending_intent?: PickIntent | null;
  view: PlayerView;
  /** The board-stream position of `view`. */
  board_seq?: number;
  /** The seq this client should be holding. A mismatch means a push went missing —
   * board, log and animation queue are all short, so the client re-syncs rather than animating
   * onto a board that never existed. `0`/absent = a full snapshot, which re-bases the client. */
  board_base_seq?: number;
  /** The boards this push passed through, so the table advances as each animation
   * plays instead of jumping to `view` once the whole push has been told. */
  board_deltas?: BoardDelta[];
  /** Exact outgoing-seat projection; only local human handovers may carry both seats. */
  handover?: { view: PlayerView; board_deltas: BoardDelta[] };
  decision?: Decision | null;
  legal_actions: Action[];
  /** Engine-computed cost preview per legal action, index-aligned with
   * `legal_actions` (`null` entry = the action pays no memory; absent on older servers). */
  action_costs?: (ActionCost | null)[];
  winner: number | null;
  result?: GameResult | null;
  cards: Record<string, CardDisplay>;
  /** Step-by-step facts from the last committed action (empty/absent while paused). */
  events?: ClientEvent[];
  /** When a bot opponent auto-played several steps in this request, the
   * player-perspective snapshot of EACH bot step (board after the step + that step's events),
   * so the client can replay the bot's turn one step at a time. Empty/absent for
   * human-vs-human; the fields above are the final (back-to-the-human) state. */
  /** Index in `events` where the CURRENT (uncommitted) action's tail starts —
   * the in-progress buffer takes only `events[in_flight_from..]`. */
  /** Full authorized pending history, for logs after reload or a seat handover. */
  in_flight_events?: ClientEvent[];
  in_flight_from?: number;
  /** Log entries this push appended; non-zero clears the in-progress buffer. */
  steps_committed?: number;
  bot_steps?: BotStep[];
  /** Present ONLY on the response for the step a hotseat match just finished — the id
   * of the persisted replay, so the client can link straight to "watch replay". */
  replay_id?: string | null;
  /** Whether the §5-2 opening has committed. While it hasn't, the board is not dealt
   * yet and there is nothing to surrender (the hotseat server refuses a concede with 409), so the
   * table offers "end battle" instead. Not derivable from `steps_committed` (that counts only the
   * steps of the current response). */
  opening_committed?: boolean;
  /** Present only on a CREATE response whose bot opening the engine abandoned: the match exists
   * (201), but its first steps did not resolve in full. Carries the same marker every other
   * abandoned-step path sends, so the table shows the one error line for all of them. */
  fault?: { error: string } | null;
}

/** One auto-played bot step from the human player's perspective. */
export interface BotStep {
  /** This step may pause an attack even though no interactive decision is replayed. */
  pending_attack?: boolean;
  /** The board as the human sees it AFTER this bot step (drives the board re-render). */
  view: PlayerView;
  /** This step's board stream — same contract as `MatchState`, so a bot step
   * animates at the same granularity a human's own does. */
  board_seq?: number;
  board_base_seq?: number;
  board_deltas?: BoardDelta[];
  /** The public facts this bot step produced (for MoveLayer/CutInLayer to animate). */
  events?: ClientEvent[];
  /** The match log's tail seq as of this step's commit — the client reveals its
   * buffered log up to here so the log advances in lockstep with the board animation. */
  log_seq?: number;
  /** Whether this step committed its action (appended a log entry). A paused step carries
   * a stale log_seq, so the seq alone cannot tell committed from paused. */
  committed?: boolean;
  /** Index in `events` where the step's uncommitted tail starts (a step can
   * commit the bot's action AND pause inside the chained turn-opening). */
  in_flight_from?: number;
}

/** One entry of the accumulated game log: a committing engine step (a resolved top-level
 * action, or the game opening with `action` absent) and the public facts it produced.
 * Mirrors backend `state::LogEntry`. */
export interface LogEntry {
  seq: number;
  /** Elapsed-turn counter of the board this step ran on, for "Turn N" grouping. */
  turn_count: number;
  /** The seat that took the action. */
  actor: number;
  /** The resolved top-level action; absent for the game-opening entry. */
  action?: Action | null;
  events: ClientEvent[];
}

/** The game-log response (`GET /v1/matches/{id}/log`): the requested entries plus display
 * data for every card they name. Mirrors backend `handlers::matches::MatchLog`. */
export interface MatchLog {
  text_review_required?: boolean;
  /** Server-authorized seat for this projection, independent of request timing. */
  viewer: number;
  entries: LogEntry[];
  cards: Record<string, CardDisplay>;
}

// ---- replays ----

/** One board a frozen step passed THROUGH, as a patch on its frame's `board`. Mirrors
 * `live_match::ReplayBoard` — the live `BoardDelta` without the transport fields, because a frozen
 * frame is self-contained: `useReplay` numbers these itself and there is no push to miss. */
export interface ReplayBoard {
  /** How many of the frame's OWN `events` had fully landed on this board. */
  events_len: number;
  kind: "Settled" | "TurnHandover";
  patch: JsonDelta;
  /** Hash of the board after applying — the viewer's proof it rebuilt what was frozen. */
  board_hash: string;
}

/** One frozen, full-information replay frame (mirrors backend `live_match::ReplayFrame`). The
 * board is an omniscient `PlayerView` (BOTH sides revealed — the match is over); `events` is the
 * step's public fact stream, replayed to animate the transition into this frame. */
export interface ReplayFrame {
  seq: number;
  turn_count: number;
  actor: number;
  action?: Action | null;
  board: PlayerView;
  events: ClientEvent[];
  /** The boards this step settled on along the way — frozen at the same game-end re-run
   * as `board`, so a replay steps through a turn exactly as the live match did. Absent/empty when
   * the step settled only once. */
  boards?: ReplayBoard[];
}

/** A single replay (`GET /v1/replays/{id}`): metadata + the frozen frame stream + display data
 * for every card the frames can name. Mirrors backend `handlers::replays::ReplayDetail`. */
export interface ReplayDetail {
  text_review_required?: boolean;
  id: string;
  player0_name: string;
  player1_name: string;
  player0_deleted?: boolean;
  player1_deleted?: boolean;
  winner: number | null;
  result?: GameResult | null;
  /** Epoch millis. */
  created_at: number;
  /** The first player (`origin.first`) — the default board-orientation hint. */
  first: number;
  frames: ReplayFrame[];
  cards: Record<string, CardDisplay>;
}

/** One row of the replay history list (`GET /v1/replays`). */
export interface ReplayListItem {
  match_id?: string | null;
  id: string;
  player0_name: string;
  player1_name: string;
  player0_deleted?: boolean;
  player1_deleted?: boolean;
  winner: number | null;
  result?: GameResult | null;
  turn_count: number;
  /** Epoch millis. */
  created_at: number;
  status?: "ready" | "pending" | "unavailable" | "interrupted";
}

// ---- online play over WebSocket ----

/** Room lifecycle, mirrors backend `live_match::RoomPhase`. */
export type RoomPhase = "Waiting" | "Selecting" | "Starting" | "InGame" | "Recovering" | "Interrupted" | "Finished" | "Closed";

/** One lobby row. Never carries deck data. */
/** One polled page of the lobby room list. */
export interface LobbyRoomsPage {
  rooms: RoomSummary[];
  total: number;
}

export interface RoomSummary {
  room_id: string;
  name: string;
  host_name: string;
  phase: RoomPhase;
  seats_filled: number;
  /** The room is password-locked. */
  has_password: boolean;
}

/** The room as THIS client sees it: own choices echoed back; the opponent is presence /
 * readiness booleans only (the server-side type has no opponent-deck field at all). */
export interface RoomView {
  room_id: string;
  binding_version?: string;
  revision?: string;
  match_id?: string | null;
  name: string;
  phase: RoomPhase;
  your_seat: number;
  /** `room_password` is echoed to the HOST only; guests never receive it. */
  you: { display_name: string; deck_code?: string | null; ready: boolean; room_password?: string | null };
  opponent?: { display_name: string; deck_chosen: boolean; ready: boolean; grace_secs?: number | null } | null;
}

/** Machine error codes from the live server, mapped to `online.error.*` i18n keys. */
export type LiveErrorCode =
  | "RateLimited"
  | "ProtectionUnavailable"
  | "NotAuthed"
  | "Unauthorized"
  | "EmailUnverified"
  | "BadMessage"
  | "RoomNotFound"
  | "RoomFull"
  | "RoomPasswordInvalid"
  | "RoomPasswordWrong"
  | "NotInRoom"
  | "RoomLocked"
  | "DeckInvalid"
  | "DeckIllegal"
  | "DeckUnsupported"
  | "DeckRestricted"
  | "NotYourTurn"
  | "NotYourDecision"
  | "IllegalAction"
  | "MatchNotFound"
  | "Conflict"
  | "Internal";

/** Client → server WS frames (internally tagged; embedded Action/Answer keep their
 * external tagging — identical JSON to the hotseat HTTP bodies). */
export type RoomClientMsg = (
  | { type: "LeaveRoom" }
  | { type: "SetRoomPassword"; password?: string | null }
  | { type: "PickDeck"; deck_code: string }
  | { type: "ClearDeck" }
  | { type: "Ready" }
  | { type: "Unready" }
  | { type: "Act"; action: Action }
  | { type: "Answer"; answer: Answer; match_nonce: number }
  | { type: "LeaveMatch" }
 ) & { room_id?: string };

export type ClientMsg =
  | RoomClientMsg
  | { type: "Hello"; token: string; lang: string }
  | { type: "SetLang"; lang: string }
  | { type: "CreateRoom"; name?: string | null; password?: string | null }
  | { type: "JoinRoom"; room_id: string; password?: string | null }
  | { type: "Resync" }
  | { type: "RecoveryReady"; room_id: string }
  | { type: "Ping" };

/** Server → client WS frames. `state` is the same `MatchState` the HTTP endpoints serve. */
export type ServerMsg =
  | { type: "SyncStatus"; state: "reconnecting" | "synchronizing" | "failed" }
  | { type: "Synchronized"; room_binding_version: string; room_id: string | null; sync_token: string; service_epoch?: string }
  | { type: "Hello"; display_name: string; room_binding_version?: string; room_id?: string | null }
  | { type: "RoomState"; room: RoomView }
  | { type: "RoomClosed"; room_id: string }
  | { type: "MatchStarted"; room_id?: string; match_id: string; your_seat: number; state: MatchState; nonce: number; text_review_required?: boolean }
  // `fault` rides the push that carries what an ABANDONED step committed before it gave up:
  // the board and the failure are one frame, because a separate Error frame races the push and
  // the push clears whatever error it lands on.
  | {
      type: "State";
      room_id?: string;
      state: MatchState;
      nonce: number;
      fault?: { code: LiveErrorCode; message: string };
      text_review_required?: boolean;
    }
  | { type: "LogDelta"; room_id?: string; match_id: string; entries: LogEntry[]; cards: Record<string, CardDisplay>; text_review_required?: boolean }
  | { type: "OpponentLeft"; room_id: string; revision?: string; grace_secs: number }
  | { type: "OpponentBack"; room_id: string; revision?: string }
  | { type: "Error"; code: LiveErrorCode; message: string; violations?: RestrictionViolation[] }
  | { type: "Pong" };

// ---- rules metadata / restriction list ----

/** One deck-construction violation, as serialized by the backend (`restriction::Violation`). */
export type RestrictionViolation =
  | { kind: "banned"; number: string; count: number }
  | { kind: "over_limit"; number: string; limit: number; count: number }
  | { kind: "banned_pair"; a: string[]; b: string[] };

export interface BannedPair {
  a: string[];
  b: string[];
}

/** The official JP restriction snapshot served by `GET /v1/meta/rules`. */
export interface RestrictionList {
  source: string;
  region: string;
  effective: string;
  fetched: string;
  banned: string[];
  limited: Record<string, number>;
  banned_pairs: BannedPair[];
}

export interface RulesMeta {
  rules_version: string;
  rules_updated: string;
  restriction: RestrictionList;
  card_number_aliases?: Record<string, string[]>;
}


export interface MaterialConstraints {
  eligible: number[][];
  capacities: number[];
  wildcards: number[];
  conflicts: [number, number][];
  limits: { indices: number[]; min?: number; max: number }[];
}
export interface MaterialChoice {
  options: string[];
  zones: CardZone[];
  locations: (PickLocation | null)[];
  constraints: MaterialConstraints;
}
