//! BT2-062 Infermon（インフェルモン） — Black Digimon, Lv.5, DP 6000, cost 7, [Unidentified].
//! Effect: [Your Turn] When this Digimon digivolves into a [Diaboromon] in your hand, reduce the
//!         memory cost of the digivolution by 1.
//! Inherited: (none)
//! Security: (none)
//!
//! The cost cut is a `digivolve_cost_mods` entry (a discount on the SOURCE's top card, applied
//! inside `Sim::digivolve_costs`), NOT an effect — exactly like ST10-04 Gatomon. `applies` is a
//! predicate on the TARGET hand card: it must have [Diaboromon] in its name.

use crate::card_query::catalog::bt2_062 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-062",
    name: "インフェルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    colors: &[Color::Black],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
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
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |hand_def| query::PRINTED_1.matches(&hand_def),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Diaboromon] Lv.6 hand card to digivolve INTO (printed digivolve: 4 from a Lv.5 Black).
    static DIABLO: CardDef = CardDef {
        number: "T-DIABLO",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::UNIDENTIFIED],
        ..CardDef::EMPTY
    };
    // A non-[Diaboromon] Lv.6 hand card (same printed line) → no discount.
    static OTHER6: CardDef = CardDef {
        number: "T-O6",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 black base to put Infermon on.
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_into_diaboromon_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &DIABLO, &OTHER6, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom; assert the delta
        g.players[0].battle.push(stack_of(1, &["T-LV4", "BT2-062"])); // Infermon on top
        g.players[0].hand = vec!["T-DIABLO".into()];
        g.players[0].deck = vec!["T-O6".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle // single qualifying line ⇒ forced
        );
        assert_eq!(e.committed().memory, 7); // cost 4 − 1 = 3 (10 → 7)
    }

    #[test]
    fn cost_mod_does_not_apply_to_non_diaboromon() {
        let reg = Registry::new(vec![&CARD, &DIABLO, &OTHER6, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-LV4", "BT2-062"]));
        g.players[0].hand = vec!["T-O6".into()];
        g.players[0].deck = vec!["T-DIABLO".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 6); // full cost 4 (10 → 6), no discount
    }
}
