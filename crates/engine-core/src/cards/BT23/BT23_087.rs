//! BT23-087 Violet Inboots（ヴァイオレット・インブーツ） — Tamer / Purple / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1
//!     [Violet Inboots] from your hand without paying the cost. Then, if you don't have a Digimon,
//!     you may play 1 [Ghostmon] from your trash without paying the cost.
//!   [Your Turn] When any of your Digimon digivolve into a Digimon with the [Ghost] trait, by
//!     suspending this Tamer, that Digimon gains ＜Rush＞ for the turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q5362, Q5569, §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_087::COST_GATE;

use crate::decision::prompt::catalog::bt23_087::VIB_PICK;

use crate::decision::prompt::catalog::bt23_087::GHOST_PICK;
use crate::decision::prompt::catalog::bt23_087::RUSH_GATE;

/// Zone indices holding a card named `name` (alias-aware exact name).
fn zone_named(cards: CardNumbers<'_>, ctx: &Ctx, name: &crate::NameRef) -> Vec<usize> {
    cards
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| name.matches(&d)))
        .map(|(i, _)| i)
        .collect()
}

/// `[Start of Your Main Phase]`: return this Tamer to the deck bottom → play [Violet Inboots] from
/// hand and/or (no Digimon) [Ghostmon] from trash, both free.
const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Start of YOUR Main Phase]
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-4: the shared cost (Q5362) is always payable, so the gate is always offered.
        // §15-7-5: both clauses' candidates are read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // (A) "you may play 1 [Violet Inboots] from your hand without paying the cost."
            let vib = zone_named(
                ctx.game.own_hand(),
                ctx,
                &crate::card_query::catalog::bt23_087::NAME_EXACT_1,
            );
            if !vib.is_empty()
                && let Some(&pos) = ctx
                    .for_play(
                        p,
                        CardZone::Hand,
                        ctx.pick_from_cards_prompt(
                            vib.iter()
                                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                                .collect(),
                            0,
                            1,
                            &VIB_PICK,
                        ),
                    )?
                    .first()
                && let Some(&index) = vib.get(pos)
            {
                ops.push(Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Hand,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                });
            }
            if ops.is_empty() {
                play_ghost_if_no_digimon(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, |ctx, _| {
                    play_ghost_if_no_digimon(ctx)
                }))
            }
        }),
    }),
};

fn play_ghost_if_no_digimon(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // (B) "Then, if you don't have a Digimon, you may play 1 [Ghostmon] from your trash."
    // The first play has resolved before this board and trash read.
    let no_digimon = ctx.all_digimons(Filter::your_digimon()).is_empty();
    let ghost = zone_named(
        ctx.game.trash(p),
        ctx,
        &crate::card_query::catalog::bt23_087::NAME_EXACT_2,
    );
    if no_digimon
        && !ghost.is_empty()
        && let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(
                    ghost
                        .iter()
                        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                        .collect(),
                    0,
                    1,
                    &GHOST_PICK,
                ),
            )?
            .first()
        && let Some(&index) = ghost.get(pos)
    {
        ops.push(Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        });
    }
    Ok(ops_or_nothing(ops))
}

