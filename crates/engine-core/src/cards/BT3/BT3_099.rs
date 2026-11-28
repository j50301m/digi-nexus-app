//! BT3-099 We Have to Stop Fighting!（争いはやめましょう） — Blue Option, play cost 2.
//! Effect: [Main] Neither player's Digimon can be deleted in battle for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to your hand.
//!
//! - `[Main]` (NEW-8): set the turn-level `Game::no_battle_deletion_this_turn` flag via
//!   `Op::SetNoBattleDeletionThisTurn`. The flag gates the single `Sim::delete` choke for a
//!   `Cause::Battle` deletion (§14 battle / §13-1-8-3 security battle), so NEITHER player's Digimon
//!   is deleted in battle for the turn — including Digimon that enter play LATER this turn (a turn
//!   rule flag, not a per-instance snapshot). Resets at the turn handover. A ＜Retaliation＞ cross-
//!   delete is `Cause::Effect`, but it fires only after a battle deletion succeeds, so blocking the
//!   battle deletion also blocks its retaliation.
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT3-099",
    name: "争いはやめましょう",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to your hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Neither player's Digimon can be deleted in battle for the turn.",
                "【メイン】このターンの間、お互いのデジモンはバトルで消滅しない。",
                "【主要】此回合內，雙方的數碼寶貝不會因對戰消滅。",
                "【主要】本回合中，双方的数码宝贝不会因为战斗被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(Outcome::Sequence(vec![Op::SetNoBattleDeletionThisTurn])),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A weaker blocker the attacker would normally delete in battle.
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main] sets the flag → a 6000 attacker beats a 2000 blocker in battle, but the blocker is NOT
    // deleted (NEW-8 gates the `Cause::Battle` deletion). Revert the `Sim::delete` Cause::Battle gate
    // (or the flag) and the blocker dies.
    #[test]
    fn no_battle_deletion_for_the_turn() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"], false)); // p0 attacker (blue source)
        g.players[0].hand = vec!["BT3-099".into()];
        g.players[1].battle.push(inst(10, &["T-BLK"], true)); // a suspended opp Digimon (attackable)
        let mut e = Engine::new(g, &reg);
        // Use the Option: set the turn flag.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        // Attack the suspended opponent Digimon → battle, attacker wins on DP but NEW-8 blocks the
        // battle deletion.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weaker Digimon survived the battle (no battle deletion this turn)"
        );
    }

    // The flag resets at the turn handover: next turn, battle deletion works again.
    #[test]
    fn flag_resets_at_turn_end() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.no_battle_deletion_this_turn = true;
        // Advance the turn (Main → … → handover) and confirm the flag cleared.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            !e.committed().no_battle_deletion_this_turn,
            "NEW-8 flag resets at the turn handover"
        );
    }

    // [Security] adds this card to its owner's hand.
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-ATK"], false));
        g.players[1].security = vec!["BT3-099".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT3-099"));
    }
}
