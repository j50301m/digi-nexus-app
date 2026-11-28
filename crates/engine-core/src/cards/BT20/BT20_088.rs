//! BT20-088 Violet Inboots（ヴァイオレット・インブーツ） — Tamer / Purple / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your [Ghost] trait Digimon are deleted, by suspending this Tamer, 1 of
//!     your Digimon may digivolve into a Digimon card with the [Ghost] trait in the hand with the
//!     digivolution cost reduced by 2.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::bt20_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_088::SOURCE_PICK;
use crate::decision::prompt::catalog::bt20_088::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt20_088::TARGET_PICK;

/// "a Digimon card with the [Ghost] trait in the hand" (the digivolve target).
fn ghost_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt20_088::TRAIT_EXACT_1.matches(&d)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Main Phase]
    }
    // "If your opponent has a Digimon, gain 1 memory."
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const ON_GHOST_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "When any of YOUR [Ghost] Digimon are deleted" — owned by the controller, a [Ghost] Digimon.
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts
                    .as_ref()
                    .is_some_and(|f| f.is_digimon && f.matches_trait(&query::TRAIT_EXACT_1))
        }) {
            return false;
        }

        // §15-7-4 "by suspending this Tamer" (optional; fail-closed when suspended / restricted).
        // §15-7-5: whether any source could line-accept a hand [Ghost] is the benefit's business and is
        // read in the continuation.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the sources and the hand candidates are read, and chosen, on the
            // post-cost board. The suspend is already paid, so every dead end here is `Nothing`.
            let sources = ghost_sources(ctx);
            if sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // The may benefit can be declined after its Suspend cost is paid.
            let Some(source) = ctx
                .pick_from_iids_prompt(sources, 0, 1, &SOURCE_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands: Vec<(usize, CardId)> = hand_ghost_slots(ctx)
                .into_iter()
                .filter(|(index, _)| {
                    ctx.hand_digivolution_payment_allows(
                        &source,
                        *index,
                        &Payment::PrintedCost { discount: 2 },
                    )
                })
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &TARGET_PICK)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 2 },
                requirements: crate::effect_evolution::catalog::bt20_088::RESPECT.mode(),
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            }]))
        }),
    }),
};

/// `(hand index, card)` for every [Ghost]-trait Digimon card in the controller's hand.
fn hand_ghost_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ghost_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// The controller's BATTLE-area Digimon that can line-accept some hand [Ghost] candidate.
/// SCOPE: battle only — the breeding-source pre-filter is the documented gap in the header.
fn ghost_sources(ctx: &Ctx) -> Vec<Iid> {
    let hand = hand_ghost_slots(ctx);
    if hand.is_empty() {
        return Vec::new();
    }
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|src| {
            hand.iter().any(|(index, _)| {
                ctx.hand_digivolution_payment_allows(
                    src,
                    *index,
                    &Payment::PrintedCost { discount: 2 },
                )
            })
        })
        .collect()
}

