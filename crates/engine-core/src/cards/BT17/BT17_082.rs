//! BT17-082 Minami Uehara（上原美波） — Tamer / Blue / play cost 3.
//! [Effect]
//!   [On Play] You may play 1 [Labramon] or [Seasarmon] from your hand or one of your Digimon's
//!     digivolution cards without paying the cost.
//!   [Your Turn] When one of your Digimon is played from digivolution cards, by suspending this
//!     Tamer, 1 of your blue Digimon gains ＜Rush＞ for the turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q2860, §15-7.

use crate::card_query::catalog::bt17_082 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_082::PLAY_GATE;
use crate::decision::prompt::catalog::bt17_082::PLAY_PICK;
use crate::decision::prompt::catalog::bt17_082::RUSH_PICK;
use crate::decision::prompt::catalog::bt17_082::SUSPEND_GATE;

/// "1 [Labramon] or [Seasarmon]" — exact-name (alias-aware) Digimon.
fn labramon_or_seasarmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d))
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(SelectionSource, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(labramon_or_seasarmon) {
            cands.push((SelectionSource::Hand(i), c.clone()));
        }
    }
    for inst in ctx.game.battle(p) {
        // "one of your Digimon's digivolution cards" — host top must be a Digimon, face up.
        let host_is_digimon =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
        if !host_is_digimon {
            continue;
        }
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if labramon_or_seasarmon(d) {
                cands.push((
                    SelectionSource::Under {
                        host: inst.iid(),
                        position: si,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.choose_card_sources_prompt(
                    &cands
                        .iter()
                        .map(|(source, _)| source.clone())
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match selected {
            SelectedSource::Hand(index) => Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            SelectedSource::Under(card) => Op::PlayUnderCardAsDigimon {
                card,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            },

            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

const PLAYED_FROM_DIGIVOLUTION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.digimon_plays().any(|play| {
            let from_digivolution = play.from_digivolution();
            let &CardPlayFacts { player, .. } = play.receipt();
            // [Your Turn] + "one of YOUR Digimon" + "played FROM digivolution cards" (Q2860).
            if ctx.game.turn() != ctx.controller || player != ctx.controller || !from_digivolution {
                return false;
            }
            true
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 cost = suspend THIS Tamer; the ＜Rush＞ grant rides after the cost is paid.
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
            let blue: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    ctx.game
                        .effective_colors(ctx.registry, iid)
                        .contains(&Color::Blue)
                })
                .collect();
            if blue.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(blue, 1, 1, &RUSH_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-082",
    name: "上原美波",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 [Labramon] or [Seasarmon] from your hand or one of your Digimon's digivolution cards without paying the cost.",
                "【登場時】自分の手札か自分のデジモンの進化元から、「ラブラモン」/「シーサモン」1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中或我方數碼寶貝的進化元中，1張「拉布拉獸」/「石獅獸」不需耗費消耗值即可登場。",
                "【登场时】可以从我方手牌或我方数码宝贝的进化源中，不支付费用登场1张“拉布拉兽”/“风狮兽”。",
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
                "[Your Turn] When one of your Digimon is played from digivolution cards, by suspending this Tamer, 1 of your blue Digimon gains ＜Rush＞ for the turn.",
                "【自分のターン】進化元から自分のデジモンが登場したとき、このテイマーをレストさせることで、ターン終了まで、青の自分のデジモン1体は≪速攻≫を得る。",
                "【我方回合】我方數碼寶貝從進化元中登場時，使此馴獸師休息，在回合結束前，我方1隻藍色數碼寶貝獲得《速攻》。",
                "【我方的回合】当我方数码宝贝从进化源中登场时，可将此驯兽师转换为休息状态，直到回合结束为止，我方的1只蓝色数码宝贝获得《速攻》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAYED_FROM_DIGIVOLUTION_STAGES,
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

    static LABRAMON: CardDef = CardDef {
        number: "T-LAB",
        name: "ラブラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A host with a Labramon under it (the from-digivolution play source for the N2 test).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Main] driver that plays the under-card (stack index 0) of host iid 3 OUT (from_digivolution).
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayUnderCardAsDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                ctx.game.test_reference(3),
                                0,
                            ),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: play a [Labramon] from hand for free.
    #[test]
    fn on_play_plays_labramon_from_hand() {
        let reg = Registry::new(vec![&CARD, &LABRAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-082".into(), "T-LAB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LAB")),
            "a [Labramon] was played from hand for free"
        );
        // Memory = 5 (start) - 3 (Minami's own play cost) = 2; the [Labramon] On Play play itself was
        // free (it added no further memory cost).
        assert_eq!(
            c.memory,
            5 - 3,
            "the [Labramon] On Play play paid no memory (only Minami's cost 3)"
        );
    }

    // [Your Turn] N2: a from-digivolution play of one of your Digimon → suspend the Tamer, give a blue Digimon ＜Rush＞.
    #[test]
    fn played_from_digivolution_grants_rush() {
        let reg = Registry::new(vec![&CARD, &LABRAMON, &HOST, &DRIVER, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT17-082"])); // Minami (the reactor)
        g.players[0].battle.push(inst(2, &["T-BLU"])); // a blue Digimon to gain ＜Rush＞
        g.players[0].battle.push(inst(3, &["T-LAB", "T-HOST"])); // host with Labramon under it
        g.players[0].battle.push(inst(4, &["T-DRV"])); // the driver
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 4 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    *options.iter().find(|&&x| x == 2).unwrap_or(&2),
                ])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Tamer suspended (the cost)"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Rush),
            "the blue Digimon gained ＜Rush＞"
        );
    }

    // REVERT-PROOF: a normal play-from-hand of a Digimon must NOT trigger the N2 effect (from_digivolution false).
    #[test]
    fn normal_play_does_not_trigger_n2() {
        let reg = Registry::new(vec![&CARD, &LABRAMON, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT17-082"]));
        g.players[0].battle.push(inst(2, &["T-BLU"]));
        g.players[0].hand = vec!["T-LAB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "a hard play-from-hand leaves from_digivolution false → no suspend, no ＜Rush＞"
        );
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Rush),
            "no ＜Rush＞ from a normal play"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-082".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-082")),
            "Minami was played from security for free"
        );
    }
}
