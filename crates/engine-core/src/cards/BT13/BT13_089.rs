//! BT13-089 Ravemon（レイヴモン） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / Mega / Vaccine / Cyborg
//! Digivolve: Purple Lv.5 cost 4
//! [Effect]
//!   [End of Your Turn] By deleting this Digimon that has a digivolution card with [Bird] or [Avian]
//!     in one of its traits, at the next end of your opponent's turn, you may play 1 [Ravemon] from
//!     your trash without paying the cost.
//!   [On Deletion] You may play 1 [Falcomon] or [Keenan Crier] from your hand or trash without paying
//!     the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2334, Q2335.

use crate::card_query::catalog::bt13_089 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_089::RECUR_GATE;
use crate::decision::prompt::catalog::bt13_089::SCHEDULE_GATE;

/// "[Falcomon] or [Keenan Crier]" — the card NAMED either (§2-3-1-2, alias-aware).
fn falcomon_or_keenan(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d)
}

/// Whether the instance `iid` has an under-card (digivolution card, strictly below the top) that is
/// 「特徴に「鳥」を含む」 — Q3377: the fragment covers 鳥型/ヒナ鳥型/巨鳥型/鳥竜型…
fn has_bird_avian_under(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| crate::card_query::catalog::bt13_089::TRAIT_CONTAINS_1.matches(&d))
}

// [End of Your Turn]: by deleting THIS Digimon (with a [Bird]/[Avian] under-card), schedule a free
// play of 1 [Ravemon] from trash at the next end of the opponent's turn.
static END_OF_TURN_SCHEDULE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [End of Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !has_bird_avian_under(ctx, me) {
            return false; // the §15-7 cost requires the [Bird]/[Avian] under-card
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SCHEDULE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|_ctx, _| {
            Ok(Outcome::Sequence(vec![
                // the scheduled future play (drained at the controller's next opponent turn-end). The effect
                // plays "1 [Ravemon]" by NAME (alias-aware), so schedule the NAME, not this card's number.
                Op::ScheduleFuturePlay {
                    card: "レイヴモン".to_string(),
                    from_zones: vec![Zone::Trash],
                    mandatory: false,
                },
            ]))
        }),
    }),
};

// [On Deletion]: you may play 1 [Falcomon] / [Keenan Crier] from your hand or trash for free.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        falcomon_or_keenan,
        &RECUR_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT13-089",
    name: "レイヴモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::CYBORG],
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By deleting this Digimon that has a digivolution card with [Bird] or [Avian] in one of its traits, at the next end of your opponent's turn, you may play 1 [Ravemon] from your trash without paying the cost.",
                "【自分のターン終了時】特徴に「鳥」を含むカードを進化元に持つこのデジモンを消滅させることで、次の相手のターン終了時に、自分のトラッシュから、「レイヴモン」1枚をコストを支払わずに登場できる。",
                "【我方回合結束時】消滅持有的進化元中含有「鳥」特徵卡片的此數碼寶貝，在下一個對方回合結束時，從我方廢卡區中，1張「鴉神獸」不需耗費消耗值即可登場。",
                "【我方的回合结束时】可消灭进化源中存在特征中包含“鸟”的卡牌的此数码宝贝，当下个对方的回合结束时，可以从我方的废弃区中，不支付费用登场1张“渡鸦兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Falcomon] or [Keenan Crier] from your hand or trash without paying the cost.",
                "【消滅時】自分の手札かトラッシュから、「ファルコモン」か「イクト」1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方的手牌或廢卡區中，1張「夜鷹獸」或「郁人」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌或废弃区中，不支付费用登场1张“猎鹰兽”或“郁人”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_SCHEDULE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIRD5: CardDef = CardDef {
        number: "T-BIRD5",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    static FALCOMON: CardDef = CardDef {
        number: "T-FALCO",
        name: "ファルコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Your Turn]: delete self (has Bird under-card), schedule → [On Deletion] also fires.
    // Then at the opponent's turn-end, the scheduled [Ravemon] plays from trash for free.
    #[test]
    fn schedules_future_ravemon_play() {
        let reg = Registry::new(vec![&CARD, &BIRD5, &FALCOMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        // Ravemon over a [Bird] under-card.
        g.players[0].battle.push(inst(1, &["T-BIRD5", "BT13-089"]));
        // a Ravemon copy in the trash to play later.
        g.players[0].trash = vec!["BT13-089".into()];
        let mut e = Engine::new(g, &reg);
        // Pass to end p0's turn → [End of Your Turn] fires.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Answer Bool(true) for the schedule gate; Bool(false) for [On Deletion] recur (no Falcomon).
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    // first yes = schedule; we only have one yes/no path here.
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Ravemon deleted (the cost), schedule queued.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ravemon deleted as the cost"
        );
        assert!(
            !c.pending_future_play.is_empty(),
            "a future play was scheduled"
        );
    }

    static RED_SRC: CardDef = CardDef {
        number: "T-RSRC",
        name: "Redsrcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // An opponent Option that deletes 1 of your Digimon (an effect-driven leave, drives On Deletion).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(t),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // box1 [On Deletion]: Ravemon being deleted plays 1 [Falcomon] from hand for free.
    #[test]
    fn on_deletion_plays_falcomon_free() {
        let reg = Registry::new(vec![&CARD, &FALCOMON, &DELETER, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's Deleter targets p0's Ravemon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-089"]));
        g.players[0].hand = vec!["T-FALCO".into()]; // the free-play candidate
        g.players[1].hand = vec!["T-DEL".into()];
        g.players[1].battle.push(inst(20, &["T-RSRC"])); // §4-22 a red source for the (red) Option
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Ravemon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FALCO")),
            "Falcomon was played free from hand"
        );
    }
}
