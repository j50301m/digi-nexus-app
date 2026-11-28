//! BT9-002 Puyoyomon（プヨヨモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When an effect adds a card to your hand, this Digimon gets
//!            +1000 DP for the turn.
//! Security: (none)
//!
//! References: Q1794, Q1795.

use crate::cards::prelude::*;

fn card_added_buff(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the carrier-controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "added to YOUR hand"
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
    number: "BT9-002",
    name: "プヨヨモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an effect adds a card to your hand, this Digimon gets +1000 DP for the turn.",
            "【自分のターン】[ターンに1回]効果で自分の手札が増えたとき、このターンの間、このデジモンをDP+1000。",
            "【我方回合】［每回合1次］以效果增加我方的手牌時，在這個回合，此數碼寶貝的DP值+1000。",
            "【我方的回合】[每回合1次]当我方的手牌因效果而增加时，本回合中，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::CardAddedToHand,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| card_added_buff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue Lv.3 carrier so Puyoyomon's inherited box is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] does an EFFECT draw — the M10 producer.
    static DRAWER: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [Your Turn]: an effect adds a card to hand → the carrier gets +1000 DP for the turn.
    #[test]
    fn inherited_buff_on_effect_hand_add() {
        let reg = Registry::new(vec![&CARD, &TOP, &DRAWER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // The carrier (Puyoyomon under a Lv.3 top) plus a separate Drawmon to fire the effect-draw.
        g.players[0].battle.push(inst(1, &["BT9-002", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-DRAW"]));
        g.players[0].deck = vec!["T-TOP".into()]; // a card to draw
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no buff before the hand-add"
        );
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 2 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            3000 + 1000,
            "+1000 for the turn after the hand-add"
        );
    }
}
