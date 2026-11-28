//! EX4-011 ChaosGallantmon（カオスデュークモン） — digimon / red·purple / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Dark Knight].
//! Digivolve: colors red·purple; cost 4; level 5.
//! Effect: [特殊進化] 〔進化〕『名称に「メガログラウモン」を含むLv.5』から3
//! {トラッシュ}【自分のターン終了時】進化元を持つ名称に「デュークモン」を含む自分のデジモン1体を消滅させることで、このカードをコストを支払わずに登場できる。【登場時】DP7000以下の相手のデジモン1体を消滅させる。お互いのトラッシュ合計10枚ごとに、このDP消滅効果の上限+2000。
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::ex4_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_011::DELETE_PICK;
use crate::decision::prompt::catalog::ex4_011::PLAY_GATE;
use crate::decision::prompt::catalog::ex4_011::SACRIFICE_PICK;

static TRASH_END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Required,
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: true,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| {
                        digivolution_card_count(ctx.game, iid) >= 1
                            && ctx.matches_name(iid, &query::NAME_CONTAINS_GALLANTMON)
                    })
                    .collect()
            },
            prompt: &SACRIFICE_PICK,
            read: None,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            {
                if !ctx.pick_yesno_prompt(&PLAY_GATE)? {
                    return Ok(Outcome::Nothing);
                }
                let Some(trash_index) = ctx.source_trash_index() else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Trash,
                    index: trash_index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }]))
            }
        }),
    }),
};

