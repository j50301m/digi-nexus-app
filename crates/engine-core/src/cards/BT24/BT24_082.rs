//! BT24-082 Owen Dreadnought（オーウェン・ドレッドノート） — Tamer / Red / play 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1
//!     [Owen Dreadnought] from your hand without paying the cost. Then, if you don't have a
//!     Digimon, you may play 1 [Elizamon] from your trash without paying the cost.
//!   [Your Turn] When any of your Digimon digivolve into a [Reptile] or [Dragonkin] trait
//!     Digimon, by suspending this Tamer, that Digimon gets +3000 DP for the turn. Then, it may
//!     attack.
//! [Security] Play this card without paying the cost.
//!
//! References: Q5663, Q5664, Q5665.

use crate::card_query::catalog::bt24_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_082::RETURN_GATE;

use crate::decision::prompt::catalog::bt24_082::PLAY_OWEN_PICK;

use crate::decision::prompt::catalog::bt24_082::PLAY_ELIZA_PICK;
use crate::decision::prompt::catalog::bt24_082::SUSPEND_GATE;

/// `[Start of Your Main Phase]`: by returning this Tamer to the deck bottom → the two gated plays.
/// The [Owen Dreadnought] cards in the controller's hand, with their hand indices.
fn owen_in_hand(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// The [Elizamon] Digimon cards in the controller's trash, with their trash indices.
fn eliza_in_trash(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4: the self-return cost is always payable, so the gate is always offered. §15-7-5:
        // both halves' candidates are read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // "you may play 1 [Owen Dreadnought] from your hand without paying the cost."
            let owen_in_hand = owen_in_hand(ctx);
            if !owen_in_hand.is_empty()
                && let Some((index, _)) = ctx
                    .for_play(
                        p,
                        CardZone::Hand,
                        ctx.pick_from_cards_prompt(
                            owen_in_hand.iter().map(|(_, c)| c.clone()).collect(),
                            0,
                            1,
                            &PLAY_OWEN_PICK,
                        ),
                    )?
                    .first()
                    .and_then(|&j| owen_in_hand.get(j).cloned())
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
            let next = move |ctx: &Ctx| -> RunResult {
                let mut ops = Vec::new();
                let have_digimon = !ctx.all_digimons(Filter::your_digimon()).is_empty();
                let eliza_in_trash = eliza_in_trash(ctx);
                if !have_digimon
                    && !eliza_in_trash.is_empty()
                    && let Some((index, _)) = ctx
                        .for_play(
                            p,
                            CardZone::Trash,
                            ctx.pick_from_cards_prompt(
                                eliza_in_trash.iter().map(|(_, c)| c.clone()).collect(),
                                0,
                                1,
                                &PLAY_ELIZA_PICK,
                            ),
                        )?
                        .first()
                        .and_then(|&j| eliza_in_trash.get(j).cloned())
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
            };
            if ops.is_empty() {
                next(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
            }
        }),
    }),
};

