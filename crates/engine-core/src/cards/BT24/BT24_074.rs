//! BT24-074 SkullSeadramon（スカルシードラモン） — Digimon / Purple·Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Undead]/[Titan]/[TS] / (Rule) Trait: Has [Aquatic] Type.
//! Digivolve: Purple·Blue Lv.4: Cost 4 (§4-24 dual colour = TWO single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Aqua] or [Sea Animal] in any trait or
//!   w/[TS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Trash any 3 digivolution cards from 1 of your opponent's
//!     Digimon. Then, if played by effects, delete 1 of your opponent's Digimon with no
//!     digivolution cards.
//! [Inherited] [When Attacking] [Once Per Turn] By placing 1 of your other Digimon as this
//!   Digimon's bottom digivolution card, it unsuspends.
//! [Security] (none)
//! Q&A: Q5652 — the [On Deletion]… (BT24-074 has no [On Deletion]; Q5652 defines this card's
//!   OR-set wording family: name-contains [Seadramon] OR the [TS] trait — not applicable here,
//!   kept for the record from the official page).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_074::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_074::PLACE_GATE;
use crate::decision::prompt::catalog::bt24_074::PLACE_PICK;
use crate::decision::prompt::catalog::bt24_074::TARGET_PICK;

/// Step 1: "Trash any 3 digivolution cards from 1 of your opponent's Digimon."
fn trash_three_unders(ctx: &Ctx) -> RunResult {
    // Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing. (§1-3-2 do-what-you-can.)
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if cands.is_empty() {
        return delete_bare_when_effect_played(ctx);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TARGET_PICK)?
        .first()
        .cloned()
    else {
        return delete_bare_when_effect_played(ctx);
    };
    // "any 3" — the player chooses WHICH; the engine caps at what the target has
    // (do-what-you-can), face-down cards included.
    Ok(Outcome::then_sequence(
        vec![Op::TrashChosenDigivolution {
            iid: target,
            count: Declared::Fixed(3),
            digiburst: false,
            selected: None,
        }],
        |ctx, _| delete_bare_when_effect_played(ctx),
    ))
}

