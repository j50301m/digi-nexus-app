//! [Diaboromon]（ディアボロモン） Token — created by EX6-036 Keramon / EX6-039 Kurisarimon (inherited [On Deletion])
//! and EX6-043 Diaboromon ([Start of Your Main Phase]/[When Digivolving]):
//!   "… you may play 1 [Diaboromon] Token without paying the cost.
//!    (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)"
//! Digimon / White / Lv.6 / Mega / Unknown attribute / [Unidentified] / DP 3000 / play cost 14.
//! No effects.
//!
//! W2 §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the
//! field, and can't be a deck/digivolution/link card. Created on the field by `Op::CreateToken`
//! (registry key "EX6-DiaboromonToken"); it is NOT a deck-legal card. The name is load-bearing:
//! EX6-043 Diaboromon's "[All Turns] All of your other Digimon with [Diaboromon] in their names gain
//! ＜Jamming＞ and ＜Blocker＞" board grant reads it.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX6-DiaboromonToken",
    name: "ディアボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(14),
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    token: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_static_shape() {
        assert!(CARD.token, "is a token (§4-21)");
        assert_eq!(
            CARD.name, "ディアボロモン",
            "named [Diaboromon] — the name is load-bearing"
        );
        assert_eq!(CARD.colors, [Color::White]);
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.dp, 3000);
        assert_eq!(CARD.play_cost, 14);
        assert_eq!(CARD.form.as_trait(), ["究極体"]);
        assert!(test_base_traits(&CARD).any(|t| t == "種族不明"));
        assert!(CARD.effects.is_empty() && CARD.persistent.is_empty());
    }

    #[test]
    fn token_registry_lookup() {
        let reg = Registry::new(vec![&CARD]);
        assert!(reg.get("EX6-DiaboromonToken").is_some());
    }
}
