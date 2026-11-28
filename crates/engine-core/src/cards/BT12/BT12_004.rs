//! BT12-004 TorikaraBallmon（とりからボールモン） — Green Digi-Egg, Lv.2, In-Training, [Food].
//! [Effect] (none)
//! [Inherited] [Your Turn][Once Per Turn] When you play a green Digimon, this Digimon gets +2000 DP
//!             for the turn.
//! [Security] (none)

use crate::cards::prelude::*;

fn on_green_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "When YOU play …"
        }
        // The just-played Digimon must be green (effective colour).
        let played_green = ctx
            .game
            .effective_colors(ctx.registry, iid)
            .contains(&Color::Green);
        if !played_green {
            return false;
        }
        true
    })
}

fn on_green_played(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-004",
    name: "とりからボールモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FOOD],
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
            "[Your Turn][Once Per Turn] When you play a green Digimon, this Digimon gets +2000 DP for the turn.",
            "【自分のターン】[ターンに1回]緑の自分のデジモンが登場したとき、このターンの間、このデジモンをDP+2000。",
            "【我方回合】［每回合1次］我方綠色數碼寶貝登場時，在這個回合，此數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当我方的绿色数码宝贝登场时，本回合中，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_green_played_trigger)),
            run: |ctx| on_green_played(ctx),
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
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Playing a green Digimon → the carrier (over TorikaraBallmon) gets +2000 DP.
    #[test]
    fn playing_green_buffs_the_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GREEN3, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-004", "T-CAR"])); // carrier, egg buried
        g.players[0].hand = vec!["T-G3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            7000,
            "5000 + 2000 (green played)"
        );
    }

    // Playing a non-green Digimon → no buff.
    #[test]
    fn playing_non_green_no_buff() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-004", "T-CAR"]));
        g.players[0].hand = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 5000, "no buff");
    }
}
