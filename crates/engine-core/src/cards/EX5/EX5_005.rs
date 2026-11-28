//! EX5-005 Tokomon（トコモン） — Digi-Egg / Black / Lv.2 / In-Training / [Lesser].
//! Digivolve: (none)
//! [Effect] (none)
//! [Inherited] [On Deletion] If it's your opponent's turn, ＜Draw 1＞.
//! [Security] (none)
//!
//! - Inherited-only Digi-Egg. `When::OnDeletion` self-trigger, live while Tokomon is a digivolution
//!   card under the deleted carrier ("this Digimon" = the carrier). Guard `owner == controller` (only
//!   the carrier's OWN deletion, the standard `[On Deletion]` self-trigger guard, mirroring
//!   BT12-006), then gate on the opponent's turn (`game.turn() != controller`) → ＜Draw 1＞. Fires from
//!   the captured pre-deletion event, so no field read of the (now-gone) instance is needed.

use crate::cards::prelude::*;

fn on_deletion_draw_if_opp_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your opponent's turn"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-005",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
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
            "[On Deletion] If it's your opponent's turn, ＜Draw 1＞.",
            "【消滅時】相手のターンなら、≪1ドロー≫。",
            "【消滅時】若是對方回合，《1抽》。",
            "【消灭时】若是对方的回合，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_draw_if_opp_turn(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Main] deleter that deletes iid 1 (used by whichever player activates it).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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

    // On the OPPONENT's turn, the carrier (with Tokomon buried) is deleted → ＜Draw 1＞.
    #[test]
    fn opponent_turn_deletion_draws() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — the opponent of p0 (Tokomon's owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-005", "T-CAR"])); // Tokomon buried, p0 owns it
        g.players[0].deck = vec!["T-CAR".into(), "T-CAR".into()];
        g.players[1].battle.push(inst(3, &["T-DEL"])); // p1 deletes p0's carrier
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "opponent's turn → drew 1 on deletion"
        );
    }

    // On YOUR OWN turn, the same deletion draws nothing (the opponent's-turn gate fails).
    #[test]
    fn own_turn_deletion_no_draw() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // p0's own turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-005", "T-CAR"]));
        g.players[0].deck = vec!["T-CAR".into(), "T-CAR".into()];
        g.players[0].battle.push(inst(3, &["T-DEL"])); // p0 deletes its own carrier on its turn
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            0,
            "your own turn → no draw on deletion"
        );
    }
}
