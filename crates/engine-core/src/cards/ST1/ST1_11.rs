//! ST1-11 WarGreymon（ウォーグレイモン） — Red Digimon, Lv.6, DP 12000, play cost 12, [Dragonkin].
//! Digivolve: cost 4 from Lv.5 Red.
//! Effect: [Your Turn] For every 2 digivolution cards this Digimon has, it gains
//!         <Security Attack +1>.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-11",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    // §8-1-2-1: digivolve from a Lv.5 Red Digimon for cost 4.
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DRAGONKIN],
    persistent: &[Persistent {
        // [Your Turn] For every 2 digivolution cards, gain <Security Attack +1>.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.digivolution_count(pctx.self_iid.as_ref()?)
                    .pairs()
                    .nonzero()
            },
            grants: &[CountedModifier::SecurityAttack(1)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A non-Digimon security card so revealing never starts a Security-Digimon battle.
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn scaled_security_attack_checks_extra_cards() {
        // 4 digivolution cards ⇒ <Security A. +2> ⇒ checks 3 security cards (1 + 2).
        let reg = Registry::new(vec![&CARD, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(
            1,
            &["ST1-11", "ST1-11", "ST1-11", "ST1-11", "ST1-11"],
        ));
        g.players[1].security = vec![
            "T-OPT".into(),
            "T-OPT".into(),
            "T-OPT".into(),
            "T-OPT".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 1); // 3 of 4 checked
        assert_eq!(e.committed().players[1].trash.len(), 3);
    }

    // A Lv.5 Red base to digivolve WarGreymon (Lv.6 Red, cost 4) from.
    static RED_LV5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolves_from_red_lv5_for_cost_four() {
        // §8-1: ST1-11 (Lv.6 Red, cost 4) digivolves from a Lv.5 Red base — cost 4 paid
        // (−4 from p0's view), card stacks on top.
        let reg = Registry::new(vec![&CARD, &RED_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-R5"]));
        g.players[0].hand.push("ST1-11".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, -4); // cost 4 paid
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-R5", "ST1-11"]);
    }

    #[test]
    fn one_digivolution_card_no_bonus() {
        // 1 digivolution card ⇒ floor(1/2) = 0 ⇒ no bonus ⇒ checks just 1 security.
        let reg = Registry::new(vec![&CARD, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST1-11", "ST1-11"])); // top + 1 below
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].security.len(), 1); // only 1 checked
    }
}