/// `[Your Turn]` (`When::WhenYouDigivolve`): your Digimon digivolved into a [Ghost] trait Digimon →
/// by suspending this Tamer, that Digimon gains ＜Rush＞ for the turn.
const ON_GHOST_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid: dvd, .. } = ctx.event.clone() else {
            return false;
        };
        // "into a Digimon with the [Ghost] trait" — read the digivolved Digimon's new top.
        let is_ghost = top_card_def(ctx.game, ctx.registry, dvd).is_some_and(|d| {
            d.is_digimon() && crate::card_query::catalog::bt23_087::TRAIT_EXACT_1.matches(&d)
        });
        if !is_ghost {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer" (fail-closed when suspended / restricted).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RUSH_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { iid: dvd, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![dvd],
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-087",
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
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Violet Inboots] from your hand without paying the cost. Then, if you don't have a Digimon, you may play 1 [Ghostmon] from your trash without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「ヴァイオレット・インブーツ」1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから、「ゴースモン」1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「紫靴」不需耗費消耗值即可登場。之後，若場上不存在我方數碼寶貝，從我方廢卡區中，1張「幽靈獸」不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，不支付费用登场1张“薇奥莱特·因卜兹”。此后，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张“幽灵兽”。",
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
                "[Your Turn] When any of your Digimon digivolve into a Digimon with the [Ghost] trait, by suspending this Tamer, that Digimon gains ＜Rush＞ for the turn.",
                "【自分のターン】自分のデジモンが特徴に「ゴースト型」を持つデジモンに進化したとき、このテイマーをレストさせることで、ターン終了まで、そのデジモンは≪速攻≫を得る。",
                "【我方回合】我方數碼寶貝進化成擁有「幽靈型」特徵的數碼寶貝時，使此馴獸師休息，在回合結束前，該數碼寶貝獲得《速攻》。",
                "【我方的回合】当我方数码宝贝进化成拥有“幽灵型”特征的数码宝贝时，可将此驯兽师转换为休息状态，直到回合结束为止，该数码宝贝获得《速攻》效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_GHOST_DIGIVOLVE_STAGES,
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

    static GHOSTMON: CardDef = CardDef {
        number: "T-GHO",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A Lv.3 purple base (the digivolve source of GHOST4).
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Ghost] Digimon digivolving over a purple Lv.3 for 2.
    static GHOST4: CardDef = CardDef {
        number: "T-G4",
        name: "Ghost4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: return self to deck bottom → play a fresh [Violet Inboots] from
    // hand + (no Digimon) [Ghostmon] from trash, both free. Q5569: the freshly played Violet
    // Inboots does NOT re-fire its own [Start of Your Main Phase] that phase (the phase-start
    // sweep already ran) — exactly one copy went to the deck bottom.
    #[test]
    fn recurs_self_and_plays_ghostmon_from_trash() {
        for accept_violet in [true, false] {
            let reg = Registry::new(vec![&CARD, &GHOSTMON]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding;
            g.turn_count = 4;
            g.memory = 3;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT23-087"])); // the Tamer on the field
            g.players[0].hand = vec!["BT23-087".into()]; // a copy in hand
            g.players[0].trash = vec!["T-GHO".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires [Start of Your Main Phase]
            let mut saw_ghost = false;
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        let label = e.decision().unwrap().prompt.label.as_ref();
                        if label == Some(&GHOST_PICK) {
                            saw_ghost = true;
                            assert_eq!(
                                e.game().players[0]
                                    .battle
                                    .iter()
                                    .any(|i| i.stack_top().is_some_and(|c| c == "BT23-087")),
                                accept_violet
                            );
                            assert_eq!(
                                e.game().players[0]
                                    .deck
                                    .iter()
                                    .filter(|c| c.as_str() == "BT23-087")
                                    .count(),
                                1
                            );
                        }
                        let yes = label != Some(&VIB_PICK) || accept_violet;
                        e.answer_choice(Answer::Indices(if yes { vec![0] } else { vec![] }))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_ghost);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == "BT23-087")),
                accept_violet
            );
            assert_eq!(
                c.players[0].hand.iter().any(|c| c == "BT23-087"),
                !accept_violet
            );
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-GHO")),
                "Ghostmon played from the trash (no Digimon after the first play)"
            );
            assert_eq!(
                c.players[0].deck.first().map(|card| card.as_str()),
                Some("BT23-087"),
                "the old one to deck bottom"
            );
            // Q5569: only the ONE original returned to the bottom — the played copy never re-fired.
            assert_eq!(
                c.players[0]
                    .deck
                    .iter()
                    .filter(|x| x.as_str() == "BT23-087")
                    .count(),
                1,
                "the played Violet Inboots did not re-activate its own [Start of Your Main Phase]"
            );
        }
    }

    // §15-7-4/-5: no hand copy and a Digimon on the field (the Ghostmon clause dead) → the gate
    // is still offered; answering yes pays the return and both clauses are simply skipped.
    #[test]
    fn the_cost_gate_is_offered_with_neither_clause_live() {
        let reg = Registry::new(vec![&CARD, &GHOSTMON, &BASE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-087"]));
        g.players[0].battle.push(inst(2, &["T-B3"])); // a Digimon → the trash clause is dead
        g.players[0].trash = vec!["T-GHO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with no live clause");
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT23-087"),
            "the cost was really paid — the Tamer went to the deck bottom"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "…and left the battle area"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GHO"),
            "Ghostmon stayed in the trash (you have a Digimon)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Your Turn]: your Digimon digivolves into a [Ghost] Digimon → suspend the Tamer, grant ＜Rush＞.
    #[test]
    fn ghost_digivolve_grants_rush() {
        let reg = Registry::new(vec![&CARD, &BASE3, &GHOST4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-087"]));
        g.players[0].battle.push(inst(2, &["T-B3"]));
        g.players[0].hand = vec!["T-G4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "the [Ghost] Digimon gained ＜Rush＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
    }

    // §15-7 fail-closed: an already-suspended Tamer can't pay — no offer, no ＜Rush＞.
    #[test]
    fn suspended_tamer_cannot_pay() {
        let reg = Registry::new(vec![&CARD, &BASE3, &GHOST4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        let mut tamer = inst(1, &["BT23-087"]);
        tamer.suspended = true;
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(2, &["T-B3"]));
        g.players[0].hand = vec!["T-G4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2
            }),
            StepResult::Idle,
            "no gate offered while the Tamer is suspended"
        );
        assert!(
            !crate::has_keyword(e.committed(), &reg, 2, Property::Rush),
            "no ＜Rush＞"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-B3"]));
        g.players[0].security = vec!["BT23-087".into()];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-087")),
            "Violet Inboots played from security for free"
        );
    }
}
