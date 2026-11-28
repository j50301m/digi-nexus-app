//! ST3-03 Tapirmon（バクモン） — Yellow Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Holy Beast].
//! Digivolve: cost 0 from a Lv.2 Yellow.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST3-03",
    name: "バクモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YEGG: CardDef = CardDef {
        number: "T-YEGG",
        name: "Yeggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static REGG: CardDef = CardDef {
        number: "T-REGG",
        name: "Reggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_yellow_lv2_for_cost_zero() {
        let reg = Registry::new(vec![&CARD, &YEGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-YEGG"));
        g.players[0].hand = vec!["ST3-03".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-YEGG", "ST3-03"]
        );
    }

    #[test]
    fn rejects_non_yellow_lv2_base() {
        // color requirement: a Red Lv.2 base does NOT satisfy the Yellow digivolve line →
        // illegal, a no-op: Tapirmon is NOT consumed (stays in hand). (The bare DigiEgg
        // base, with no DP in the battle area, is a §17-1-3-2-1 rule-check trash target —
        // orthogonal to the rejected digivolve, so we assert the no-op via the hand.)
        let reg = Registry::new(vec![&CARD, &REGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-REGG"));
        g.players[0].hand = vec!["ST3-03".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle // illegal digivolve ⇒ no-op
        );
        assert_eq!(e.committed().players[0].hand, vec!["ST3-03".to_string()]); // not consumed
    }
}