fn on_play_delete(ctx: &Ctx) -> RunResult {
    let total: usize = (0..2usize).map(|__seat| ctx.game.trash_len(__seat)).sum();
    let cap = CardNumber::new(7000_i32).plus(CardNumber::new((total / 10) as i32).times(2000));
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| ctx.dp(iid) <= cap.plus(ctx.dp_deletion_cap_bonus()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
    {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-011",
    name: "カオスデュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("メガログラウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_KNIGHT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash][End of Your Turn]",
                "{トラッシュ}【自分のターン終了時】",
                "［廢卡區］【我方回合結束時】",
                "[废弃区]【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[Trash][End of Your Turn] By deleting 1 of your Digimon with digivolution cards and [Gallantmon] in its name, you may play this card without paying the cost.",
                "{トラッシュ}【自分のターン終了時】進化元を持つ名称に「デュークモン」を含む自分のデジモン1体を消滅させることで、このカードをコストを支払わずに登場できる。",
                "［廢卡區］【我方回合結束時】消滅我方1隻持有進化元且名稱包含「紅蓮騎士獸」的數碼寶貝，此卡片不需耗費消耗值即可登場。",
                "[废弃区]【我方的回合结束时】可消灭我方1只拥有进化源且名称中包含“公爵兽”的数码宝贝，并可以不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's Digimon with 7000 DP or less. For every 10 total cards in both players' trashes, add 2000 to the maximum this DP-based deletion effect can delete.",
                "【登場時】DP7000以下の相手のデジモン1体を消滅させる。お互いのトラッシュ合計10枚ごとに、このDP消滅効果の上限+2000。",
                "【登場時】消滅對方1隻DP值7000以下的數碼寶貝。雙方的廢卡區合計每有10張卡片，此DP消滅效果的上限+2000。",
                "【登场时】消灭对方1只DP不高于7000的数码宝贝。双方的废弃区中合计每有10张卡牌，此DP消灭效果的上限+2000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_END_OF_TURN_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A friendly [Gallantmon]-named Digimon WITH a digivolution card (the sacrifice).
    static GALLANT: CardDef = CardDef {
        number: "T-GAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SHIFT: CardDef = CardDef {
        number: "T-SHIFT",
        name: "Shiftmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveToHand {
                            player: 0,
                            zone: CardZone::Trash,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A ＜Evade＞ [Gallantmon]: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_GALLANT: CardDef = CardDef {
        number: "T-EGAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };
    static VANISH_GALLANT: CardDef = CardDef {
        number: "T-VANISH",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        effects: &[Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveToHand {
                            player: 0,
                            zone: CardZone::Trash,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting" cost was not executed ⇒ the play
    // gate is never reached and ChaosGallantmon stays in the trash.
    #[test]
    fn an_evaded_sacrifice_withholds_the_free_play() {
        let reg = Registry::new(vec![&CARD, &EVADE_GALLANT, &UNDER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].trash = vec!["EX4-011".into()];
        g.players[0].battle.push(inst(1, &["T-UND", "T-EGAL"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The ＜Evade＞ offer and (were it reached) the play gate — answer yes to both.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    panic!("[On Play] must not run when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX4-011"),
            "§15-7-2: the cost was not executed ⇒ ChaosGallantmon stays in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "nothing was played ⇒ no [On Play] deletion"
        );
    }

    #[test]
    fn trash_end_of_turn_deletes_gallantmon_then_plays_free_and_kills_foe() {
        let reg = Registry::new(vec![&CARD, &GALLANT, &UNDER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        // ChaosGallantmon sits in the trash (the {Trash} box source).
        g.players[0].trash = vec!["EX4-011".into()];
        // A [Gallantmon]-named Digimon with a digivolution card (T-UND under T-GAL) to sacrifice.
        g.players[0].battle.push(inst(1, &["T-UND", "T-GAL"]));
        // A DP-7000 opponent Digimon — deletable by the base 7000 cap.
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        // End the turn → fires the {Trash}[End of Your Turn] box.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // sacrifice the Gallantmon
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // [On Play] delete the foe
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "sacrificed the Gallantmon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-011")),
            "ChaosGallantmon was played from the trash for free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Play] deleted the DP-7000 foe"
        );
    }

    // Q3448: once the sacrifice is deleted (the cost), declining the "you may play" gate must NOT undo
    // the delete — the Gallantmon stays deleted, this card stays in the trash, and [On Play] never runs.
    #[test]
    fn trash_end_of_turn_delete_then_decline_play_keeps_sacrifice_deleted() {
        let reg = Registry::new(vec![&CARD, &GALLANT, &UNDER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].trash = vec!["EX4-011".into()];
        g.players[0].battle.push(inst(1, &["T-UND", "T-GAL"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // pay the delete cost (the engage point)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the play (Q3448)
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "sacrifice stays deleted after declining"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX4-011"),
            "declined play → ChaosGallantmon stays in the trash"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-011")),
            "declined play → ChaosGallantmon is not on the field"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Play] never fired → the foe survives"
        );
    }

    #[test]
    fn trash_source_anchor_follows_a_prior_trash_removal() {
        let reg = Registry::new(vec![&CARD, &GALLANT, &UNDER, &FOE, &SHIFT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].trash = vec!["T-SHIFT".into(), "EX4-011".into()];
        g.players[0].battle.push(inst(1, &["T-UND", "T-GAL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => e.answer_choice(Answer::Number(
                    options
                        .iter()
                        .position(|o| o.card == "T-SHIFT")
                        .unwrap_or(0) as i32,
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-011"))
        );
    }

    #[test]
    fn paid_delete_cannot_substitute_a_departed_source_copy() {
        let reg = Registry::new(vec![&CARD, &VANISH_GALLANT, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].trash = vec!["EX4-011".into(), "EX4-011".into()];
        g.players[0].battle.push(inst(1, &["T-UND", "T-VANISH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the paid sequence settled");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().map(String::as_str) != Some("EX4-011")),
            "the remaining copy was not played"
        );
        assert!(
            c.players[0].hand.iter().any(|card| card == "EX4-011"),
            "the anchored original left for hand"
        );
        assert!(
            c.players[0].trash.iter().any(|card| card == "EX4-011"),
            "the other same-number copy remained in trash"
        );
        assert!(
            c.players[0].trash.iter().any(|card| card == "T-VANISH"),
            "the Gallantmon sacrifice was deleted as the paid cost"
        );
    }
}
