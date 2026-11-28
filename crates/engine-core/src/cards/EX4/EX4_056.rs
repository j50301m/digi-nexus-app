//! EX4-056 Crowmon（ヤタガラモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Mysterious Bird].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   [When Attacking] If you have a purple Tamer in play, this Digimon may digivolve into [Ravemon]
//!     in your hand for the digivolution cost.
//! [Inherited]
//!   [On Deletion] If deleted outside of a battle, delete 1 of your opponent's level 5 or lower
//!     Digimon.
//! [Security] (none)
//! Q&A: Q3498 — a deletion by an opponent's ＜De-Digivolve＞ effect is NOT a battle deletion, so the
//!   inherited [On Deletion] "outside of a battle" DOES fire.
//!
//! - inherited `[On Deletion]` (BT13-079 idiom): when THIS carrier is deleted OUTSIDE OF A BATTLE
//!   (`Cause != Battle`), delete 1 of the controller's opponent's Lv≤5 Digimon (mandatory pick).

use crate::card_query::catalog::ex4_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_056::DELETE_PICK;
use crate::decision::prompt::catalog::ex4_056::DV_GATE;
use crate::decision::prompt::catalog::ex4_056::DV_PICK;

/// "a purple Tamer" (battle-area top card).
fn purple_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.has_color(Color::Purple)
}

fn when_attacking_digivolve_into_ravemon(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have a purple Tamer in play".
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, purple_tamer) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // "[Ravemon] in your hand" whose printed digivolution line accepts THIS Digimon (reqs enforced).
    let valid: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 0 },
        |d| query::NAME_EXACT_1.matches(&d),
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if valid.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = valid
            .iter()
            .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &DV_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = valid.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::FULL,
            requirements: crate::effect_evolution::catalog::ex4_056::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_on_deletion_delete(ctx: &Ctx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    // "this card" (the carrier's controller) + "outside of a battle" (Q3498: cause != battle).
    if *owner != ctx.controller || *cause == Cause::Battle {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX4-056",
    name: "ヤタガラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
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
    traits: &[crate::TypeTrait::MYSTERIOUS_BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a purple Tamer in play, this Digimon may digivolve into [Ravemon] in your hand for the digivolution cost.",
                "【アタック時】紫の自分のテイマーがいるなら、このデジモンを自分の手札の「レイヴモン」に進化コストを支払って進化できる。",
                "【攻擊時】若場上存在我方紫色馴獸師，此數碼寶貝可以耗費進化消耗值進化成我方手牌中的「鴉神獸」。",
                "【攻击时】若我方的场上存在紫色驯兽师，则可以支付进化费用将此数码宝贝进化成我方手牌中的“渡鸦兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If deleted outside of a battle, delete 1 of your opponent's level 5 or lower Digimon.",
                "【消滅時】このデジモンがバトル以外で消滅していたなら、Lv.5以下の相手のデジモン1体を消滅させる。",
                "【消滅時】若此數碼寶貝因對戰之外的原因消滅時，消滅對方1隻Lv.5以下的數碼寶貝。",
                "【消灭时】若此数码宝贝被战斗以外的方式消灭，则消灭对方1只等级不高于Lv.5的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_digivolve_into_ravemon(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RAVEMON: CardDef = CardDef {
        number: "T-RAVE",
        name: "レイヴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PTAMER: CardDef = CardDef {
        number: "T-PTAM",
        name: "PurpleTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 [Main] driver that deletes iid 1 by effect (an "outside of a battle" deletion).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking] with a purple Tamer in play: Crowmon digivolves itself into [Ravemon] in hand.
    #[test]
    fn attacking_with_purple_tamer_digivolves_into_ravemon() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &PTAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-056"], false));
        g.players[0].battle.push(inst(2, &["T-PTAM"], false));
        g.players[0].hand = vec!["T-RAVE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[1].security = vec!["T-FILL".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            top.stack(),
            vec!["EX4-056", "T-RAVE"],
            "digivolved into [Ravemon]"
        );
    }

    // Regression: "a purple Tamer in play" is the Tamer's CURRENT colour. A printed-red
    // Tamer an effect made purple (§2-2 gained colour, Q1728) IS a purple Tamer — the digivolve is
    // offered and taken. (The printed read answered "red" and never offered it.)
    #[test]
    fn attacking_with_a_tamer_that_is_purple_only_by_effect_digivolves() {
        static RTAMER: CardDef = CardDef {
            number: "T-RTAM",
            name: "RedTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RAVEMON, &RTAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-056"], false));
        let mut tamer = inst(2, &["T-RTAM"], false); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Purple),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["T-RAVE".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-FILL".into()];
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let top = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            top.stack(),
            vec!["EX4-056", "T-RAVE"],
            "the Tamer is purple NOW ⇒ the digivolve was offered ⇒ [Ravemon]"
        );
    }

    // Without a purple Tamer, the [When Attacking] digivolve is never offered.
    #[test]
    fn attacking_without_purple_tamer_no_offer() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX4-056"], false));
        g.players[0].hand = vec!["T-RAVE".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no purple Tamer → no digivolve offer"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec!["EX4-056"]
        );
    }

    // Inherited [On Deletion] outside a battle: an effect-deletion of the carrier deletes 1 opp Lv≤5.
    #[test]
    fn inherited_on_deletion_outside_battle_deletes_low_level() {
        let reg = Registry::new(vec![&CARD, &RAVEMON, &OPP4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 uses an effect to delete p0's Digimon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 30;
        // p0 Digimon (iid 1) with Crowmon buried under a Ravemon top (the inherited carrier).
        g.players[0]
            .battle
            .push(inst(1, &["EX4-056", "T-RAVE"], false));
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-OPP4"], false)); // p1's own Lv.4 — the delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the inherited [On Deletion] deleted the opponent's Lv.4"
        );
    }
}
