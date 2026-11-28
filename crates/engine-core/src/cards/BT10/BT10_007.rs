//! BT10-007 Dondokomon（ドンドコモン） — Red Digimon, Lv.3, DP 4000, play cost 3, Rookie,
//! [Musical Instrument]/[Xros Heart], Vaccine.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from Lv.2 w/[Xros Heart] in traits
//! Inherited: (none)
//! Security: (none)
//!
//! Two digivolve lines: the printed Red Lv.2 cost 0 (DB) PLUS the special trait-scoped line
//! "[Digivolve] 0 from Lv.2 w/[Xros Heart] in traits" (`level: 2`, `traits: ["クロスハート"]`,
//! no colour requirement, cost 0). No top/inherited/security boxes.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-007",
    name: "ドンドコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition]: from a Lv.2 with [Xros Heart] in traits, cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MUSICAL_INSTRUMENT,
        crate::TypeTrait::XROS_HEART,
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A non-red Lv.2 with [Xros Heart] (e.g. a yellow Pickmons-like egg) → satisfies the special line.
    static XH_EGG: CardDef = CardDef {
        number: "T-XHE",
        name: "XHeggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The special line lets Dondokomon digivolve from a NON-red Lv.2 [Xros Heart] source for cost 0.
    #[test]
    fn special_line_allows_xros_heart_lv2_any_color() {
        let reg = Registry::new(vec![&CARD, &XH_EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-XHE"]));
        g.players[0].hand = vec!["BT10-007".into()];
        g.players[0].deck = vec!["T-XHE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT10-007"),
            "digivolved from a yellow Lv.2 [Xros Heart] source via the special line"
        );
    }
}
