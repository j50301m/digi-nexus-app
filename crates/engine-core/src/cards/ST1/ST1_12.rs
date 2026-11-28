//! ST1-12 Tai Kamiya（八神太一） — Red Tamer, play cost 2.
//! Effect: [Your Turn] All of your Digimon get +1000 DP.
//! Security: [Security] Play this card without paying its memory cost.
//! Inherited: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST1-12",
    name: "八神太一",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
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
    persistent: &[Persistent {
        // [Your Turn] All of your Digimon get +1000 DP.
        active_at: ActiveAt::Top,
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smolmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn tamer_boosts_all_your_digimon_on_your_turn() {
        // With Tai in play, p0's 3000 Digimon reads as 4000 on p0's turn → it WINS a
        // battle vs a 3500 suspended attacker (without the +1000 it would lose).
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Set up: p0's SMALL (3000) attacks p1's suspended SMALL (3000). Without a
        // boost that ties (both deleted §14-2-1); with Tai (+1000 on p0's SMALL) the
        // attacker is 4000 → only the defender dies.
        g.players[0].battle.push(on_field(1, "T-SML")); // attacker, 3000 → 4000 w/ Tai
        g.players[0]
            .battle
            .push(Instance::new(9, vec!["ST1-12".into()]));
        g.players[1].battle.push({
            let mut i = on_field(2, "T-SML"); // defender, 3000
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        assert_eq!(e.committed().players[1].battle.len(), 0); // defender deleted
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 1)); // attacker survives (4000 > 3000)
    }

    #[test]
    fn no_boost_on_opponents_turn() {
        // [Your Turn] only: on p1's turn, Tai gives p0 nothing → p0's 3000 ties the
        // 3000 attacker and both are deleted.
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[1].battle.push(on_field(1, "T-SML")); // p1 attacker, 3000
        g.players[0]
            .battle
            .push(Instance::new(9, vec!["ST1-12".into()]));
        g.players[0].battle.push({
            let mut i = on_field(2, "T-SML"); // p0 defender, 3000 (no boost on p1's turn)
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
            &[],
        );
        // §14-2-1 tie ⇒ both 3000 Digimon deleted (Tai gave p0 no boost on p1's turn).
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 1));
    }

    #[test]
    fn security_plays_tai_for_free_onto_defenders_field() {
        // A4: p0's Digimon attacks the player; the revealed [Security] Tai plays itself
        // onto p1's field as a Tamer (free), and is NOT trashed.
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-SML")); // a Red 3000 attacker
        g.players[1].security = vec!["ST1-12".into()]; // Tai in security
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(e.committed().players[1].security.is_empty()); // checked
        assert!(e.committed().players[1].trash.is_empty()); // NOT trashed (A4 played it)
        assert_eq!(e.committed().players[1].battle.len(), 1); // Tai placed as a Tamer
        assert_eq!(
            e.committed().players[1].battle[0].stack(),
            vec!["ST1-12".to_string()]
        );
    }
}
