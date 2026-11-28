//! BT19-006 Pagumon（パグモン） — Digimon (Digi-Egg) / Purple / Lv.2 / In-Training / [Lesser].
//! Effect: (none)
//! Inherited: [On Deletion] If deleted other than in battle, return 1 level 3 purple Digimon card from
//!            your trash to the hand.
//! Security: (none)
//!
//! - Inherited `[On Deletion]` (`When::OnDeletion`, `ActiveAt::Inherited` — the ST21-01 Tsunomon
//!   idiom): fires when the Digimon this egg sits UNDER as a digivolution card is deleted; the same
//!   card deleted as a battle-area TOP does NOT fire it. "If deleted other than in battle" gates on
//!   `Event::Deleted { cause }` ≠ `Cause::Battle` (a §14/§13-1-8-3 battle loss is excluded; an effect
//!   deletion or a §17 DP→0 rule check qualifies — BT9-050's cause-gate, inverted). "Return 1 level 3
//!   purple Digimon card from your trash to the hand" is MANDATORY-when-payable (no "may") → a single
//!   labeled pick over the matching trash cards (no yes/no gate); skipped silently when the trash holds
//!   no level-3 purple Digimon. `Op::MoveToHand { Trash, [idx] }`. The trash is read AFTER the deletion
//!   resolved, so the just-deleted stack is itself eligible when it matches.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_006::RETURN_PICK;

/// "1 level 3 purple Digimon card".
fn level3_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors().contains(&Color::Purple)
}

fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    // Self-trigger, "other than in battle" only.
    if *owner != p || *cause == Cause::Battle {
        return Ok(Outcome::Nothing);
    }
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(level3_purple_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = matching.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((trash_idx, _)) = matching.get(pos).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![trash_idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-006",
    name: "パグモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If deleted other than in battle, return 1 level 3 purple Digimon card from your trash to the hand.",
            "【消滅時】バトル以外で消滅していたなら、自分のトラッシュから、紫のLv.3のデジモンカード1枚を手札に戻す。",
            "【消滅時】若因對戰之外的原因消滅時，從我方廢卡區中，將1張紫色Lv.3的數碼寶貝卡放回手牌。",
            "【消灭时】若被战斗以外的方式消灭，则从我方的废弃区中，将1张Lv.3的紫色数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (Pagumon buried) — a Lv.4 purple Digimon (NOT itself a Lv.3 candidate).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.3 purple Digimon — the recall candidate.
    static PUR3: CardDef = CardDef {
        number: "T-PUR3",
        name: "Purplethree",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 NON-purple Digimon (wrong colour).
    static BLU3: CardDef = CardDef {
        number: "T-BLU3",
        name: "Bluethree",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 purple Digimon (wrong level).
    static PUR4: CardDef = CardDef {
        number: "T-PUR4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // A p1 deleter to drive an EFFECT deletion (so `Cause::Effect`, the box's "other than in battle").
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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

    // [On Deletion] by an EFFECT: recall a Lv.3 purple Digimon from the trash. The Lv.3 non-purple
    // and Lv.4 purple in the trash are not candidates.
    #[test]
    fn effect_deletion_recalls_level3_purple() {
        let reg = Registry::new(vec![&CARD, &HOST, &PUR3, &BLU3, &PUR4, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can activate the deleter
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT19-006", "T-HOST"], false)); // carrier, Pagumon buried
        g.players[0].trash = vec!["T-BLU3".into(), "T-PUR4".into(), "T-PUR3".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the Lv.3 purple is offered.
                    assert_eq!(options.len(), 1, "only the Lv.3 purple is a candidate");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier deleted by effect"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUR3"),
            "Lv.3 purple recalled to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PUR3"),
            "left the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BLU3"),
            "Lv.3 non-purple stays"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PUR4"),
            "Lv.4 purple stays"
        );
    }

    // Deleted IN BATTLE → the box does NOT fire (the Lv.3 purple stays in the trash).
    #[test]
    fn battle_deletion_does_not_recall() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &PUR3, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 50;
        // p0's carrier suspended (a valid attack target) — battle-deleted by the 9000 attacker.
        g.players[0]
            .battle
            .push(inst(1, &["BT19-006", "T-HOST"], true));
        g.players[0].trash = vec!["T-PUR3".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(
                !matches!(
                    e.decision().expect("d").kind,
                    DecisionKind::ChooseCards { .. }
                ),
                "no recall on a battle deletion"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier deleted in battle"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PUR3"),
            "Lv.3 purple stays (battle ⇒ no recall)"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-PUR3"));
    }
}
