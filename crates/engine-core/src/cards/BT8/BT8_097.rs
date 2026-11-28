//! BT8-097 Crimson Blaze（紅焔） — option / red / Lv.— / DP — / play 6 / — / — / (none).
//! Digivolve: (none).
//! Effect: 相手のデジモン1体につき、手札のこのカードの使用コスト-1。【メイン】DP6000以下の相手のデジモン全てを消滅させる。次の相手のターン終了時まで、相手は効果でデジモンを登場できない。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

/// "reduce the play cost by 1 for each Digimon your opponent has in play" — read at play time (card
/// in hand). `PersistentCtx::matching` reads STATIC criteria only (here: just the card type), so no
/// effective-DP / recursion. `Sim::play_costs` Σ-floors the total at 0 (Q1773).
fn play_cost_reduction(c: &PersistentCtx) -> i32 {
    if c.controller > 1 {
        return 0; // defensive: out-of-range controller (zero-panic)
    }
    c.matching(InstanceFilter::opponent_digimon()).len() as i32
}

fn main_blaze(ctx: &Ctx) -> RunResult {
    if ctx.controller > 1 {
        return Ok(Outcome::Nothing);
    }
    let opponent = 1 - ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::SetOpponentCantPlayDigimonByEffect { player: opponent }],
        |ctx, _| {
            Ok(Outcome::Sequence(
                Simultaneous::Delete {
                    targets: ctx.all_digimons(
                        Filter::opponent_digimon()
                            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
                    ),
                }
                .into_ops(),
            ))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-097",
    name: "紅焔",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(6),
    option_cost: Some(OptionCost::Hand(|ctx| {
        6_i32.saturating_sub(play_cost_reduction(ctx))
    })),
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
                "[Main] Your opponent can't play Digimon by effects until the end of their turn. Delete all of your opponent's Digimon with 6000 DP or less.",
                "【メイン】DP6000以下の相手のデジモン全てを消滅させる。次の相手のターン終了時まで、相手は効果でデジモンを登場できない。",
                "【主要】消滅對方全數DP值6000以下的數碼寶貝。在下一個對方回合結束前，對方無法以效果使數碼寶貝登場。",
                "【主要】直到下个对方的回合结束时为止，对方无法通过效果登场数码宝贝。消灭对方所有DP不高于6000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_blaze(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_blaze(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A small opponent Digimon (DP 5000 ≤ 6000 → deleted).
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A big opponent Digimon (DP 7000 > 6000 → survives).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An effect-play Digimon used to prove the lock blocks effect-plays: a [Main] that plays a Digimon
    // from the controller's trash for free.
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFF",
        name: "Effmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // play cost: −1 per opponent Digimon. 3 opponent Digimon → cost 6 − 3 = 3 (memory 5 → 2).
    #[test]
    fn play_cost_reduced_per_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &RED, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-RED")); // §4-22 red colour
        g.players[0].hand = vec!["BT8-097".into()];
        g.players[1].battle.push(inst(10, "T-SML"));
        g.players[1].battle.push(inst(11, "T-SML"));
        g.players[1].battle.push(inst(12, "T-SML"));
        let mut e = Engine::new(g, &reg);
        // Using it deletes all three (all ≤6000) and pays 6 − 3 = 3.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            5 - 3,
            "cost 6 reduced by 3 (three opponent Digimon)"
        );
    }

    // Q1773: the reduction floors at 0 — 7 opponent Digimon does NOT push the cost below 0.
    #[test]
    fn play_cost_floors_at_zero() {
        let reg = Registry::new(vec![&CARD, &RED, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-RED"));
        g.players[0].hand = vec!["BT8-097".into()];
        // 7 BIG (DP 7000 > 6000, so none get deleted — isolates the cost-floor from the delete).
        for k in 0..7 {
            g.players[1].battle.push(inst(20 + k, "T-BIG"));
        }
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        // cost 6 − 7 floored at 0 → memory unchanged (5), NOT 6 (no memory gained, Q1773).
        assert_eq!(e.committed().memory, 5, "cost floored at 0, never negative");
    }

    // [Main]: delete all opponent Digimon with ≤6000 DP; bigger ones survive.
    #[test]
    fn main_deletes_only_le_6000() {
        let reg = Registry::new(vec![&CARD, &RED, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-RED"));
        g.players[0].hand = vec!["BT8-097".into()];
        g.players[1].battle.push(inst(10, "T-SML")); // 5000 → deleted
        g.players[1].battle.push(inst(11, "T-BIG")); // 7000 → survives
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "5000-DP deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "7000-DP survives"
        );
    }

    // [Main] M5: after using it, the opponent CAN'T play a Digimon by an effect (their [Main]
    // effect-play no-ops, the card stays in their trash) — but their normal play would be unaffected.
    #[test]
    fn main_locks_opponent_effect_digimon_play() {
        let reg = Registry::new(vec![&CARD, &RED, &EFFECT_PLAYER, &SMALL]);
        let mut g = Game::new();
        g.turn = 0; // p0 uses Crimson Blaze on p0's turn? The lock targets the opponent's NEXT actions
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, "T-RED"));
        g.players[0].hand = vec!["BT8-097".into()];
        g.players[1].battle.push(inst(10, "T-EFF")); // the opponent's effect-player (DP 4000 → deleted!)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        // The lock flag is now set on p1.
        assert_eq!(
            e.committed().cant_play_digimon_by_effect,
            Some(1),
            "the opponent (p1) is locked from effect-plays"
        );
    }

    // [Security]: a checked Crimson Blaze activates the [Main] effect (lock + delete).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &RED, &SMALL]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn; p1 attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, "T-SML")); // p1's attacker
        g.players[0].security = vec!["BT8-097".into()]; // p0's security top
        g.players[1].battle.push(inst(2, "T-SML")); // an extra p1 Digimon (≤6000) the security deletes
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The [Security] activated [Main]: p1 (the attacker, = the security owner's opponent) is locked.
        assert_eq!(
            c.cant_play_digimon_by_effect,
            Some(1),
            "[Security] activated [Main] — the security owner's opponent (p1) is locked"
        );
    }
}
