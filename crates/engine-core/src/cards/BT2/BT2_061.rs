//! BT2-061 Andromon（アンドロモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Cyborg], Vaccine.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to
//!         force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Blocker＞ is a printed `Property::Blocker` icon (§12-1) — the whole card; no `effects`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-061",
    name: "アンドロモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Blocker],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn blocker_is_a_printed_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["BT2-061"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
