//! ST1-15 Giga Destroyer（ギガデストロイヤー） — option / red / Lv.— / DP — / play 6 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP4000以下の相手のデジモン2体までを消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st1_15::DELETE_PROMPT;

/// Shared [Main]/[Security] body: delete up to 2 of the opponent's Digimon with
/// printed DP ≤ 4000.
fn giga_destroyer(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        0,
        2,
        &DELETE_PROMPT,
    )?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "ST1-15",
    name: "ギガデストロイヤー",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Main] Delete up to 2 of your opponent's Digimon with 4000 DP or less.",
                "【メイン】DP4000以下の相手のデジモン2体までを消滅させる。",
                "【主要】消滅對方至多2隻DP值4000以下的數碼寶貝。",
                "【主要】消灭对方最多2只DP不高于4000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| giga_destroyer(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| giga_destroyer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn main_deletes_two_weak_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &WEAK, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].hand = vec!["ST1-15".into()];
        // §4-22 (B2): using a Red Option requires a Red Digimon/Tamer on p0's field.
        g.players[0].battle.push(on_field(1, "T-WK")); // p0's Red field card (color req)
        g.players[1].battle.push(on_field(10, "T-WK")); // 4000 ≤ 4000 → eligible
        g.players[1].battle.push(on_field(11, "T-WK")); // eligible
        g.players[1].battle.push(on_field(12, "T-BG")); // 9000 → NOT eligible
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseDigimon {
                options, min, max, ..
            } => {
                assert_eq!(options, &vec![10, 11]); // only the two ≤4000
                assert_eq!((*min, *max), (0, 2));
            }
            o => panic!("expected ChooseDigimon: {o:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10, 11])),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[1].battle.len(), 1); // only T-BG left
        assert_eq!(e.committed().players[1].battle[0].iid, 12);
    }

    #[test]
    fn security_activates_the_main_body() {
        // p1 reveals Giga Destroyer on a security check: its [Security] runs the
        // [Main] body, deleting p0's eligible Digimon (forced, single target).
        let reg = Registry::new(vec![&CARD, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(on_field(1, "T-WK")); // p0 attacker, 4000
        g.players[1].security = vec!["ST1-15".into()];
        // p0 attacks the player; the revealed [Security] (controller = p1) deletes
        // "up to 2" of the OPPONENT's (p0's) eligible Digimon — "up to" is a real choice
        // (min 0), so even a single eligible target pauses for the defender to pick.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().unwrap();
        assert_eq!(d.chooser, 1); // the security-stack owner (defender) chooses
        match d.kind.selection_kind() {
            DecisionKind::ChooseDigimon {
                options, min, max, ..
            } => {
                assert_eq!(options, &vec![1]); // p0's lone ≤4000 Digimon
                assert_eq!((*min, *max), (0, 2));
            }
            o => panic!("expected ChooseDigimon: {o:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        // the [Security] deleted p0's attacker (≤4000).
        assert_eq!(e.committed().players[0].battle.len(), 0);
    }
}
