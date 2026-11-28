//! EX3-015 Crabmon（ガニモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Crustacean], Data, rarity C.
//! Digivolve: Blue Lv.2, cost 0.
//! Effect: [On Play] 1 of your blue Digimon gains ＜Jamming＞ for the turn. (This Digimon can't be
//!         deleted in battles against Security Digimon.) When played from digivolution cards, you
//!         may place 1 blue level 5 or lower Digimon card from your hand under that Digimon as its
//!         bottom digivolution card.
//! Inherited: (none)
//! Security: (none)
//! Q3378: the placement targets the Digimon chosen to gain Jamming.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_015::JAMMING_PICK;

use crate::decision::prompt::catalog::ex3_015::PLACE_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(play) = ctx.event.digimon_plays().find(|play| play.iid == me) else {
        return Ok(Outcome::Nothing);
    };
    let from_digivolution = play.from_digivolution();
    // Clause 1 — "1 of your blue Digimon gains ＜Jamming＞ for the turn" (mandatory pick).
    let blue = ctx.all_digimons(Filter::your_digimon().color(Color::Blue));
    let Some(target) = ctx
        .pick_from_iids_prompt(blue, 1, 1, &JAMMING_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let ops = vec![Op::GrantKeyword {
        targets: vec![target.clone()],
        keyword: Kw::Jamming,
        duration: Duration::ThisTurn,
    }];
    if !from_digivolution {
        return Ok(Outcome::Sequence(ops));
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        let mut ops = Vec::new();
        let hand_cands: Vec<usize> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon
                        && d.printed_colors().contains(&Color::Blue)
                        && d.printed_level().matches(|l| l <= 5)
                })
            })
            .map(|(i, _)| i)
            .collect();
        if !hand_cands.is_empty() {
            let opts: Vec<CardId> = hand_cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            if let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first()
                && let Some(&hand_index) = hand_cands.get(pos)
            {
                ops.push(Op::PlaceHandCardUnderAsDigivolution {
                    host: target,
                    hand_index,
                    bottom: true,
                });
            }
        }
        Ok(ops_or_nothing(ops))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-015",
    name: "ガニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CRUSTACEAN],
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
            "[On Play] 1 of your blue Digimon gains ＜Jamming＞ for the turn. (This Digimon can't be deleted in battles against Security Digimon.) When played from digivolution cards, you may place 1 blue level 5 or lower Digimon card from your hand under that Digimon as its bottom digivolution card.",
            "【登場時】このターンの間、青の自分のデジモン1体は≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。進化元から登場していたとき、自分の手札から、青のLv.5以下のデジモンカード1枚をそのデジモンの進化元の下に置ける。",
            "【登場時】此回合內，我方1隻藍色數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。從進化元中登場時，從我方手牌中，1張藍色Lv.5以下的數碼寶貝卡可以放置在該數碼寶貝的進化元下面。",
            "【登场时】本回合中，我方的1只蓝色数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。当从进化源中登场时，可以从我方的手牌中，将1张等级不高于Lv.5的蓝色数码宝贝卡牌置于该数码宝贝的进化源最下方。",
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

    static EGG2: CardDef = CardDef {
        number: "T-EGG2",
        name: "Eggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    // A blue ≤Lv5 Digimon in hand (the place-under target).
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A host with Crabmon sitting under it (played out from digivolution cards).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // [Main] plays the under-card at stack_index 0 (Crabmon) OUT as a fresh Digimon.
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Hard play from hand: grant ＜Jamming＞ to a blue Digimon; no place-under (not from dvc).
    #[test]
    fn hard_play_grants_jamming_only() {
        let reg = Registry::new(vec![&CARD, &EGG2, &BLUE5, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX3-015".into(), "T-B5".into()];
        g.players[0].deck = vec!["T-EGG2".into()];
        g.players[0].battle = vec![inst(9, &["T-HOST"])]; // another blue Digimon to receive Jamming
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
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 9, Property::Jamming),
            "the chosen blue Digimon has ＜Jamming＞"
        );
        // The hand [T-B5] was NOT placed under (hard play, not from digivolution cards).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-B5"),
            "no place-under on a hard play"
        );
    }

    // Played from digivolution cards: grant ＜Jamming＞ to that Digimon, then place a blue ≤Lv5 hand
    // card under THAT Digimon (Q3378 — the chosen blue Digimon, here Crabmon itself iid choice).
    #[test]
    fn from_digivolution_places_hand_card_under_that_digimon() {
        let reg = Registry::new(vec![&CARD, &EGG2, &BLUE5, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // iid 1: HOST on top, Crabmon at stack_index 0 (a digivolution card).
        g.players[0].battle = vec![inst(1, &["EX3-015", "T-HOST"])];
        g.players[0].hand = vec!["T-B5".into()];
        g.players[0].deck = vec!["T-EGG2".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Two blue Digimon exist (HOST iid 1 + the freshly-played Crabmon iid 50); pick
                // Crabmon so "that Digimon" (the clause-2 place-under target) is Crabmon (Q3378).
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.iter().copied().find(|&i| i != 1).unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.label.as_ref(),
                        Some(PLACE_PICK.text())
                    );
                    let crab = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid != 1)
                        .unwrap();
                    assert!(crate::has_keyword(
                        e.game(),
                        &reg,
                        crab.iid,
                        Property::Jamming
                    ));
                    assert_eq!(crab.stack().len(), 1);
                    assert_eq!(e.game().players[0].hand, vec!["T-B5".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Crabmon entered the battle area and got a blue ≤Lv5 hand card placed under it.
        let crab = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX3-015"))
            .expect("Crabmon on field");
        assert!(
            crab.stack().iter().any(|x| x == "T-B5"),
            "the blue ≤Lv5 hand card was placed under Crabmon"
        );
        assert!(
            crate::has_keyword(c, &reg, crab.iid, Property::Jamming),
            "that Digimon gained ＜Jamming＞"
        );
    }
}
