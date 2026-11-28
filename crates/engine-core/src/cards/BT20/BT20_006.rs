//! BT20-006 DemiMeramon（プチメラモン） — Digimon (Digi-Egg) / Purple / Lv.2 / In-Training / [Flame][LIBERATOR].
//! Effect: (none)
//! Inherited: [On Deletion] You may return 1 Digimon card with the [Ghost] trait from your trash to
//!            the hand.
//! Security: (none)
//! Q&A:
//!   Q4285/Q4286: when THIS box and another inherited [On Deletion] box (BT20-063 Ghostmon) both
//!     trigger on the same deletion, each is its own pending effect — resolving this one (returning a
//!     card from trash to hand) does not consume or block the other. Modelled naturally: each
//!     `[On Deletion]` box is enqueued independently and resolved on its own re-run.
//!
//! - Inherited `[On Deletion]` (`When::OnDeletion`, `ActiveAt::Inherited` — the ST21-01 / BT19-006
//!   idiom): fires when the Digimon this egg sits UNDER as a digivolution card is deleted. The same
//!   card deleted as a battle-area TOP does NOT fire it. No "other than in battle" clause here, so it
//!   fires on ANY deletion cause (battle / effect / rule check).
//! - "You may return 1 Digimon card with the [Ghost] trait from your trash to the hand" — OPTIONAL
//!   (JA 「できる」 / "may") → labeled yes/no gate THEN the mandatory pick (BT19-001 idiom). The trash
//!   is read AFTER the deletion resolved, so the just-deleted carrier stack (and this egg) is itself
//!   eligible when a [Ghost] Digimon card sits there. Skipped silently with no [Ghost] Digimon in trash.
//!   `Op::MoveToHand { Trash, [idx] }`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_006::RETURN_GATE;
use crate::decision::prompt::catalog::bt20_006::RETURN_PICK;

/// "Digimon card with the [Ghost] trait".
fn ghost_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt20_006::TRAIT_EXACT_1.matches(&d)
}

fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let matching: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ghost_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "may": gate first (skip everything when no [Ghost] Digimon is in the trash), then the pick.
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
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
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-006",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::LIBERATOR],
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
            "[On Deletion] You may return 1 Digimon card with the [Ghost] trait from your trash to the hand.",
            "【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つデジモンカード1枚を手札に戻せる。",
            "【消滅時】從我方廢卡區中，可將1張擁有「幽靈型」特徵的數碼寶貝卡放回手牌。",
            "【消灭时】可以从我方的废弃区中，将1张拥有“幽灵型”特征的数码宝贝卡牌放回到手牌中。",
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

    // The carrier (DemiMeramon buried) — a Lv.4 purple Digimon (NOT itself [Ghost]).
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
    // A [Ghost] Digimon — the recall candidate.
    static GHOST: CardDef = CardDef {
        number: "T-GHOST",
        name: "ゴースモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A non-[Ghost] Digimon in the trash (never a candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 deleter to drive an effect deletion of the carrier.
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: opt in → return a [Ghost] Digimon from trash to hand. The non-[Ghost] stays.
    #[test]
    fn on_deletion_returns_ghost_when_opted() {
        let reg = Registry::new(vec![&CARD, &HOST, &GHOST, &PLAIN, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can activate the deleter
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-006", "T-HOST"])); // carrier, DemiMeramon buried
        g.players[0].trash = vec!["T-PLAIN".into(), "T-GHOST".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options.len(), 1, "only the [Ghost] Digimon is a candidate");
                    e.answer_choice(Answer::Indices(vec![0]))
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
            "carrier deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GHOST"),
            "[Ghost] Digimon recalled"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-GHOST"),
            "left the trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "non-[Ghost] stays"
        );
    }

    // [On Deletion]: declining the "may" gate returns nothing.
    #[test]
    fn on_deletion_decline_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &GHOST, &DEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-006", "T-HOST"]));
        g.players[0].trash = vec!["T-GHOST".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GHOST"),
            "declined → [Ghost] stays in the trash"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-GHOST"),
            "nothing returned"
        );
    }

    // No [Ghost] Digimon in the trash → nothing offered (no pause).
    #[test]
    fn no_ghost_does_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &PLAIN, &DEL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-006", "T-HOST"]));
        g.players[0].trash = vec!["T-PLAIN".into()];
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(
                !matches!(e.decision().expect("d").kind, DecisionKind::YesNo),
                "no [Ghost] Digimon → no gate offered"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLAIN"),
            "trash unchanged"
        );
    }
}
