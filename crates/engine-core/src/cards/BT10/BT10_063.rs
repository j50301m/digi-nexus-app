//! BT10-063 Hi-VisionMonitamon（ハイビジョンモニタモン） — Black Digimon, Lv.4, DP 7000, play cost 6, Champion,
//! [LCD]/[Twilight]/[Xros Heart], Data.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: (only a Special Play Condition)
//! Special Play Condition: DigiXros -2: [Monitamon] × [Monitamon] × [Monitamon].
//! Inherited: (none)
//! Security: (none)
//!
//! - digixros (W5): DigiXros -2 over THREE [Monitamon] name slots (each max 1) — the W5 slot-saturating
//!   matcher requires three distinct [Monitamon] materials; -2 per placed card. (Three max-1 slots,
//!   NOT one max-3 slot: each placed material must map to a DISTINCT slot, so three copies are
//!   required to fill all three, matching "[Monitamon] × [Monitamon] × [Monitamon]".)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT10-063",
    name: "ハイビジョンモニタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::LCD,
        crate::TypeTrait::TWILIGHT,
        crate::TypeTrait::XROS_HEART,
    ],
    // DigiXros -2: [Monitamon] × [Monitamon] × [Monitamon] — three name slots, each max 1.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["モニタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["モニタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["モニタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MONITAMON: CardDef = CardDef {
        number: "T-MON",
        name: "モニタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // DigiXros -2 over 3 [Monitamon]: 3 materials placed → base cost 6 − 2×3 = 0.
    #[test]
    fn digixros_three_monitamon_reduces_cost_to_zero() {
        let reg = Registry::new(vec![&CARD, &MONITAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT10-063".into()];
        g.players[0].battle = vec![
            inst(1, &["T-MON"]),
            inst(2, &["T-MON"]),
            inst(3, &["T-MON"]),
        ];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
                crate::XrosMaterialData::Battle(3),
            ],
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::OrderCards { .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![2, 1, 0])),
            StepResult::Idle
        );
        let c = e.committed();
        let hv = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-063"))
            .expect("Hi-VisionMonitamon on the field");
        assert_eq!(
            hv.stack().len(),
            4,
            "3 materials placed under the DigiXros card"
        );
        assert_eq!(before - c.memory, 0, "DigiXros -2 ×3: 6 − 6 = 0 paid");
    }

    #[test]
    fn three_name_slots() {
        assert_eq!(CARD.digixros[0].materials.len(), 3);
        assert!(
            CARD.digixros[0]
                .materials
                .iter()
                .all(|m| matches!(m.name, NameRequirement::Exact(["モニタモン"])) && m.max == 1)
        );
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
    }
}
