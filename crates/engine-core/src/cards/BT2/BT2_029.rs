//! BT2-029 MegaSeadramon（メガシードラモン） — Blue Lv.5 Digimon, DP 8000, play cost 8, Ultimate, [Sea Animal], Data.
//! Digivolve: Lv.4 Blue, cost 3.
//! Effect: [Your Turn] This Digimon can't be blocked by your opponent's Digimon with no
//!         digivolution cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT2-029",
    name: "メガシードラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::AQUATIC],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(
                Restriction::UnblockableByNoDigivolutionCards,
            )],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The bare Blocker (no digivolution cards) can't block MegaSeadramon; only the Blocker WITH a
    // digivolution card is offered.
    #[test]
    fn no_digivolution_blocker_cannot_block() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &EGG, &SEC]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn] active
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT2-029"])); // attacker
        g.players[1].battle.push(inst(20, &["T-BLK"])); // bare Blocker → excluded
        g.players[1].battle.push(inst(21, &["T-EGG", "T-BLK"])); // Blocker w/ a digivolution card
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("block decision").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![21],
                    "only the Blocker with digivolution cards is offered"
                );
            }
            other => panic!("expected the block ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
    }

    /// The Japanese face prints 「水棲型」; the English face mistranslates it as [Sea Animal], so a
    /// requirement line written from the English face missed this card.
    #[test]
    fn a_line_requiring_the_printed_type_accepts_this_card() {
        let line = DigivolveReq {
            traits: &["水棲型"],
            ..DigivolveReq::EMPTY
        };
        assert!(
            line.traits
                .iter()
                .all(|t| crate::TraitRef::test_exact(t).matches(&crate::LiveCard::loose(&CARD)))
        );
        assert!(!crate::TraitRef::test_exact("Sea Animal").matches(&crate::LiveCard::loose(&CARD)));
    }
}
