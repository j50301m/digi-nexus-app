//! BT13-098 Richard Sampson（薩摩廉太郎） — Tamer / Yellow / play 3
//! [Effect]
//!   When an effect trashes this card from the security stack, you may play this card without paying
//!     the cost.
//!   [Start of Your Main Phase] If there're 6 or fewer total cards in both players' security stacks,
//!     gain 1 memory.
//!   [Main] If there're 6 or fewer total cards in both players' security stacks, by suspending this
//!     Tamer, 1 of your [Kudamon] may digivolve into [Kentaurosmon] in the hand for the digivolution
//!     cost, ignoring its level.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2345, Q2346, §2-3-5-3, §8-1-2-1.

use crate::card_query::catalog::bt13_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_098::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt13_098::EFFECT_TRASH_GATE;
use crate::decision::prompt::catalog::bt13_098::SOURCE_PICK;
use crate::decision::prompt::catalog::bt13_098::TARGET_PICK;

/// Total cards across BOTH players' security stacks (Q2346).
fn total_security(ctx: &Ctx) -> usize {
    (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum()
}

// [Start of Your Main Phase]: if total security ≤ 6, +1 memory.
fn start_main_gain_memory(ctx: &Ctx) -> RunResult {
    if total_security(ctx) > 6 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// The controller's battle-area [Kudamon] — the digivolve sources.
fn kudamon_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_1))
}

/// The hand slots `source` may digivolve into once only its LEVEL is waived — the engine's own
/// enumeration, narrowed to the [Kentaurosmon] name this effect prints.
fn kentaurosmon_hand(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt13_098::IGNORE_LEVEL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d),
    )
}

// [Main]: if total security ≤ 6, by suspending self, a [Kudamon] digivolves into [Kentaurosmon] in
// hand for the digivolution cost (ignoring its level).
const MAIN_KUDAMON_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if total_security(ctx) > 6 {
            return false;
        }
        // "by suspending this Tamer" — fail-closed if it can't suspend.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: only the suspend cost decides whether to ask — having no [Kudamon] source or no
        // [Kentaurosmon] in hand does not withhold the offer.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: source and target are read after the suspend was paid.
            let sources: Vec<_> = kudamon_sources(ctx)
                .into_iter()
                .filter(|source| !kentaurosmon_hand(ctx, source.clone()).is_empty())
                .collect();
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            // The line the source pays for depends on the source, so the hand pool is read after it.
            let kentauros = kentaurosmon_hand(ctx, source.clone());
            if kentauros.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = kentauros
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = kentauros.get(pos) else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 0 },
                // 「Lv.を無視して」: only the level clause counts as met.
                requirements: crate::effect_evolution::catalog::bt13_098::IGNORE_LEVEL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

