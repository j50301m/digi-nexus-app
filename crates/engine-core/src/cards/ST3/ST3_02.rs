//! ST3-02 Salamon（プロットモン） — Yellow Digimon, Lv.3, DP 3000, play cost 2, Rookie, [Mammal].
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST3-02",
    name: "プロットモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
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
    traits: &[crate::TypeTrait::MAMMAL],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The printed Digivolve Cost circle is YELLOW (`.../cardlist/card/ST3-02.png`), so the source
    // must be yellow — this fixture used to be RED, back when the card file said "any colour".
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn digivolves_from_a_yellow_lv2_for_cost_zero() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-EGG"));
        g.players[0].hand = vec!["ST3-02".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 0); // cost 0
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-EGG", "ST3-02"]
        );
    }
}
