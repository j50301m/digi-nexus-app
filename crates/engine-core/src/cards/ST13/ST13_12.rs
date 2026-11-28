//! ST13-12 Knightmon（ナイトモン） — Black/Red Digimon, Lv.5, DP 7000, play cost 5, Ultimate, [Warrior], Data.
//! Digivolve: cost 3 from a Lv.4 Black OR Red.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla. The data's single `colors:[black,red]` digivolve line is encoded as two alternative
//! `DigivolveReq` lines (a Black line + a Red line), the established convention (see ST10_03).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST13-12",
    name: "ナイトモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
            colors: &[Color::Red],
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
        },
    ],
    traits: &[crate::TypeTrait::WARRIOR],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.number, "ST13-12");
        assert_eq!(CARD.colors, &[Color::Black, Color::Red]);
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.dp, 7000);
        assert_eq!(CARD.play_cost, 5);
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
