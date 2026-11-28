//! BT11-006 Tsunomon（ツノモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an effect trashes a card in your hand, this Digimon
//!            gets +1000 DP for the turn.
//! Security: (none)
//!
//! Q2047: this fires even when an OPPONENT's effect trashes a card in YOUR hand — the trigger is
//! "an effect trashes a card in YOUR hand", regardless of whose effect, so this gates ONLY on
//! `event.player == controller` (the hand owner), NOT on the trashing side. (Contrast BT6-006, which
//! reads "when YOU trash … using one of YOUR effects".)
//! Q2048: a card returned/then-trashed by a "trash instead of digivolving" choice (BT7-112) still
//! routes through the hand→trash-by-effect choke, so the box fires there too — no extra code.
//!
//! References: §15-5-2.

use crate::cards::prelude::*;

fn on_hand_trashed_buff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "a card in YOUR hand" — gate on the hand owner only (Q2047: an opponent's effect counts too).
    if player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 1000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-006",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an effect trashes a card in your hand, this Digimon gets +1000 DP for the turn.",
            "【自分のターン】[ターンに1回]効果で自分の手札を破棄したとき、このターンの間、このデジモンをDP＋1000。",
            "【我方回合】［每回合1次］因效果而廢除我方的手牌時，在這個回合，此數碼寶貝的DP值+1000。",
            "【我方的回合】[每回合1次]当我方的手牌因效果而被丢弃时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_hand_trashed_buff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    /// A purple Lv.3 top over Tsunomon (inherited box live). Its [Main] trashes 1 hand card of its
    /// controller — the §15-5-2 hand-trash-by-effect that fires the +1000 DP.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: an effect trashing a card in your hand grants the carrier +1000 DP for the turn.
    #[test]
    fn plus_1000_dp_on_hand_trashed_by_effect() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Topmon (2000 DP) over a buried Tsunomon (inherited box live).
        g.players[0].battle.push(inst(1, &["BT11-006", "T-TOP"]));
        g.players[0].hand = vec!["T-FILL".into()]; // the card the [Main] trashes
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            2000,
            "base DP before the trigger"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "hand card was trashed by the effect"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000,
            "carrier gained +1000 DP for the turn"
        );
    }
}
