//! ST16-06 Bakemon（バケモン） — Purple Digimon, Lv.4, DP 5000, play cost 4, Champion, [Ghost], Virus.
//! Digivolve: cost 2 from a Lv.3 Purple.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the attack to target it instead.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed ＜Blocker＞ (§16-5) — the keyword icon lives on the TOP card, so it is a `Property`,
//! not an `Effect`. The engine reads it via `has_keyword`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST16-06",
    name: "バケモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::GHOST],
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
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST16-06"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
