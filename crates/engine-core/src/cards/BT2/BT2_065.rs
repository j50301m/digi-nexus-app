//! BT2-065 WarGreymon（ウォーグレイモン） — Black Digimon, Lv.6, DP 11000, cost 12, [Dragonkin].
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//! Inherited: (none)
//! Security: (none)
//!
//! Two printed keywords — both are `Property` icons the engine already enforces (＜Blocker＞
//! §16-5 / ＜Reboot＞ §16-11). Declared via `properties`, no per-card run needed.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-065",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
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
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::Blocker, Property::Reboot],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_printed_blocker_and_reboot() {
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert_eq!(CARD.dp, 11000);
        assert_eq!(CARD.digivolve[0].cost, 3);
    }
}
