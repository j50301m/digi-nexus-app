//! BT12-058 Zenimon（ゼニモン） — Black Digimon, Lv.3, DP 3000, play cost 2, Rookie, Vaccine, [Mutant].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect] [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/＜Save＞ in text
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve lines: the printed Black Lv.2 cost-0 PLUS the `[Special Digivolution Condition]`
//!   "[Digivolve] 0 from a Lv.2 with ＜Save＞ in its text" (N1 — `level: Some(2), prints_save: true`).
//! - `prints_save: true` — §4-23-1: the ≪セーブ≫ icon is printed on this card's own face (here on a
//!   requirement line), and §4-23-3 does not ask it to be usable. It does NOT give the card the
//!   ＜Save＞ ability — only the text.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT12-058",
    name: "ゼニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(2),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from a Lv.2 w/＜Save＞ in text.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MUTANT],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_save_on_its_own_requirement_line() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert_eq!(CARD.digivolve.len(), 2);
        assert_eq!(CARD.digivolve[1].level, Some(2));
        assert!(CARD.digivolve[1].prints_save);
        assert_eq!(CARD.digivolve[1].cost, 0);
    }

    // A Lv.2 ＜Save＞-printing source (any colour) satisfies the special line.
    #[test]
    fn save_lv2_source_satisfies_special_line() {
        static SAVE_LV2: CardDef = CardDef {
            number: "T-S2",
            name: "Save2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green], // a DIFFERENT colour — the special line is colour-agnostic
            level: CardNumber::new(2),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            prints_save: true,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SAVE_LV2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["T-S2".into()]));
        g.players[0].hand = vec!["BT12-058".into()];
        let r = crate::sim::Reader::new(&g, &reg);
        assert!(
            r.can_digivolve(0, 0, 1),
            "a Lv.2 ＜Save＞-text source satisfies the special line"
        );
    }
}
