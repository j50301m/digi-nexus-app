//! BT5-108 Earth Shaker（壱の太刀） — Purple Option, play cost 6.
//! Effect: [Main] Delete 1 of your opponent's unsuspended level 4 Digimon and 1 of your opponent's
//!           unsuspended level 5 Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - the `[Main]` body (shared with `[Security]`): two INDEPENDENT picks (Q1381 — activatable with
//!   only one tier present; an empty pick is skipped): delete 1 opponent UNSUSPENDED level-4 Digimon
//!   (`Filter::opponent_digimon().suspended(false).min_level(4).max_level(4)`) and delete 1 opponent
//!   UNSUSPENDED level-5 Digimon (likewise level 5). Q1382: deletes one of EACH tier.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_108::DELETE_LV4;
use crate::decision::prompt::catalog::bt5_108::DELETE_LV5;

fn main_body(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .suspended(false)
            .min_level(4)
            .max_level(4),
        false,
        &DELETE_LV4,
    )? {
        ops.push(Op::Delete { iid: t });
    }
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .suspended(false)
            .min_level(5)
            .max_level(5),
        false,
        &DELETE_LV5,
    )? {
        ops.push(Op::Delete { iid: t });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-108",
    name: "壱の太刀",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(6),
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
                "[Main] Delete 1 of your opponent's unsuspended level 4 Digimon and 1 of your opponent's unsuspended level 5 Digimon.",
                "【メイン】Lv.4とLv.5のアクティブ状態の相手のデジモン1体ずつを消滅させる。",
                "【主要】消滅對方Lv.4和Lv.5活動狀態的數碼寶貝各1隻。",
                "【主要】消灭对方1只Lv.4的活跃状态数码宝贝和1只Lv.5的活跃状态数码宝贝。",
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
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A PURPLE Digimon on your field to satisfy the Option's §4-22 colour requirement (it sits on
    // YOUR side, so it is never one of the opponent-Digimon delete candidates).
    static PURPLE_SRC: CardDef = CardDef {
        number: "T-PSRC",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // box1 (Q1382): deletes one unsuspended Lv.4 and one unsuspended Lv.5.
    #[test]
    fn deletes_one_lv4_and_one_lv5() {
        let reg = Registry::new(vec![&CARD, &LV4, &LV5, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(on_field(1, "T-PSRC", false)); // §4-22 purple source
        g.players[0].hand = vec!["BT5-108".into()];
        g.players[1].battle.push(on_field(10, "T-L4", false)); // unsuspended Lv.4
        g.players[1].battle.push(on_field(11, "T-L5", false)); // unsuspended Lv.5
        g.players[1].battle.push(on_field(12, "T-L4", true)); // SUSPENDED Lv.4 (not a target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10])) // the Lv.4 (only the unsuspended one)
                }
                DecisionKind::ChooseDigimon { options, .. } if options == vec![11] => {
                    e.answer_choice(Answer::Iids(vec![11])) // the Lv.5
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "suspended Lv.4 untouched"
        );
    }

    // box #1 [Security]: activates the [Main] body from a security check — deletes an unsuspended
    // opponent Lv.5 (a SEPARATE Digimon — declaring the attack itself suspends the attacker, so the
    // attacker can't be the ＜unsuspended＞ target); the Lv.4 clause has no candidate and is skipped.
    #[test]
    fn security_activates_main_body() {
        let reg = Registry::new(vec![&CARD, &LV5, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-PSRC", false)); // the attacker
        g.players[1].battle.push(on_field(10, "T-L5", false)); // the unsuspended Lv.5 (delete target)
        g.players[0].security = vec!["BT5-108".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended Lv.5 was deleted by the security-triggered [Main] body"
        );
    }

    // box1 (Q1381): activatable with only one tier present.
    #[test]
    fn activatable_with_only_lv5() {
        let reg = Registry::new(vec![&CARD, &LV5, &PURPLE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].battle.push(on_field(1, "T-PSRC", false)); // §4-22 purple source
        g.players[0].hand = vec!["BT5-108".into()];
        g.players[1].battle.push(on_field(11, "T-L5", false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![11]));
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 deleted (Lv.4 clause skipped)"
        );
    }
}
