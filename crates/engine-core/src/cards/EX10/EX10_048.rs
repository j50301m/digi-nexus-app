//! EX10-048 Myotismon（ヴァンデモン） — Digimon / Purple / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Undead].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   When this card would be played, by deleting 1 of your Digimon with [Myotismon] in its text,
//!     reduce the play cost by 4.
//!   [On Play] [On Deletion] 1 of your purple Digimon gains ＜Blocker＞ and ＜Retaliation＞ until your
//!     opponent's turn ends.
//! [Inherited]
//!   [On Deletion] You may play 1 purple Tamer card from your trash suspended without paying the cost.
//! [Security] (none)
//!
//! References: Q5130, Q5131, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_048::GRANT_PICK;
use crate::decision::prompt::catalog::ex10_048::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::ex10_048::PLAY_TAMER_PICK;
use crate::decision::prompt::catalog::ex10_048::REDUCE_GATE;
use crate::decision::prompt::catalog::ex10_048::REDUCE_PICK;

/// `When::WouldBePlayed`: by deleting 1 of your [Myotismon]-text Digimon, reduce this card's cost by 4.
static WOULD_BE_PLAYED_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some((player, card)) = ctx.event.single_play() else {
            return false;
        };
        if *player != ctx.controller || card.as_str() != CARD.number {
            return false;
        }
        // §15-7-2 cost candidates: YOUR [Myotismon]-text Digimon on the field.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(
                    Filter::your_digimon()
                        .in_text(&crate::card_query::catalog::ex10_048::TEXT_MYOTISMON),
                )
            },
            read: None,
            prompt: &REDUCE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(4)),
    }),
};

/// `[On Play]`/`[On Deletion]` shared body: 1 of your purple Digimon gains ＜Blocker＞ + ＜Retaliation＞
/// until the opponent's turn ends.
fn grant_blocker_retaliation(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::your_digimon().color(Color::Purple),
        false,
        &GRANT_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: until_their_turn_end(ctx),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Retaliation,
            duration: until_their_turn_end(ctx),
        },
    ]))
}

