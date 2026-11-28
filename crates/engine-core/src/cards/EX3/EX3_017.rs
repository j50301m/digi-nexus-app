//! EX3-017 Ebidramon（エビドラモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, [Aquatic], Data, rarity C.
//! Digivolve: Blue Lv.3, cost 2.
//! Effect: [On Play] 1 of your blue Digimon gains ＜Blocker＞ until the end of your opponent's turn.
//!         When played from digivolution cards, unsuspend that Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q3385.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_017::BLOCKER_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(play) = ctx.event.digimon_plays().find(|play| play.iid == me) else {
        return Ok(Outcome::Nothing);
    };
    let from_digivolution = play.from_digivolution();
    // Clause 1 — "1 of your blue Digimon gains ＜Blocker＞ until the end of your opponent's turn".
    let blue = ctx.all_digimons(Filter::your_digimon().color(Color::Blue));
    let Some(target) = ctx
        .pick_from_iids_prompt(blue, 1, 1, &BLOCKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = vec![Op::GrantKeyword {
        targets: vec![target.clone()],
        keyword: Kw::Blocker,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }];
    // Clause 2 — only "when played from digivolution cards": MANDATORY unsuspend that Digimon.
    if from_digivolution {
        ops.push(Op::Unsuspend { iid: target });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-017",
    name: "エビドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC],
    effect_texts: &[EffectText {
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
            "[On Play] 1 of your blue Digimon gains ＜Blocker＞ until the end of your opponent's turn. When played from digivolution cards, unsuspend that Digimon.",
            "【登場時】次の相手のターン終了まで、青の自分のデジモン1体は≪ブロッカー≫を得る。進化元から登場していたとき、そのデジモンをアクティブにする。",
            "【登場時】在下一個對方回合結束前，我方1隻藍色數碼寶貝獲得《格擋》。從進化元中登場時，該數碼寶貝置為活動狀態。",
            "【登场时】直到下个对方的回合结束为止，我方的1只蓝色数码宝贝获得《阻挡者》效果。当从进化源中登场时，将该数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host with Ebidramon buried under it (the from-digivolution-cards play).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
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
                                ctx.game.test_reference(1),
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Hard play from hand: grant ＜Blocker＞ to a chosen blue Digimon; that Digimon is NOT unsuspended.
    #[test]
    fn hard_play_grants_blocker_no_unsuspend() {
        let reg = Registry::new(vec![&CARD, &BASE3, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX3-017".into()];
        g.players[0].deck = vec!["T-B3".into()];
        g.players[0].battle = vec![inst(9, &["T-HOST"], true)]; // suspended blue Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 9, Property::Blocker),
            "the chosen blue Digimon has ＜Blocker＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "no unsuspend on a hard play"
        );
    }

    // Played from digivolution cards onto a suspended blue Digimon: grant ＜Blocker＞ AND unsuspend it.
    #[test]
    fn from_digivolution_unsuspends_that_digimon() {
        let reg = Registry::new(vec![&CARD, &BASE3, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // iid 1: HOST on top (suspended), Ebidramon at stack_index 0.
        g.players[0].battle = vec![inst(1, &["EX3-017", "T-HOST"], true)];
        g.players[0].deck = vec!["T-B3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Pick the suspended host (iid 1) as the blue Digimon → it gets Blocker + unsuspend.
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.iter().copied().find(|&x| x == 1).unwrap_or(1);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "that Digimon gained ＜Blocker＞"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "that Digimon was unsuspended (played from digivolution cards)"
        );
    }
    #[test]
    fn kaiser_ebidramon_unsuspends_the_chosen_host_and_blocks_until_next_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX3-017", "BT10-025");
            game.players[owner].battle[0].suspended = true;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert!(
                !engine.game().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended,
                "Q3385: the selected recipient, not necessarily Ebidramon, unsuspends"
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Blocker
            ));
            for _ in 0..2 {
                assert_eq!(
                    witness::act(&mut engine, &registry, Action::Pass),
                    StepResult::Idle
                );
                assert!(
                    crate::has_keyword(engine.game(), &registry, 1, Property::Blocker),
                    "next opponent end has not yet occurred"
                );
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Blocker
            ));
        }
    }
    #[test]
    fn own_hard_play_ebidramon_does_not_unsuspend_but_grant_reaches_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].battle =
                vec![witness::instance(1, &["BT10-025"]).with_suspended(true)];
            game.players[owner].hand = vec!["EX3-017".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::Idle
            );
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended,
                "ordinary play is not from digivolution cards"
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Blocker
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Blocker
            ));
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert!(!crate::has_keyword(
                engine.game(),
                &registry,
                1,
                Property::Blocker
            ));
        }
    }
}
