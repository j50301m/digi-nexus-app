//! ST10-10 Wizardmon（ウィザーモン） — Purple/Yellow Digimon, Lv.4, DP 6000, play cost 5, Champion, [Wizard],
//! Data.
//! Digivolve: cost 2 from a Lv.3 Purple OR Yellow.
//! Effect: (none)
//! Inherited: (none)
//! Security: (none)
//!
//! Vanilla. The data's single `colors:[purple,yellow]` digivolve line is encoded as two
//! alternative `DigivolveReq` lines (a Purple line + a Yellow line) — the established
//! convention, see ST9_05.rs (`colors:[blue,green]` → Blue line + Green line).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST10-10",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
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
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats() {
        assert_eq!(CARD.number, "ST10-10");
        assert_eq!(CARD.name, "ウィザーモン");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Purple, Color::Yellow]);
        assert_eq!(CARD.level, 4);
        assert_eq!(CARD.dp, 6000);
        assert_eq!(CARD.play_cost, 5);
        // Vanilla: no printed/inherited effects and no persistent grants.
        assert!(CARD.effects.is_empty());
        assert!(CARD.persistent.is_empty());
    }
}
