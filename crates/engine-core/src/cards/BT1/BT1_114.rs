//! BT1-114 MetalGreymon（メタルグレイモン） — Red Lv.5 Digimon, DP 9000, play cost 8, Ultimate, [Cyborg], Virus.
//! Digivolve: cost 3 from a Lv.4 Red.
//! Effect: <Security Attack +2> (This Digimon checks 2 additional security cards.)
//!         [When Attacking] Lose 5 memory.
//! Inherited: [Your Turn] This Digimon gets +3000 DP.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-114",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::SecurityAttack(2)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Lose 5 memory.",
            "【アタック時】メモリーを-5する。",
            "【攻擊時】記憶體-5。",
            "【攻击时】内存值-5。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: -5,
                }]))
            },
        },
    )],
    persistent: &[Persistent {
        // Inherited [Your Turn] +3000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 red top so BT1-114 can sit under it as an inherited card (the +3000 source).
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_attacking_loses_5_memory() {
        // MetalGreymon (top) attacks the player; [When Attacking] lose 5 memory.
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3; // p0's POV
        g.players[0].battle.push(stack_of(1, &["BT1-114"]));
        g.players[1].security = vec!["BT1-114".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, -2); // 3 - 5
    }

    #[test]
    fn inherited_your_turn_plus_3000() {
        // BT1-114 as an inherited card under a Lv.6 top, on the controller's turn → +3000.
        let reg = Registry::new(vec![&CARD, &BASE4, &TOP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-B4", "BT1-114", "T-TOP6"]));
        let e = Engine::new(g, &reg);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 8000); // 5000 + 3000
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 3000);
    }
}
