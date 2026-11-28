//! BT7-089 J.P. Shibayama（柴山純平） — Green Tamer, play cost 3.
//! Effect: [Security] Play this card without paying its memory cost.
//!         [Your Turn] When this Tamer digivolves into a green Digimon, reduce the memory cost of the
//!           digivolution by 1.
//! Inherited: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives
//!            the battle, it performs any security checks it normally would.)
//! Security: [Security] Play this card without paying its memory cost.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT7-089",
    name: "柴山純平",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-play",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] Play this card without paying its memory cost.",
            "【セキュリティ】このカードをコストを支払わずに登場させる。",
            "【安全區】不需耗費消耗值即可登場。",
            "【安防】不支付费用登场此卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
        },
    )],
    // [Your Turn] when this Tamer digivolves into a green Digimon, reduce the cost by 1.
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Tamer,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 1,
        applies: |d| d.printed_colors().contains(&Color::Green),
    }],
    // Inherited ＜Piercing＞ (a keyword grant — printed icons are top-only).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Hybrid] green Digimon that can digivolve onto a green Tamer (treating it as Lv.3), for a
    // printed-line cost of 4 — so the discount brings it to 3.
    static SPIRIT: CardDef = CardDef {
        number: "T-SPIRIT",
        name: "グロットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        attribute: Attribute::Unknown,
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        traits: &[],
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 3,
            },
            color: Some(Color::Green),

            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A non-green [Hybrid] that can also spirit-evolve onto a green Tamer — the discount must NOT
    // apply to it (the target is not green).
    static SPIRIT_BLUE: CardDef = CardDef {
        number: "T-SPIRITB",
        name: "Ranamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Unknown,
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        traits: &[],
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 3,
            },
            color: Some(Color::Green),

            cost: SpiritCost::Memory(4),
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A green Digimon to carry J.P. buried under it (for the inherited ＜Piercing＞ test).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: spirit-evolving a GREEN Digimon onto J.P. costs 1 less (printed 4 → 3 paid).
    #[test]
    fn green_spirit_evolution_costs_one_less() {
        let reg = Registry::new(vec![&CARD, &SPIRIT, &FILL]);
        let mut g = Game::new();
        g.turn = 0; // your turn → the discount is live
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT7-089"])); // J.P. as a battle-area Tamer (the source)
        g.players[0].hand = vec!["T-SPIRIT".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 5, "8 − (4 − 1 discount) = 5 (cost 3 paid)");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-SPIRIT"),
            "digivolved onto J.P."
        );
    }

    // The discount only applies to a GREEN target: spirit-evolving a BLUE Digimon onto J.P. pays
    // the full cost (printed 4, no discount).
    #[test]
    fn non_green_target_no_discount() {
        let reg = Registry::new(vec![&CARD, &SPIRIT_BLUE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT7-089"]));
        g.players[0].hand = vec!["T-SPIRITB".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            4,
            "8 − 4 = 4 (no discount on a non-green target)"
        );
    }

    // [Security]: the revealed J.P. plays itself onto its OWNER's field as a Tamer, for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks, so p0's security is checked
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-CAR"]));
        g.players[0].security = vec!["BT7-089".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT7-089".to_string()]),
            "J.P. entered p0's field as a Tamer"
        );
        assert!(c.players[0].security.is_empty());
        assert!(!c.players[0].trash.iter().any(|x| x == "BT7-089"));
        assert_eq!(c.memory, -3, "played without paying its memory cost");
    }

    // Inherited ＜Piercing＞: a Digimon with J.P. buried under it gains ＜Piercing＞.
    #[test]
    fn inherited_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT7-089", "T-CAR"])); // CARRIER over J.P.
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the carrier gains ＜Piercing＞ from the buried J.P."
        );
    }
}
