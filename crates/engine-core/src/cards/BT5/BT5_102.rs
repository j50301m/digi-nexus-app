//! BT5-102 Wisselen（ウィスレン） — Green Option, play cost 6.
//! Effect: [Main] Up to 2 of your opponent's Digimon can't attack or block until the end of your
//!           opponent's next turn. Then, if you have a Digimon with ＜Digi-Burst＞ in play, gain 2
//!           memory.
//! Inherited: (none)
//! Security: [Security] Up to 2 of your opponent's Digimon can't attack until the end of the turn.
//!           Then, if you have a Digimon with ＜Digi-Burst＞ in play, gain 2 memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_102::RESTRICT_ATTACK_PICK;
use crate::decision::prompt::catalog::bt5_102::RESTRICT_PICK;

fn has_digiburst_in_play(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| crate::has_digiburst(&d))
        })
}

fn restrict_targets(
    ctx: &Ctx,
    prompt: &PromptRef,
    restrictions: &[Restriction],
    duration: Duration,
) -> Result<Vec<Op>, NeedDecision> {
    let targets = ctx.all_digimons(Filter::opponent_digimon());
    let mut ops = Vec::new();
    if !targets.is_empty() {
        // "up to 2" = a label-only mass pick (0..=2, no gate).
        let chosen = ctx.pick_from_iids_prompt(targets, 0, 2, prompt)?;
        for &restriction in restrictions {
            ops.extend(
                Simultaneous::Restrict {
                    targets: chosen.clone(),
                    restriction,
                    duration: duration.clone(),
                }
                .into_ops(),
            );
        }
    }
    Ok(ops)
}

fn main_body(ctx: &Ctx) -> RunResult {
    let ops = restrict_targets(
        ctx,
        &RESTRICT_PICK,
        &[Restriction::Attack, Restriction::Block],
        Duration::UntilEndOfOpponentsNextTurn,
    )?;
    restriction_then_memory(ctx, ops)
}

fn security_body(ctx: &Ctx) -> RunResult {
    let ops = restrict_targets(
        ctx,
        &RESTRICT_ATTACK_PICK,
        &[Restriction::Attack],
        Duration::ThisTurn,
    )?;
    restriction_then_memory(ctx, ops)
}

fn restriction_then_memory(ctx: &Ctx, ops: Vec<Op>) -> RunResult {
    if ops.is_empty() {
        gain_if_digiburst(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| gain_if_digiburst(ctx)))
    }
}

fn gain_if_digiburst(ctx: &Ctx) -> RunResult {
    Ok(if has_digiburst_in_play(ctx) {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-102",
    name: "ウィスレン",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(6),
    effect_texts: &[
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
                "[Main] Up to 2 of your opponent's Digimon can't attack or block until the end of your opponent's next turn. Then, if you have a Digimon with ＜Digi-Burst＞ in play, gain 2 memory.",
                "【メイン】次の相手のターン終了時まで、相手のデジモン2体まではアタックとブロックができない。その後、≪デジバースト≫を持つ自分のデジモンがいるとき、メモリーを+2する。",
                "【主要】在下一個對方回合結束前，對方至多2隻數碼寶貝無法攻擊和格擋。之後，場上存在我方持有《數碼爆裂》的數碼寶貝時，記憶體+2。",
                "【主要】直到下个对方的回合结束时为止，对方的最多2只数码宝贝无法进行攻击和阻挡。此后，当我方场上存在拥有《数码爆裂》效果的数码宝贝时，内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Up to 2 of your opponent's Digimon can't attack until the end of the turn. Then, if you have a Digimon with ＜Digi-Burst＞ in play, gain 2 memory.",
                "【セキュリティ】このターン終了時まで、相手のデジモン2体まではアタックできない。その後、≪デジバースト≫を持つ自分のデジモンがいるとき、メモリーを+2する。",
                "【安全區】此回合結束前，對方至多2隻數碼寶貝無法攻擊。之後，場上存在我方持有《數碼爆裂》的數碼寶貝時，記憶體+2。",
                "【安防】直到本回合结束时为止，对方的最多2只数码宝贝无法攻击。此后，当我方场上存在拥有《数码爆裂》效果的数码宝贝时，内存值+2。",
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
                run: |ctx| security_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BURST: CardDef = CardDef {
        number: "T-BST",
        name: "Burstmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        properties: &[Property::DigiBurst(1)],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1: restrict ≤2 opponent Digimon from attacking/blocking; with a ＜Digi-Burst＞, gain 2 memory.
    #[test]
    fn main_restricts_and_gains_with_digiburst() {
        for choose_targets in [true, false] {
            let reg = Registry::new(vec![&CARD, &FOE, &BURST]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 6; // exactly the Option's use cost, so the net change isolates the gain
            g.players[0].battle.push(on_field(1, "T-BST")); // a ＜Digi-Burst＞ Digimon (also a §4-22 green source)
            g.players[0].hand = vec!["BT5-102".into()];
            g.players[1].battle.push(on_field(10, "T-FOE"));
            g.players[1].battle.push(on_field(11, "T-FOE"));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            while r == StepResult::AwaitDecision {
                r = e.answer_choice(Answer::Iids(if choose_targets {
                    vec![10, 11]
                } else {
                    vec![]
                }));
            }
            let c = e.committed();
            assert_eq!(
                crate::collect_modifiers(c, &reg, 10)
                    .contains(&Modifier::Restrict(Restriction::Attack)),
                choose_targets,
                "iid 10 can't attack"
            );
            assert_eq!(
                crate::collect_modifiers(c, &reg, 11)
                    .contains(&Modifier::Restrict(Restriction::Block)),
                choose_targets,
                "iid 11 can't block"
            );
            // §9-1-9 paid the use cost 6 (memory 6 → 0); the ＜Digi-Burst＞ clause then gains 2 → 2.
            assert_eq!(
                crate::memory_from(c, 0),
                2,
                "gained 2 memory with ＜Digi-Burst＞ in play"
            );
        }
    }

    // box #1 [Security]: the SEPARATE security body — up to 2 opponent Digimon can't attack THIS
    // TURN ONLY (not block, unlike [Main]); with a ＜Digi-Burst＞ Digimon, gain 2 memory.
    #[test]
    fn security_restricts_attack_only_and_gains_with_digiburst() {
        let reg = Registry::new(vec![&CARD, &FOE, &BURST]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Memory on p1's (the turn player's) side so the +2 memory gain doesn't cross it to p0's
        // side and end p1's turn mid-attack — a turn handover would sweep the ThisTurn restriction
        // before it could be observed.
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, "T-BST")); // p0's ＜Digi-Burst＞ Digimon
        g.players[1].battle.push(on_field(10, "T-FOE")); // the attacker
        g.players[0].security = vec!["BT5-102".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "the attacker can't attack (security body)"
        );
        assert!(
            !crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Block)),
            "the security body does NOT restrict blocking (unlike [Main])"
        );
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            2,
            "gained 2 memory with ＜Digi-Burst＞ in play"
        );
    }
}