fn delete_bare_when_effect_played(ctx: &Ctx) -> RunResult {
    if !matches!(&ctx.event, Event::Played { play, .. } if play.by_effect && Some(play.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// Inherited `[When Attacking][OPT]`: by placing 1 of your OTHER Digimon as this Digimon's bottom
/// digivolution card, it unsuspends.
static INHERITED_PLACE_THEN_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        prompt: &PLACE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT24-074",
    name: "スカルシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [特殊進化] 〔進化〕特徴に「水棲」を含むLv.4/特徴に「TS」を持つLv.4:コスト3
        DigivolveReq {
            level: Some(4),
            cost: 3,
            trait_fragments: &["水棲"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["水棲型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 of your other Digimon as this Digimon's bottom digivolution card, it unsuspends.",
                "【アタック時】[ターンに1回]他の自分のデジモン1体をこのデジモンの進化元の下に置くことで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］將我方1隻其他的數碼寶貝放置在此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可将我方另1只数码宝贝置于此数码宝贝的进化源最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash any 3 digivolution cards from 1 of your opponent's Digimon. Then, if played by effects, delete 1 of your opponent's Digimon with no digivolution cards.",
                "【登場時】【進化時】相手のデジモン1体の進化元を選んで3枚破棄する。その後、効果で登場していたなら、進化元を持たない相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】選擇並廢除3張對方1隻數碼寶貝的進化元卡。之後，若因效果登場，消滅對方1隻未持有進化元的數碼寶貝。",
                "【登场时】【进化时】选择并丢弃对方1只数码宝贝的3张进化源。此后，若是通过效果登场，则消灭对方1只没有进化源的数码宝贝。",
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
                run: |ctx| trash_three_unders(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_three_unders(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PLACE_THEN_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Purple Lv.4 digivolve target for the printed line (cost 4).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p0 [Main] driver that effect-plays BT24-074 from the trash (fires PlayedByEffect).
    static PLAYER_CARD: CardDef = CardDef {
        number: "T-PLAYER",
        name: "Playermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    let Some(index) = ctx.game.trash(p).iter().position(|c| c == "BT24-074") else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            payment: Payment::WithoutPaying,
                            player: p,
                            zone: Zone::Trash,
                            index,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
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

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines, never one 2-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.trait_fragments == ["水棲"] && r.cost == 3 && r.level == Some(4)),
            "the 特徴に「水棲」を含む line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 3 && r.level == Some(4)),
            "the 特徴に「TS」を持つ line"
        );
        assert_eq!(CARD.rule_traits, ["水棲型"]);
    }

    // A hard play: step 1 only — 3 chosen digivolution cards trashed, NO delete (not effect-played).
    #[test]
    fn hard_play_trashes_three_unders_no_delete() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT24-074".into()];
        g.players[1].battle.push(inst(
            10,
            &["T-FILL", "T-FILL", "T-FILL", "T-OPP5"], // 3 unders + top
        ));
        g.players[1].battle.push(inst(11, &["T-FILL"])); // a bare Digimon (step-2 canary)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10, 11],
                        "the bare Digimon is offered too (Q2007)"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert_eq!(t.stack().len(), 1, "3 digivolution cards trashed");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no delete on a hard play (step 2 needs an effect play)"
        );
    }

    // An EFFECT play: step 1 AND step 2 — the bare opponent Digimon is deleted.
    #[test]
    fn effect_play_also_deletes_a_bare_digimon() {
        for (already_bare, has_unders) in [(true, true), (false, true), (true, false)] {
            let reg = Registry::new(vec![&CARD, &FILLER, &OPP5, &PLAYER_CARD]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 5;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["T-PLAYER"]));
            g.players[0].trash = vec!["BT24-074".into()];
            g.players[1].battle.push(inst(
                10,
                if has_unders {
                    &["T-FILL", "T-OPP5"]
                } else {
                    &["T-OPP5"]
                },
            ));
            if already_bare {
                g.players[1].battle.push(inst(11, &["T-FILL"]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 1 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        let deleting =
                            e.decision().unwrap().prompt.label.as_ref() == Some(&DELETE_PICK);
                        if deleting {
                            assert_eq!(
                                e.game().players[1]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 10)
                                    .unwrap()
                                    .stack()
                                    .len(),
                                1
                            );
                            assert!(
                                options.contains(&10),
                                "the newly stripped Digimon is eligible"
                            );
                            e = Engine::restore(e.snapshot(), &reg);
                        }
                        e.answer_choice(Answer::Iids(vec![if deleting && already_bare {
                            11
                        } else {
                            10
                        }]))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    // A pending-order / mode choice, if raised: take the first.
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        assert!(options.len() <= 1, "one OnPlay frame");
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
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT24-074")),
                "SkullSeadramon entered play by effect"
            );
            if already_bare {
                let target = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
                assert_eq!(target.stack().len(), 1);
                assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
            } else {
                assert!(c.players[1].battle.is_empty());
                assert!(
                    c.players[1]
                        .trash
                        .iter()
                        .any(|card| card.number() == &"T-OPP5".to_string())
                );
            }
            assert_eq!(r, StepResult::Idle);
        }
    }

    // Inherited [When Attacking][OPT]: pay by placing the other Digimon under → unsuspends.
    #[test]
    fn inherited_place_other_under_and_unsuspend() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-074", "T-OPP5"]));
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(!host.suspended, "unsuspended by the paid cost");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-FILL"),
            "the other Digimon became the BOTTOM digivolution card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "it left the field"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into SkullSeadramon trashes 3 digivolution cards from the opponent's stacked Digimon.
    #[test]
    fn when_digivolving_trashes_three_unders() {
        let reg = Registry::new(vec![&CARD, &HOST4, &FILLER, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-HOST4"]));
        g.players[0].hand = vec!["BT24-074".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-FILL", "T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1, 2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("target");
        assert_eq!(t.stack().len(), 1, "3 digivolution cards trashed");
    }
}