// The `When::Security` box, reached two ways:
//  - §13 reveal check (`Event::Attacking` carrier): the printed [Security] "Play this card without
//    paying the cost" — MANDATORY → `Op::PlayThisSecurityCard`.
//  - effect-trash chain (`Event::SecurityRemoved` carrier, via `security_effects_on_effect_trash`):
//    the HEAD box "when an effect trashes this from security, YOU MAY play this card" — OPTIONAL, and
//    the card already sits in the trash (the SecResolve marker `PlayThisSecurityCard` is a no-op in
//    this path), so it is played from the TRASH via `Op::PlayCardFromZone`.
fn security_box(ctx: &ActivationCtx) -> RunResult {
    match &ctx.event {
        Event::SecurityRemoved { .. } => {
            // effect-trash path: "you may play this card" from the trash (where it now sits).
            let p = ctx.controller;
            let Some(idx) = ctx.source_trash_index() else {
                return Ok(Outcome::Nothing); // not in trash (degenerate) → nothing to play
            };
            if !ctx.activation_gate(&EFFECT_TRASH_GATE)? {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index: idx,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }
        // §13 reveal path: the printed [Security] "Play this card without paying the cost".
        _ => Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT13-098",
    name: "薩摩廉太郎",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If there're 6 or fewer total cards in both players' security stacks, gain 1 memory.",
                "【自分のメインフェイズ開始時】お互いのセキュリティ合計が6枚以下ならメモリー+1。",
                "【我方主要階段開始時】若雙方安全區卡片合計6張以下，記憶體+1。",
                "【我方的主要阶段开始时】若双方的安防卡牌合计不多于6张，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If there're 6 or fewer total cards in both players' security stacks, by suspending this Tamer, 1 of your [Kudamon] may digivolve into [Kentaurosmon] in the hand for the digivolution cost, ignoring its level.",
                "【メイン】お互いのセキュリティ合計が6枚以下なら、このテイマーをレストさせることで、自分の「クダモン」1体を手札の「スレイプモン」にLv.を無視して進化コストを支払って進化できる。",
                "【主要】若雙方安全區卡片合計6張以下，使此馴獸師休息，我方1隻「管狐獸」，可無視Lv.耗費進化消耗值進化成手牌中的「八腳馬獸」。",
                "【主要】若双方的安防卡牌合计不多于6张，则可将此驯兽师转换为休息状态，并可以将我方1只“管狐兽”无视Lv.条件支付进化费用进化成手牌中的“斯雷普兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_KUDAMON_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_box(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KUDAMON: CardDef = CardDef {
        number: "T-KUDA",
        name: "クダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KENTAUROS: CardDef = CardDef {
        number: "T-KENT",
        name: "スレイプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: total security ≤ 6 → suspend self, Kudamon (Lv.3) digivolves into Kentaurosmon (Lv.6)
    // ignoring its level, for the printed cost (4).
    #[test]
    fn main_kudamon_digivolves_into_kentaurosmon_ignoring_level() {
        let reg = Registry::new(vec![&CARD, &KUDAMON, &KENTAUROS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-098"])); // Sampson
        g.players[0].battle.push(inst(2, &["T-KUDA"])); // a Lv.3 Kudamon source
        g.players[0].hand = vec!["T-KENT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2]; // total 4 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-KENT"),
            "Kudamon digivolved into Kentaurosmon ignoring its level"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "paid the printed digivolve cost 4 (8 → 4)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Sampson suspended"
        );
    }

    /// §2-3-5-3: "ignoring its level" waives the LEVEL and nothing else — a cheaper printed line
    /// whose COLOUR the [Kudamon] cannot meet is neither its price nor a legal destination.
    #[test]
    fn a_cheaper_line_the_kudamon_cannot_meet_is_not_the_price() {
        // Two printed lines: a yellow Lv.5 cost 4 (met once the level is waived) and a cheaper BLUE
        // Lv.5 cost 1 the yellow [Kudamon] can never satisfy.
        static KENTAUROS_TWO_LINE: CardDef = CardDef {
            number: "T-KENT2",
            name: "スレイプモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Yellow],
                    level: Some(5),
                    cost: 4,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Blue],
                    level: Some(5),
                    cost: 1,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KUDAMON, &KENTAUROS_TWO_LINE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-098"]));
        g.players[0].battle.push(inst(2, &["T-KUDA"]));
        g.players[0].hand = vec!["T-KENT2".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-KENT2"),
            "Kudamon digivolved into Kentaurosmon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "paid the YELLOW line (4) — the blue Lv.5 line is not one it may use"
        );
    }

    /// §2-3-5-3: "ignoring its level" waives the LEVEL and nothing else, so a line the [Kudamon]
    /// fails on its NAME is not a line it may digivolve on — the suspend cost was still paid.
    #[test]
    fn a_line_the_kudamon_fails_on_its_name_does_not_digivolve() {
        static KENTAUROS_NAMED: CardDef = CardDef {
            number: "T-KENTN",
            name: "スレイプモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Yellow],
                level: Some(5),
                cost: 4,
                name_exact: Some("アグモン"),
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KUDAMON, &KENTAUROS_NAMED, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-098"]));
        g.players[0].battle.push(inst(2, &["T-KUDA"]));
        g.players[0].hand = vec!["T-KENTN".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut saw_target_pick = false;
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TARGET_PICK) {
                saw_target_pick = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_target_pick,
            "no line the [Kudamon] meets → nothing to pick"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "the [Agumon]-only line refuses a [Kudamon] however its level reads"
        );
        assert_eq!(c.players[0].hand, ["T-KENTN"]);
        assert_eq!(
            crate::memory_from(c, 0),
            8,
            "nothing was paid for a digivolution that did not happen"
        );
    }

    /// With BOTH a yellow and an off-colour [Kentaurosmon] in hand only the one whose line the
    /// [Kudamon] meets is offered — waiving the level does not waive the colour.
    #[test]
    fn the_target_pick_offers_only_the_line_the_kudamon_meets() {
        static KENTAUROS_BLUE: CardDef = CardDef {
            number: "T-KENTB",
            name: "スレイプモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Blue],
                level: Some(5),
                cost: 1,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KUDAMON, &KENTAUROS, &KENTAUROS_BLUE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-098"]));
        g.players[0].battle.push(inst(2, &["T-KUDA"]));
        g.players[0].hand = vec!["T-KENTB".into(), "T-KENT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_target_pick = d.prompt.label.as_ref() == Some(&TARGET_PICK);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { options, .. } => {
                    if is_target_pick {
                        offered = Some(options);
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            Some(vec!["T-KENT".to_string()]),
            "the blue printing is not a line a yellow [Kudamon] may use"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-KENT"),
        );
    }

    /// With only an off-colour [Kentaurosmon] in hand there is no line the [Kudamon] meets, so the
    /// digivolution does not happen — but the suspend cost was still paid (§15-7-4).
    #[test]
    fn an_off_colour_kentaurosmon_is_no_destination() {
        static KENTAUROS_BLUE: CardDef = CardDef {
            number: "T-KENTB",
            name: "スレイプモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            digivolve: &[DigivolveReq {
                colors: &[Color::Blue],
                level: Some(5),
                cost: 1,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KUDAMON, &KENTAUROS_BLUE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-098"]));
        g.players[0].battle.push(inst(2, &["T-KUDA"]));
        g.players[0].hand = vec!["T-KENTB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut saw_target_pick = false;
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TARGET_PICK) {
                saw_target_pick = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_target_pick,
            "no line the [Kudamon] meets → nothing to pick"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-KUDA"),
            "the blue [Kentaurosmon] is no destination for a yellow [Kudamon]"
        );
        assert_eq!(crate::memory_from(c, 0), 8, "nothing was paid for it");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the declared suspend cost was still paid (§15-7-4)"
        );
    }

    // security_effects_on_effect_trash: an EFFECT trash of this card from security plays it for free.
    #[test]
    fn effect_trash_from_security_plays_self() {
        // p1's card trashes the top of p0's security (Op::TrashSecurityTop).
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OPPTRASH",
            name: "Opptrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_TRASH, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(20, &["T-OPPTRASH"]));
        // Sampson is the TOP security card (Vec tail) of p0.
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("BT13-098".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // opt into "play this card for free"
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-098")),
            "Sampson played itself for free when effect-trashed from security (Q2345)"
        );
    }

    // box0 [Start of Your Main Phase]: total security ≤ 6 → +1 memory.
    #[test]
    fn start_of_main_gains_memory_when_security_le_six() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase Breeding → Main fires Main's start hooks
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-098"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2]; // total 4 ≤ 6
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before + 1,
            "+1 memory (total security 4 ≤ 6)"
        );
    }

    // §15-7-5: the "by suspending this Tamer" cost is payable, so the [Main] is declarable and the
    // gate is offered with no [Kudamon] on the field and no [Kentaurosmon] in hand.
    #[test]
    fn the_suspend_gate_is_offered_with_no_kudamon_and_no_kentaurosmon() {
        let reg = Registry::new(vec![&CARD, &KUDAMON, &KENTAUROS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-098"]));
        g.players[0].hand = vec![]; // no [Kentaurosmon]
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2]; // total 4 ≤ 6
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "the cost is payable, so the [Main] is declarable"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &KUDAMON, &KENTAUROS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT13-098"])));
        g.players[0].battle.push(inst(2, &["T-KUDA"]));
        g.players[0].hand = vec!["T-KENT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Sampson cannot declare the [Main]: {legal:?}"
        );
    }
}
