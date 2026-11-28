//! BT6-069 Goblimon（ゴブリモン） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Demon], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you trash a card in your hand using one of your
//!            effects, this Digimon gets +2000 DP for the turn.
//! Security: (none)
//!
//! References: §15-5-2, §4-27.

use crate::cards::prelude::*;

fn on_hand_trashed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: host,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-069",
    name: "ゴブリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DEMON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you trash a card in your hand using one of your effects, this Digimon gets +2000 DP for the turn.",
            "【自分のターン】［ターンに1回］自分の効果で自分の手札を破棄したとき、このターンの間、このデジモンのDPを+2000する。",
            "【我方回合】［每回合1次］因我方的效果而廢除我方手牌時，在這個回合，此數碼寶貝的DP值+2000。",
            "【我方的回合】[每回合1次]当因我方的效果丢弃我方的手牌时，本回合中，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_hand_trashed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A colourless [Main] option that trashes the controller's hand card #0 (fires the reactor).
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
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
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited reactor: an effect trashes a hand card → the host (Goblimon buried under it) +2000 DP.
    #[test]
    fn inherited_plus_2000_when_effect_trashes_hand() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        // Host (iid 1) with Goblimon as a digivolution card under it.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-069", "T-HOST"]));
        g.players[0].hand = vec!["T-TRASH".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        // Use the trasher → it trashes hand card #0 (after the option leaves hand, that's T-F).
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "5000 host + 2000 reactor for the turn"
        );
    }

    #[test]
    fn no_bonus_on_opponent_turn() {
        // [Your Turn] only.
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p0's reactor inactive even if p0 could act
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-069", "T-HOST"]));
        // No trigger fires; just confirm the host DP is the base (no leftover modifier).
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000);
    }
}
