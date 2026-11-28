//! BT5-101 You Can't Actually Fly?（実はキミ……飛べないの？） — Green Option, play cost 3.
//! Effect: [Main] Suspend 1 of your opponent's Digimon. Then, if your opponent has a level 7 Digimon
//!           in play, trash the top card of their security stack.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - effect[0] `[Main]`: suspend 1 opponent Digimon (`Op::Suspend`); THEN, if the opponent has a
//!   level-7 Digimon (`Filter::opponent_digimon().min_level(7)`), trash the top card of their
//!   security stack (`Op::TrashSecurityTop { n: 1 }`). Q1375: trashing security here is NOT a
//!   security CHECK, so an empty opponent security + a Lv.7 present does NOT win the game (`TrashSecurityTop`
//!   only trashes available cards; it never invokes the §13 "0 security ⇒ attacker wins" rule).
//! - effect[1] `[Security]`: add this card to its owner's hand (`Op::ReturnThisSecurityCard`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_101::SUSPEND_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    if ops.is_empty() {
        trash_security_if_level_seven(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            trash_security_if_level_seven(ctx)
        }))
    }
}

fn trash_security_if_level_seven(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if your opponent has a level 7 Digimon in play, trash the top card of their security."
    if !ctx
        .all_digimons(Filter::opponent_digimon().min_level(7))
        .is_empty()
    {
        ops.push(Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-101",
    name: "実はキミ……飛べないの？",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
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
                "[Main] Suspend 1 of your opponent's Digimon. Then, if your opponent has a level 7 Digimon in play, trash the top card of their security stack.",
                "【メイン】相手のデジモン1体をレストさせる。その後、Lv.7の相手のデジモンがいるとき、相手のセキュリティを上から1枚破棄する。",
                "【主要】使對方1隻數碼寶貝休息。之後，場上存在對方Lv.7的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【主要】将对方的1只数码宝贝转换为休息状态。此后，当对方场上存在Lv.7的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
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

    static LV7: CardDef = CardDef {
        number: "T-L7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A GREEN Digimon on your field to satisfy the Option's §4-22 colour requirement (on YOUR
    // side, so it is never the opponent-Digimon suspend target).
    static GREEN_SRC: CardDef = CardDef {
        number: "T-GSRC",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1: suspends an opponent Digimon and (Lv.7 present) trashes the top security card.
    #[test]
    fn suspends_and_trashes_security_with_lv7() {
        for already_suspended in [false, true] {
            let reg = Registry::new(vec![&CARD, &LV7, &GREEN_SRC]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 3;
            g.players[0].battle.push(on_field(1, "T-GSRC")); // §4-22 green source
            g.players[0].hand = vec!["BT5-101".into()];
            g.players[1]
                .battle
                .push(on_field(10, "T-L7").with_suspended(already_suspended)); // a Lv.7 opponent
            g.players[1].security = vec![GREEN_SRC.number.into(), GREEN_SRC.number.into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            while r == StepResult::AwaitDecision {
                r = e.answer_choice(Answer::Iids(vec![10]));
            }
            let c = e.committed();
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "opponent suspended"
            );
            assert_eq!(c.players[1].security.len(), 1, "top security card trashed");
        }
    }

    // box1: without a Lv.7, only the suspend happens (security untouched).
    #[test]
    fn no_lv7_only_suspends() {
        let reg = Registry::new(vec![&CARD, &LV4, &GREEN_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(on_field(1, "T-GSRC")); // §4-22 green source
        g.players[0].hand = vec!["BT5-101".into()];
        g.players[1].battle.push(on_field(10, "T-L4")); // no Lv.7
        g.players[1].security = vec![GREEN_SRC.number.into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no Lv.7 → security untouched"
        );
    }

    // box #1 [Security]: a checked Option card is added to its owner's hand (not trashed).
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &GREEN_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(on_field(1, "T-GSRC"));
        g.players[1].security = vec!["BT5-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT5-101"));
        assert!(!c.players[1].trash.iter().any(|x| x == "BT5-101"));
    }
}