pub static CARD: CardDef = CardDef {
    number: "BT20-088",
    name: "ヴァイオレット・インブーツ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your [Ghost] trait Digimon are deleted, by suspending this Tamer, 1 of your Digimon may digivolve into a Digimon card with the [Ghost] trait in the hand with the digivolution cost reduced by 2.",
                "【自分のターン】特徴に「ゴースト型」を持つ自分のデジモンが消滅したとき、このテイマーをレストさせることで、自分のデジモン1体を手札の特徴に「ゴースト型」を持つデジモンカードに支払う進化コスト-2で進化できる。",
                "【我方回合】我方擁有「幽靈型」特徵的數碼寶貝消滅時，使此馴獸師休息，我方1隻數碼寶貝可以耗費進化消耗值-2進化成手牌中擁有「幽靈型」特徵的數碼寶貝卡。",
                "【我方的回合】当我方拥有“幽灵型”特征的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并可以将我方1只数码宝贝以需支付的进化费用-2进化成手牌中拥有“幽灵型”特征的数码宝贝卡牌。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_GHOST_DELETED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ghost] Lv.3 Digimon (the deletion trigger source / a source for the digivolve).
    static GHOST3: CardDef = CardDef {
        number: "T-GH3",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A [Ghost] Lv.4 hand target with a purple Lv.3 line (cost 3) — the digivolve destination.
    static GHOST4: CardDef = CardDef {
        number: "T-GH4",
        name: "Ghost4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GHOST],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A card whose [Main] effect deletes iid 2 (a friendly [Ghost]) to drive the OnAnyDeletion trigger.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // This Tamer prints NO digivolution condition — a plain play-cost-3 card,
    // playable from hand like any other. Regression for the fabricated "Purple/Red Lv.5: Cost 0"
    // digivolve line + inflated `play_cost: Some(13)` that a prior authoring pass invented.
    #[test]
    fn plays_from_hand_for_its_real_cost_of_3() {
        assert_eq!(CARD.digivolve.len(), 0, "no printed digivolution condition");
        assert_eq!(CARD.play_cost, 3, "the real printed play cost");
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT20-088".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "plays straight from hand for cost 3, no decision to resolve"
        );
        let c = e.committed();
        assert_eq!(c.memory, 0, "paid the real cost of 3 (3 − 3 = 0)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-088")),
            "entered the battle area by a normal play"
        );
    }

    // No Lv.5 source of any colour can "digivolve" into this Tamer — there was never a printed
    // line to satisfy, so nothing is offered.
    #[test]
    fn no_source_of_any_colour_offers_a_digivolve_path() {
        static PURPLE5: CardDef = CardDef {
            number: "T-P5",
            name: "Purple5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        static RED5: CardDef = CardDef {
            number: "T-R5",
            name: "Red5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE5, &RED5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-P5"], false));
        g.players[0].battle.push(inst(2, &["T-R5"], false));
        g.players[0].hand = vec!["BT20-088".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            !sim.can_digivolve(0, 0, 1),
            "a purple Lv.5 source has no line to digivolve into this Tamer"
        );
        assert!(
            !sim.can_digivolve(0, 0, 2),
            "a red Lv.5 source has no line to digivolve into this Tamer either"
        );
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_with_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-088"], false));
        g.players[1].battle.push(inst(2, &["T-PLAIN"], false));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "+1 memory (opponent has a Digimon)"
        );
    }

    // [Your Turn]: a friendly [Ghost] is deleted → suspend the Tamer, a source digivolves into a hand
    // [Ghost] with the cost reduced by 2 (line cost 3 − 2 = 1 paid).
    #[test]
    fn ghost_deletion_digivolves_source_into_hand_ghost_discounted() {
        let reg = Registry::new(vec![&CARD, &GHOST3, &GHOST4, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-088"], false)); // the Tamer (unsuspended)
        g.players[0].battle.push(inst(2, &["T-GH3"], false)); // a [Ghost] that will be deleted
        g.players[0].battle.push(inst(3, &["T-GH3"], false)); // another [Ghost] = the digivolve source
        g.players[0].battle.push(inst(4, &["T-DEL"], false)); // the deleter
        g.players[0].hand = vec!["T-GH4".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // pick source iid 3 (the surviving [Ghost], line-accepts the hand [Ghost]).
                    let pick = options
                        .iter()
                        .copied()
                        .find(|&i| i == 3)
                        .unwrap_or(options[0]);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // single line → forced
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Ghost] was deleted"
        );
        let source = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("source survives");
        assert_eq!(
            source.stack_top().map(String::as_str),
            Some("T-GH4"),
            "the source digivolved into the hand [Ghost]"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        // memory: the deleter played at cost 0; the digivolve paid line 3 − 2 = 1 → 8 − 1 = 7.
        assert_eq!(c.memory, 8 - 1, "line cost 3 reduced by 2 → 1 paid");
    }

    #[test]
    fn paid_suspend_allows_declining_fresh_digivolution_and_restores_cost() {
        let reg = Registry::new(vec![&CARD, &GHOST3, &GHOST4, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle = vec![
            inst(1, &[CARD.number], false),
            inst(2, &[GHOST3.number], false),
            inst(3, &[GHOST3.number], false),
            inst(4, &[DELETER.number], false),
        ];
        g.players[0].hand = vec![GHOST4.number.into()];
        g.players[0].deck = vec![PLAIN.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 4 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(SUSPEND_GATE.text())
        );
        assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(SOURCE_PICK.text())
        );
        let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind else {
            panic!("expected fresh payable source pick");
        };
        assert_eq!(options, &vec![3, 4]);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended)
        );
        let mut restored = Engine::restore(e.snapshot(), &reg);
        for engine in [&mut e, &mut restored] {
            assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            let g = engine.committed();
            assert!(!g.players[0].battle.iter().any(|i| i.iid == 2));
            assert!(
                g.players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.suspended)
            );
            assert_eq!(
                g.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .unwrap()
                    .stack(),
                &[GHOST3.number]
            );
            assert_eq!(g.players[0].hand, [GHOST4.number]);
            assert_eq!(g.memory, 8);
            assert_eq!(g.next_digivolve_discount, 0);
        }
        assert_eq!(
            serde_json::to_value(e.committed()).unwrap(),
            serde_json::to_value(restored.committed()).unwrap()
        );
    }

    // REVERT-PROOF: declining the suspend gate → no suspend, no digivolve.
    #[test]
    fn declining_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &GHOST3, &GHOST4, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-088"], false));
        g.players[0].battle.push(inst(2, &["T-GH3"], false));
        g.players[0].battle.push(inst(3, &["T-GH3"], false));
        g.players[0].battle.push(inst(4, &["T-DEL"], false));
        g.players[0].hand = vec!["T-GH4".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let source = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("source");
        assert_eq!(
            source.stack_top().map(String::as_str),
            Some("T-GH3"),
            "no digivolve on decline"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Tamer not suspended on decline"
        );
    }

    // §15-7-5: with no [Ghost] in hand the suspend gate is still offered, and saying yes really
    // suspends the Tamer — the digivolve simply has nowhere to go.
    #[test]
    fn the_suspend_gate_is_offered_with_no_ghost_in_hand() {
        let reg = Registry::new(vec![&CARD, &GHOST3, &GHOST4, &DELETER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT20-088"], false));
        g.players[0].battle.push(inst(2, &["T-GH3"], false)); // the [Ghost] that gets deleted
        g.players[0].battle.push(inst(3, &["T-GH3"], false)); // a would-be source
        g.players[0].battle.push(inst(4, &["T-DEL"], false));
        g.players[0].hand = vec!["T-PLAIN".into()]; // no [Ghost] to digivolve into
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-GH3"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT20-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-088")),
            "Violet Inboots played from security for free"
        );
    }
}
