//! BT6-038 Apemon（ハヌモン） — Yellow Digimon, Lv.4, DP 8000, play cost 6, Champion, [Beastkin], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! A vanilla Champion — no printed/inherited/security effects (a high-DP beatstick).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT6-038",
    name: "ハヌモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Vanilla: registers with the right printed stats and no effects/persistents.
    #[test]
    fn registers_with_expected_stats() {
        let reg = Registry::new(vec![&CARD]);
        let def = reg.get("BT6-038").expect("registered");
        assert_eq!(def.card_type, CardType::Digimon);
        assert_eq!(def.colors, &[Color::Yellow]);
        assert_eq!(def.level, 4);
        assert_eq!(def.dp, 8000);
        assert_eq!(def.play_cost, 6);
        assert!(def.effects.is_empty(), "no effects");
        assert!(def.persistent.is_empty(), "no persistents");
    }

    // It digivolves from a Yellow Lv.3 for cost 2 and sits on the field as an 8000-DP Champion.
    #[test]
    fn digivolves_from_yellow_lv3() {
        static LV3: CardDef = CardDef {
            number: "T-LV3",
            name: "Lv3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-LV3".into()]));
        g.players[0].hand = vec!["BT6-038".into()];
        g.players[0].deck = vec!["T-LV3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 8000);
        assert_eq!(c.memory, 3, "paid the cost-2 digivolve");
    }
}
