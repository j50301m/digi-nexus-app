//! ST10-03 Lopmon（ロップモン） — Yellow Digimon, Lv.3, DP 4000, play cost 3, Rookie, [Beast], Data.
//! Digivolve: cost 0 from a Lv.2 Yellow OR Purple.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla. The data's single `colors:[yellow,purple]` digivolve line is encoded as two
//! alternative `DigivolveReq` lines (a Yellow line + a Purple line) — the established
//! convention, see ST9_05.rs (`colors:[blue,green]` → Blue line + Green line).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST10-03",
    name: "ロップモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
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
        },
    ],
    traits: &[crate::TypeTrait::BEAST],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.number, "ST10-03");
        assert_eq!(CARD.name, "ロップモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 4000);
        assert_eq!(CARD.play_cost, 3);
        // Vanilla: no printed/inherited effects and no persistent grants.
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