/// `[Your Turn]` when any of your Digimon digivolve into a [Reptile]/[Dragonkin] Digimon: by
/// suspending this Tamer, +3000 DP for the turn; then it may attack.
const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "into a [Reptile] or [Dragonkin] trait Digimon" — the NEW top's traits.
        let qualifies = top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
            crate::card_query::catalog::bt24_082::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::bt24_082::TRAIT_EXACT_2.matches(&d)
        });
        if !qualifies {
            return false;
        }
        // §15-7-2 fail-closed: an unpayable "by suspending" cost is never offered.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { iid, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                Op::ModifyDp {
                    iid: iid.clone(),
                    delta: 3000,
                    duration: Duration::ThisTurn,
                },
                // "Then, it may attack." — optional, player-or-Digimon (see the header note).
                Op::EndOfTurnAttack {
                    attacker: iid,
                    suspend: true,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-082",
    name: "オーウェン・ドレッドノート",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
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
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Owen Dreadnought] from your hand without paying the cost. Then, if you don't have a Digimon, you may play 1 [Elizamon] from your trash without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「オーウェン・ドレッドノート」1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから、「エリザモン」1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「歐文・德雷德諾特」不需耗費消耗值即可登場。之後，若場上不存在我方數碼寶貝，從我方廢卡區中，1張「褶襟蜥蜴獸」不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组的最下方，并可以从我方的手牌中，不支付费用登场1张“欧文·德雷德诺特”。此后，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张“皇后襟蜥兽”。",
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
                "[Your Turn] When any of your Digimon digivolve into a [Reptile] or [Dragonkin] trait Digimon, by suspending this Tamer, that Digimon gets +3000 DP for the turn. Then, it may attack.",
                "【自分のターン】自分のデジモンが特徴に「爬虫類型」/「竜人型」を持つデジモンに進化したとき、このテイマーをレストさせることで、ターン終了まで、そのデジモンをDP+3000。その後、そのデジモンでアタックできる。",
                "【我方回合】我方數碼寶貝進化成擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝時，使此馴獸師休息，在回合結束前，該數碼寶貝的DP值+3000。之後，可以使用該數碼寶貝進行攻擊。",
                "【我方的回合】当我方数码宝贝进化成拥有“爬虫类型”/“龙人型”特征的数码宝贝时，可将此驯兽师转换为休息状态，直到回合结束为止，该数码宝贝的DP+3000。此后，可以用该数码宝贝进行攻击。",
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
                stages: &WHEN_YOU_DIGIVOLVE_STAGES,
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

    static ELIZAMON: CardDef = CardDef {
        number: "T-ELIZA",
        name: "エリザモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static REPTILE4: CardDef = CardDef {
        number: "T-REP4",
        name: "Reptile4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::REPTILE],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-PLN4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: cost paid → the hand Owen is played free; with no Digimon,
    // the trash Elizamon too. The paying Tamer ends at the deck bottom.
    #[test]
    fn start_of_main_plays_owen_and_elizamon() {
        for (owen, eliza) in [(true, true), (false, true), (true, false)] {
            let reg = Registry::new(vec![&CARD, &ELIZAMON, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
            g.turn_count = 3;
            g.memory = 3;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["BT24-082"]));
            g.players[0].hand = vec!["BT24-082".into()];
            g.players[0].trash = vec!["T-ELIZA".into()];
            g.players[0].deck = vec!["T-FILL".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&PLAY_ELIZA_PICK) {
                    assert_eq!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.iid != 1 && i.stack_top().is_some_and(|c| c == "BT24-082")),
                        owen
                    );
                    assert_eq!(
                        e.game().players[0].deck.first().map(|card| card.as_str()),
                        Some("BT24-082")
                    );
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        let label = e.decision().expect("d").prompt.label.as_ref();
                        let yes = if label == Some(&PLAY_OWEN_PICK) {
                            owen
                        } else if label == Some(&PLAY_ELIZA_PICK) {
                            eliza
                        } else {
                            true
                        };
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
            let c = e.committed();
            assert_eq!(
                c.players[0].deck.first().map(|card| card.as_str()),
                Some("BT24-082"),
                "the paying Tamer went to the DECK BOTTOM"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == "BT24-082")),
                owen
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == "T-ELIZA")),
                eliza
            );
            assert_eq!(c.players[0].hand.iter().any(|c| c == "BT24-082"), !owen);
            assert_eq!(c.players[0].trash.iter().any(|c| c == "T-ELIZA"), !eliza);
            assert_eq!(c.memory, 3, "both plays were free");
        }
    }

    // With a Digimon on the field the Elizamon half never fires (its gate is closed).
    #[test]
    fn start_of_main_with_digimon_no_elizamon() {
        let reg = Registry::new(vec![&CARD, &ELIZAMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-082"]));
        g.players[0].battle.push(inst(2, &["T-FILL"])); // a Digimon → the Elizamon gate closes
        g.players[0].hand = vec!["BT24-082".into()];
        g.players[0].trash = vec!["T-ELIZA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ELIZA"),
            "Elizamon stays in the trash while you have a Digimon"
        );
    }

    // §15-7-4/-5: no [Owen Dreadnought] in hand and a Digimon on the field (so the [Elizamon] half
    // is dead too) → the gate is still offered; answering yes really returns this Tamer to the
    // deck bottom and both plays are skipped.
    #[test]
    fn the_return_gate_is_offered_with_neither_half_live() {
        let reg = Registry::new(vec![&CARD, &ELIZAMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-082"]));
        g.players[0].battle.push(inst(2, &["T-FILL"])); // a Digimon → the Elizamon half is dead
        g.players[0].trash = vec!["T-ELIZA".into()];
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
                    == Some(&RETURN_GATE)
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
                        == Some(&RETURN_GATE)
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
        assert!(saw_gate, "the gate was offered with neither half live");
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT24-082"),
            "the cost was really paid — the Tamer went to the deck bottom"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "…and left the battle area"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ELIZA"),
            "Elizamon stayed in the trash (you have a Digimon)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Your Turn] digivolve into a [Reptile]: suspend Owen → +3000 DP; the optional attack is
    // declinable (Q5665 both-or-neither honoured by the single gate).
    #[test]
    fn when_you_digivolve_reptile_suspends_and_pumps() {
        let reg = Registry::new(vec![&CARD, &REPTILE4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-082"]));
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[0].hand = vec!["T-REP4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Owen suspended (the cost)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000 + 3000,
            "+3000 DP for the turn"
        );
    }

    // Digivolving into a trait-less Digimon never offers the suspend gate.
    #[test]
    fn when_you_digivolve_non_reptile_silent() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-082"]));
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[0].hand = vec!["T-PLN4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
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
                .is_some_and(|i| !i.suspended),
            "no trait match → no gate, Owen stays ready"
        );
    }

    // [Security]: the revealed Tamer is played for free.
    #[test]
    fn security_plays_the_tamer_for_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FILL"]));
        g.players[1].security = vec!["BT24-082".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT24-082".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
    }
}
