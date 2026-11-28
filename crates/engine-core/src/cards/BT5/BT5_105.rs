//! BT5-105 Ultimate Flare（アルティメットフレア） — Black Option, play cost 8.
//! Effect: [Main] Trigger ＜De-Digivolve 3＞ on 1 of your opponent's Digimon. Then, delete all of your
//!           opponent's Digimon with play costs of 3 or less.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - the `[Main]` body (shared with `[Security]`): ＜De-Digivolve 3＞ on a chosen opponent Digimon
//!   (`Op::DeDigivolve { max: 3 }`); THEN — INDEPENDENT (Q1379) — delete ALL opponent Digimon with
//!   play cost ≤3 (`Filter::opponent_digimon().max_play_cost(3)` → `Op::Delete` each). The mass-delete
//!   candidate set is read after De-Digivolve, using the new top card's actual play cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_105::DEDIGI_PICK;

fn main_body(ctx: &Ctx) -> RunResult {
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::DeDigivolve {
                iid: target,
                max: 3,
            }],
            |ctx, _peeled| delete_low_cost(ctx),
        ));
    }
    delete_low_cost(ctx)
}

fn delete_low_cost(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // INDEPENDENT (Q1379): delete ALL opponent Digimon with play cost ≤3.
    let batch_targets = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(3));
    ops.extend(
        Simultaneous::Delete {
            targets: batch_targets,
        }
        .into_ops(),
    );
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-105",
    name: "アルティメットフレア",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(8),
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
                "[Main] Trigger ＜De-Digivolve 3＞ on 1 of your opponent's Digimon. (Trash up to 3 cards from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.) Then, delete all of your opponent's Digimon with play costs of 3 or less.",
                "【メイン】相手のデジモン1体を≪退化3≫（相手のデジモンに重ねられたカードを、上から3枚まで破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、登場コスト3以下の相手のデジモン全てを消滅させる。",
                "【主要】將對方1隻數碼寶貝《退化3》（從最上面開始廢除對方至多3張疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法繼續廢除）。之後，消滅對方全數登場消耗值3以下的數碼寶貝。",
                "【主要】将对方的1只数码宝贝《退化3》（丢弃重叠在对方数码宝贝最上方的最多3张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，消灭对方所有登场费用不高于3的数码宝贝。",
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
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A BLACK Digimon on your field to satisfy the Option's §4-22 colour requirement (play cost 8,
    // so it is not itself a ≤3-cost mass-delete candidate; and it is on YOUR side regardless).
    static BLACK_SRC: CardDef = CardDef {
        number: "T-KSRC",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1: De-Digivolve 3 on the big one, then delete all ≤3 cost opponent Digimon.
    #[test]
    fn dedigivolve_then_delete_all_le3() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG, &BASE, &BLACK_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.players[0].battle.push(on_field(1, "T-KSRC")); // §4-22 black source
        g.players[0].hand = vec!["BT5-105".into()];
        g.players[1].battle.push(stack_of(10, &["T-BASE", "T-BIG"])); // cost 11 top (NOT deleted)
        g.players[1].battle.push(on_field(11, "T-SM")); // cost 3 (deleted)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // De-Digivolve the big one
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // iid 11 costs 3; iid 10 has become T-BASE, which still costs 4.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "≤3 cost Digimon deleted"
        );
        // §16-12: ＜De-Digivolve 3＞ trashes from the TOP — T-BIG (the Lv.6 face) is trashed,
        // leaving T-BASE (Lv.4) as the new top; it stops there (no digivolution cards remain).
        // The Digimon survives (cost 4 > 3, so the ≤3 sweep doesn't reach it either).
        let big = c.players[1].battle.iter().find(|i| i.iid == 10).unwrap();
        assert_eq!(
            big.stack(),
            vec!["T-BASE".to_string()],
            "De-Digivolve 3 trashed the top card"
        );
    }

    // box #1 [Security]: activates the [Main] body from a security check — deletes all ≤3 cost
    // opponent Digimon.
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BASE]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(10, "T-BASE")); // the attacker (cost 4, not ≤3, no dedigi target)
        g.players[1].battle.push(on_field(11, "T-SM")); // cost 3 (deleted by the mass sweep)
        g.players[0].security = vec!["BT5-105".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel (what the engine used to do on its own).
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                // The ＜De-Digivolve＞ target pick is asked even when no opponent can
                // be peeled — §16-12 names no eligibility, so the pick is a real (if inert)
                // question and declining it is not a legal answer to a mandatory "choose 1".
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the run never settled");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "≤3 cost Digimon deleted by the security-triggered [Main] body"
        );
    }
    #[test]
    fn real_main_and_security_delete_using_the_new_top() {
        let reg = Registry::new(
            ["BT5-105", "ST5-03", "ST1-03", "ST1-07"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        for security in [false, true] {
            for peel in [1, 0] {
                let mut g = Game::new();
                g.turn = usize::from(security);
                g.phase = Phase::Main;
                g.turn_count = 4;
                g.memory = if security { 0 } else { 10 };
                g.next_iid = 30;
                if !security {
                    g.players[0].battle.push(on_field(1, "ST5-03"));
                }
                g.players[1].battle =
                    vec![stack_of(10, &["ST1-03", "ST1-07"]), on_field(11, "ST1-03")];
                let action = if security {
                    g.players[0].security = vec!["BT5-105".into()];
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player,
                    }
                } else {
                    g.players[0].hand = vec!["BT5-105".into()];
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }
                };
                let mut e = Engine::new(g, &reg);
                assert!(
                    crate::legal_actions(e.committed(), &reg)
                        .expect("board query settles")
                        .contains(&action)
                );
                let mut result = e.act(action);

                for _ in 0..10 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    result = match e.decision().unwrap().kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { options, .. } => {
                            let target = if peel == 1 { 10 } else { 11 };
                            assert!(options.contains(&target));
                            e.answer_choice(Answer::Iids(vec![target]))
                        }
                        other => panic!("unexpected decision: {other:?}"),
                    };
                }
                assert_eq!(result, StepResult::Idle);

                let c = e.committed();
                assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
                assert_eq!(c.players[1].battle.iter().any(|i| i.iid == 10), peel == 0);
                assert_eq!(
                    c.players[1]
                        .trash
                        .iter()
                        .filter(|c| c.as_str() == "ST1-03")
                        .count(),
                    if peel == 1 { 2 } else { 1 }
                );
                assert_eq!(
                    c.players[1]
                        .trash
                        .iter()
                        .any(|card| card.number() == "ST1-07"),
                    peel == 1
                );
                assert!(
                    c.players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == "BT5-105")
                );
            }
        }
    }
}