/// Inherited `[On Deletion]`: optionally play 1 purple Tamer from the trash, suspended + free.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Tamer
                    && d.printed_colors().contains(&Color::Purple)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_TAMER_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_TAMER_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(index, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-048",
    name: "ヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] 1 of your purple Digimon gains ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends.",
                "【登場時】【消滅時】相手のターン終了まで、紫の自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
                "【登場時】【消滅時】在對方回合結束前，我方1隻紫色數碼寶貝獲得《格擋》和《同行》。",
                "【登场时】【消灭时】直到对方的回合结束为止，我方的1只紫色数码宝贝获得《阻挡者》和《同归于尽》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 purple Tamer card from your trash suspended without paying the cost.",
                "【消滅時】自分のトラッシュから、紫のテイマーカード1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】從我方廢卡區中，1張紫色馴獸師卡不需耗費消耗值即可以休息狀態登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用以休息状态登场1张紫色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by deleting 1 of your Digimon with [Myotismon] in its text, reduce the play cost by 4.",
                "このカードが登場するとき、「ヴァンデモン」の記述がある自分のデジモン1体を消滅させることで、支払う登場コスト-4。",
                "這張卡片登場時，消滅我方1隻有記載「吸血魔獸」的數碼寶貝，耗費登場消耗值-4。",
                "当此卡牌将要登场时，可消灭我方1只记述有“吸血魔兽”的数码宝贝，并使需支付的登场费用-4。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_PLAYED_DISCOUNT_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker_retaliation(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_blocker_retaliation(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Myotismon]-name Digimon (the delete-cost candidate).
    static MYO_DGM: CardDef = CardDef {
        number: "T-MYO",
        name: "ヴェノムヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A plain purple Digimon (a grant target but NOT a [Myotismon]-text delete candidate).
    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A purple Tamer in the trash (inherited play candidate).
    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PTAM",
        name: "Purpletamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.6 top so Myotismon's inherited [On Deletion] is live under it.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.colors, &[Color::Purple]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"アンデッド型")
        );
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.effects[0].when, When::WouldBePlayed);
        // The inherited [On Deletion] box sits at ActiveAt::Inherited.
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.active_at == ActiveAt::Inherited && e.when == When::OnDeletion)
        );
        assert!(crate::TextRef::test_family(crate::TextFamily::Myotismon).matches(&MYO_DGM));
        assert!(!crate::TextRef::test_family(crate::TextFamily::Myotismon).matches(&PURPLE));
    }

    // effect[0]: playing Myotismon with a [Myotismon]-text Digimon on the field asks the gate; yes →
    // that Digimon is deleted and the play pays 7 − 4 = 3.
    #[test]
    fn would_be_played_deletes_and_reduces_by_4() {
        let reg = Registry::new(vec![&CARD, &MYO_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // deep enough that paying never flips the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, &["T-MYO"])); // the delete-cost Digimon
        g.players[0].hand = vec!["EX10-048".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The mandatory grant pick over your purple Digimon (only the just-played Myotismon
                // remains after the cost delete). Choose it.
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "paid 7 − 4 = 3");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the [Myotismon]-text Digimon was deleted (cost)"
        );
    }

    // effect[0] declined: pays the full cost 7.
    #[test]
    fn would_be_played_declined_pays_full() {
        let reg = Registry::new(vec![&CARD, &MYO_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(5, &["T-MYO"]));
        g.players[0].hand = vec!["EX10-048".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 7, "declined → full cost 7");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the [Myotismon]-text Digimon survives"
        );
    }

    // A p0 Digimon whose [Main] deletes iid 1 — the deletion source for the two [On Deletion] boxes.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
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
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // box #2 [On Deletion] (real drive): Myotismon is deleted → another of your purple Digimon gains
    // ＜Blocker＞ + ＜Retaliation＞.
    #[test]
    fn on_deletion_real_grants_blocker_retaliation() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX10-048"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].battle.push(inst(3, &["T-PUR"])); // the surviving grant target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![3])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Myotismon was deleted"
        );
        assert!(
            crate::has_keyword(c, &reg, 3, Property::Blocker),
            "the purple Digimon gained ＜Blocker＞ from [On Deletion]"
        );
        assert!(crate::has_keyword(c, &reg, 3, Property::Retaliation));
    }

    // box #3 inherited [On Deletion] (real drive): the HOST over Myotismon is deleted → play a purple
    // Tamer out of the trash, suspended and free.
    #[test]
    fn inherited_on_deletion_real_plays_suspended_tamer() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER, &TOP, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0; // the play is free — memory must not move
        g.next_iid = 40;
        // Myotismon under a Lv.6 top → its inherited [On Deletion] is live.
        g.players[0].battle.push(inst(1, &["EX10-048", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        g.players[0].trash = vec!["T-PTAM".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-PTAM"))
            .expect("the purple Tamer was played from the trash");
        assert!(tamer.suspended, "it entered suspended");
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PTAM"),
            "it left the trash"
        );
        assert_eq!(c.memory, 0, "played without paying the cost");
    }

    // effect[1] [On Play]: 1 of your purple Digimon gains ＜Blocker＞ + ＜Retaliation＞ (pure run).
    #[test]
    fn on_play_grants_blocker_retaliation() {
        let reg = Registry::new(vec![&CARD, &PURPLE]);
        let answers = [Answer::Iids(vec![2])];
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX10-048"]));
        g.players[0].battle.push(inst(2, &["T-PUR"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-048".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match grant_blocker_retaliation(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::GrantKeyword { targets, keyword: Kw::Blocker, .. } if targets == &[ctx.game.test_reference(2)]
                )));
                assert!(ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::GrantKeyword { targets, keyword: Kw::Retaliation, .. } if targets == &[ctx.game.test_reference(2)]
                )));
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // inherited [On Deletion]: play a purple Tamer from trash suspended, free (pure run).
    #[test]
    fn inherited_on_deletion_plays_suspended_tamer() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER, &TOP]);
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 40;
        // Myotismon under a Lv.6 top → its inherited [On Deletion] is live.
        g.players[0].battle.push(inst(1, &["EX10-048", "T-TOP"]));
        g.players[0].trash = vec!["T-PTAM".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-048".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "T-TOP".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: true,
                    digivolution_cards: vec!["EX10-048".into()],

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match inherited_on_deletion(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        zone: Zone::Trash,
                        enters_suspended: true,
                        ..
                    }
                )),
                "plays the purple Tamer from trash suspended + free, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
    #[test]
    fn deleted_myotismon_grants_end_with_the_current_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            game.memory = if game.turn == 0 { 10 } else { -10 };
            game.players[owner].battle = vec![
                witness::instance(1, &["EX10-048"]),
                witness::instance(2, &["EX11-048"]),
            ];
            game.players[1 - owner].battle = vec![witness::instance(10, &["ST1-03"])];
            game.players[1 - owner].hand = vec!["ST1-16".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::UseOption {
                        player: 1 - owner,
                        hand_idx: 0,
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![2])),
                StepResult::Idle
            );
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .all(|i| i.iid != 1)
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                2,
                Property::Blocker
            ));
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                2,
                Property::Retaliation
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(
                !crate::has_keyword(engine.game(), &registry, 2, Property::Blocker),
                "a source that left the field still grants the keyword, only until the current opponent end"
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                2,
                Property::Retaliation
            ));
        }
    }
}
