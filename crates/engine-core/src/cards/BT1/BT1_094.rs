//! BT1-094 Oblivion Bird（オブリビオンバード） — Red Option, play cost 5.
//! Effect: [Main] Delete 1 of your opponent's Digimon with ＜Blocker＞.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! [Main]: delete 1 opponent Digimon that has ＜Blocker＞ (`Filter::opponent_digimon()
//! .has_keyword(Property::Blocker)` reads printed OR granted; `Op::Delete`). Mandatory if able;
//! no ＜Blocker＞ opponent ⇒ nothing. [Security] reuses the same `run` (the controller is the
//! defender, so "your opponent" = the attacking player).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_094::DELETE_PICK;

fn delete_blocker(ctx: &Ctx) -> RunResult {
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().has_keyword(Property::Blocker),
        false,
        &DELETE_PICK,
    )?;
    Ok(Outcome::Sequence(
        target.into_iter().map(|iid| Op::Delete { iid }).collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-094",
    name: "オブリビオンバード",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Delete 1 of your opponent's Digimon with ＜Blocker＞.",
                "【メイン】≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻持有《格擋》的數碼寶貝。",
                "【主要】消灭对方1只拥有《阻挡者》效果的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_blocker(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_blocker(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RDIGI: CardDef = CardDef {
        number: "T-RDG",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_deletes_only_a_blocker() {
        let reg = Registry::new(vec![&CARD, &RDIGI, &BLOCKER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-094".into()];
        g.players[0].battle.push(on_field(1, "T-RDG")); // §4-22 red source
        g.players[1].battle.push(on_field(20, "T-BLK")); // the only ＜Blocker＞ ⇒ forced
        g.players[1].battle.push(on_field(21, "T-PLAIN")); // not a Blocker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20)); // Blocker deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 21)); // plain untouched
    }

    #[test]
    fn no_blocker_does_nothing() {
        let reg = Registry::new(vec![&CARD, &RDIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT1-094".into()];
        g.players[0].battle.push(on_field(1, "T-RDG"));
        g.players[1].battle.push(on_field(21, "T-PLAIN")); // no ＜Blocker＞
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 21)); // survives
    }

    // box1 [Security]: revealed off an attack on p1, "your opponent" reads as the ATTACKER
    // (p0) — the ＜Blocker＞ Digimon on p0's OWN side is the one deleted.
    #[test]
    fn security_deletes_the_attacking_sides_blocker() {
        let reg = Registry::new(vec![&CARD, &RDIGI, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-RDG")); // the attacker
        g.players[0].battle.push(on_field(2, "T-BLK")); // p0's own ＜Blocker＞ — the target
        g.players[1].security = vec!["BT1-094".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Blocker on the attacking side was deleted"
        );
        assert!(c.players[1].security.is_empty(), "checked");
        assert!(c.players[1].trash.iter().any(|x| x == "BT1-094"));
    }
}
