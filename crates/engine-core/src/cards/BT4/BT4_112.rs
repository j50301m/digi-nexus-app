//! BT4-112 Hell's Gate（ヘルズゲート） — Purple Option, play cost 6.
//! Effect: [Main] Delete 1 of your opponent's level 6 or higher Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]` (`ActiveAt::Hand`): pick 1 opponent Digimon of level 6 or higher
//!   (`Filter::min_level(6)`), `Op::Delete`. Mandatory single (no-op if none qualify).
//! - effect[1] `[Security]`: add the revealed card to its owner's hand
//!   (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_112::DELETE_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-112",
    name: "ヘルズゲート",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(6),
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
                "[Security] Add this card to its owner's hand.",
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
                "[Main] Delete 1 of your opponent's level 6 or higher Digimon.",
                "【メイン】Lv.6以上の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻LV6以上的數碼寶貝。",
                "【主要】消灭对方1只Lv.6或更高等级的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(target) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().min_level(6),
                    false,
                    &DELETE_PICK,
                )?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
            },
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

    static PSRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purple Source",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MEGA: CardDef = CardDef {
        number: "T-MEGA",
        name: "Megamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static ULT: CardDef = CardDef {
        number: "T-ULT",
        name: "Ultmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Deletes a Lv.6 opponent; a Lv.5 is not a valid target.
    #[test]
    fn deletes_level_six_only() {
        let reg = Registry::new(vec![&CARD, &PSRC, &MEGA, &ULT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-112".into()];
        g.players[0].battle.push(inst(1, "T-PSRC")); // purple source
        g.players[1].battle.push(inst(10, "T-MEGA")); // Lv.6 — valid
        g.players[1].battle.push(inst(11, "T-ULT")); // Lv.5 — not valid
        let mut e = Engine::new(g, &reg);
        // Mandatory single pick prompts; only the Lv.6 (iid 10) is a candidate.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "Lv.5 (iid 11) not choosable")
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.6 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 untouched"
        );
    }

    // effect[1] [Security]: adds this card to its owner's hand off a security check.
    #[test]
    fn security_returns_this_card_to_hand() {
        let reg = Registry::new(vec![&CARD, &ULT]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ULT"));
        g.players[0].security = vec!["BT4-112".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT4-112"),
            "the card was added to its owner's hand"
        );
        assert!(!c.players[0].security.iter().any(|x| x == "BT4-112"));
    }
}
