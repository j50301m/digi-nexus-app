//! EX4-004 Pinamon（ピナモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Bird].
//! Digivolve: (none — Digi-Egg).
//! [Effect] (none)
//! [Inherited] [On Deletion] If deleted outside of a battle, gain 1 memory.
//! [Security] (none)
//! Q&A:
//!   Q3439 — deletion by an opponent's EFFECT counts as "deleted outside of a battle" (an effect
//!     deletion is not a battle deletion). Gate on `Event::Deleted.cause != Cause::Battle` (so
//!     `Effect` and `DpZero` rule deletions both qualify).
//!
//! - inherited `[On Deletion]` (`ActiveAt::Inherited`, `When::OnDeletion` self-trigger): if the
//!   host stack was deleted by anything other than a battle, gain 1 memory.

use crate::cards::prelude::*;

fn on_deletion_gain_memory(ctx: &Ctx) -> RunResult {
    let Some(Deletion { owner, cause, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if *owner != ctx.controller {
        return Ok(Outcome::Nothing); // self-trigger guard
    }
    if *cause == Cause::Battle {
        return Ok(Outcome::Nothing); // "outside of a battle" only
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-004",
    name: "ピナモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BIRD],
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
            "[On Deletion] If deleted outside of a battle, gain 1 memory.",
            "【消滅時】このデジモンがバトル以外で消滅していたなら、メモリー+1。",
            "【消滅時】若此數碼寶貝因對戰之外的原因消滅時，記憶體+1。",
            "【消灭时】若此数码宝贝被战斗以外的方式消灭，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carrymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [On Play] deletes 1 of the opponent's Digimon (an EFFECT deletion).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                    Some(iid) => Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(iid),
                    }])),
                    None => Ok(crate::OutcomeData::Nothing),
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_memory_on_effect_deletion() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn; p0 plays a deleter that kills p1's Pinamon carrier
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        // Start at 0 so the p1 gain reads as exactly +1 from p1's perspective (memory is
        // p0-signed & global: p1 gaining 1 moves the marker toward p1, i.e. -1 internally).
        g.memory = 0;
        // Pinamon (egg) under CARRIER on p1's field — the effect-deletion victim.
        g.players[1].battle.push(inst(1, &["EX4-004", "T-CARRY"]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the carrier was effect-deleted"
        );
        // p1 gains 1 memory → the p0-signed marker moves 1 toward p1's side.
        assert_eq!(
            crate::memory_from(c, 1),
            1,
            "p1 gained 1 memory from the [On Deletion]"
        );
    }
}
