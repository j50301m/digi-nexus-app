//! BT9-108 Eye of the Gorgon（アイオブザゴーゴン） — Purple Option, play cost 8.
//! Effect: [Main] Delete 1 of your opponent's unsuspended Digimon. If you do, you may play 1 purple
//!         level 3 Digimon card from your trash without paying its memory cost. Any [On Play] effects
//!         on Digimon played with this effect don't activate.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Security]` "Activate this card's [Main] effect": the SAME body runs in the
//!   `[Security]` box (BT3-110 pattern — reuse the one `run`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_108::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_108::PLAY_PICK;

/// Shared [Main]/[Security] body.
fn eye_of_the_gorgon(ctx: &Ctx) -> RunResult {
    // "Delete 1 of your opponent's unsuspended Digimon" — a single labeled pick.
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &DELETE_PICK,
    )?
    else {
        // No unsuspended opponent Digimon ⇒ no deletion ⇒ the "if you do" tail is skipped.
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete {
            iid: target.clone(),
        }],
        move |ctx, applied| {
            if applied.deleted(target) {
                play_after_deletion(ctx)
            } else {
                Ok(Outcome::Nothing)
            }
        },
    ))
}

fn play_after_deletion(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "If you do, you may play 1 purple level 3 Digimon card from your trash free." Only candidates
    // present + the player opts in via the labeled gate.
    let has_candidate = ctx.game.trash(ctx.controller).iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().equal_to(3)
                && d.printed_colors().contains(&Color::Purple)
        })
    });
    if has_candidate {
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_zone_cards_prompt(
                ctx.controller,
                CardZone::Trash,
                CardFilter::any()
                    .card_type(CardType::Digimon)
                    .color(Color::Purple)
                    .min_level(3)
                    .max_level(3),
                0,
                1,
                &PLAY_PICK,
            ),
        )?;
        if let Some(&index) = picks.first() {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: ctx.controller,
                zone: Zone::Trash,
                index,
                trigger_on_play: false, // "Any [On Play] effects … don't activate"
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-108",
    name: "アイオブザゴーゴン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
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
                "[Main] Delete 1 of your opponent's unsuspended Digimon. If you do, you may play 1 purple level 3 Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
                "【メイン】アクティブ状態の相手のデジモン1体を消滅させる。そうしたとき、自分のトラッシュから、Lv.3の紫のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【主要】消滅對方1隻置為活動狀態的數碼寶貝。同時，從我方廢卡區中，1張Lv.3紫色的數碼寶貝卡不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【主要】消灭对方1只处于活跃状态的数码宝贝。那样做时，可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| eye_of_the_gorgon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| eye_of_the_gorgon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple level-3 Digimon with an [On Play] that would gain 3 memory — we assert it does NOT fire.
    static LV3_PURPLE: CardDef = CardDef {
        number: "T-LV3P",
        name: "Lv3Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 3,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A purple level-4 Digimon — NOT a play candidate (wrong level).
    static LV4_PURPLE: CardDef = CardDef {
        number: "T-LV4P",
        name: "Lv4Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A purple source on the field satisfies the §4-22 colour requirement.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str, suspended: bool) -> Instance {
        Instance::new(iid, vec![card.to_string()]).with_suspended(suspended)
    }

    // [Main]: deletes an UNSUSPENDED opponent Digimon (a suspended one is not a target), then plays a
    // purple Lv.3 Digimon from trash free; its [On Play] does NOT fire.
    #[test]
    fn main_deletes_unsuspended_then_plays_lv3_without_on_play() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &LV4_PURPLE, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-SRC", false)); // purple source (colour req)
        g.players[0].hand = vec!["BT9-108".into()];
        g.players[0].trash = vec!["T-LV4P".into(), "T-LV3P".into()];
        g.players[1].battle.push(inst(10, "T-SRC", false)); // unsuspended → deletable
        g.players[1].battle.push(inst(11, "T-SRC", true)); // suspended → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the unsuspended one"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the play
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options
                        .iter()
                        .position(|o| o.as_str() == "T-LV3P")
                        .expect("T-LV3P offered");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "unsuspended opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended one survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV3P")),
            "the purple Lv.3 Digimon entered the battle area"
        );
        // Its [On Play] +3 memory did NOT fire — 10 start − 8 (Option cost) = +2 on p0's side. A
        // fired [On Play] would have pushed it to +5.
        assert_eq!(
            c.memory, 2,
            "the played Digimon's [On Play] did not activate"
        );
    }

    // [Main]: no unsuspended opponent Digimon ⇒ no delete ⇒ no play (the whole tail is skipped).
    #[test]
    fn main_no_unsuspended_target_does_nothing() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, "T-SRC", false));
        g.players[0].hand = vec!["BT9-108".into()];
        g.players[0].trash = vec!["T-LV3P".into()];
        g.players[1].battle.push(inst(11, "T-SRC", true)); // only a suspended opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "suspended opponent untouched"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV3P")),
            "no delete happened ⇒ the trash Digimon was NOT played"
        );
    }

    // [Security] activates the [Main] effect (deletes, then can play from trash).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &SRC]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, "T-SRC", false)); // p1's attacker (suspends when it attacks)
        // A SEPARATE unsuspended p1 Digimon — the [Security]/[Main] deletes an UNSUSPENDED opponent
        // Digimon, and the attacker is suspended by the act of attacking, so it can't be the target.
        g.players[1].battle.push(inst(2, "T-SRC", false));
        g.players[0].security = vec!["BT9-108".into()];
        g.players[0].trash = vec!["T-LV3P".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the [Security] deleted the unsuspended opponent Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LV3P")),
            "[Security] played the purple Lv.3 Digimon from the defender's trash"
        );
    }

    // Synthetic deletion immunity: the optional play requires an actual deletion.
    #[test]
    fn prevented_deletion_never_offers_revive() {
        let reg = Registry::new(vec![&CARD, &LV3_PURPLE, &SRC]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, SRC.number, false));
        let mut foe = inst(10, SRC.number, false);
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(foe);
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![LV3_PURPLE.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::Idle,
            "no play gate after failed delete"
        );
        assert_eq!(
            e.committed().players[0].trash,
            vec![LV3_PURPLE.number.to_string(), CARD.number.to_string()]
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(e.committed().memory, 2);
    }
}
