//! EX5-067 Good Night Moon（グッドナイト・ムーン） — Option / Blue / play cost 5 / [Night Claw].
//! [Effect]
//!   [Main] Until the end of your opponent's turn, 1 of your opponent's Digimon and 1 of their Tamers
//!     can't suspend. Then, you may play 1 Tamer card with the [Night Claw] or [Light Fang] trait
//!     from your hand without paying the cost.
//! [Security] Activate this card's [Main] effect.
//!
//! Q3672/Q3673: the optional Tamer play runs even without restriction targets.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_067::DIGIMON_PICK;
use crate::decision::prompt::catalog::ex5_067::TAMER_PICK;

/// "1 Tamer card with the [Night Claw] or [Light Fang] trait".
fn night_claw_light_fang_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (crate::card_query::catalog::ex5_067::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_067::TRAIT_EXACT_2.matches(&d))
}

fn good_night_moon(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your opponent's Digimon … can't suspend."
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DIGIMON_PICK)? {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration: until_their_turn_end(ctx),
        });
    }
    // Tamers need a separate pool from the Digimon filter.
    let opp = 1 - ctx.controller;
    let tamers: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .map(|inst| inst.iid())
        .collect();
    if !tamers.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(tamers, 1, 1, &TAMER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration: until_their_turn_end(ctx),
        });
    }
    if ops.is_empty() {
        play_trait_tamer(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| play_trait_tamer(ctx)))
    }
}

fn play_trait_tamer(ctx: &Ctx) -> RunResult {
    play_one_card_from_zones_step(ctx, &[Zone::Hand], night_claw_light_fang_tamer)
}

pub static CARD: CardDef = CardDef {
    number: "EX5-067",
    name: "グッドナイト・ムーン",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::NIGHT_CLAW],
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
                "[Main] Until the end of your opponent's turn, 1 of your opponent's Digimon and 1 of their Tamers can't suspend. Then, you may play 1 Tamer card with the [Night Claw] or [Light Fang] trait from your hand without paying the cost.",
                "【メイン】相手のターン終了まで、相手のデジモンとテイマー1体ずつはレストできない。その後、自分の手札から、特徴に「ナイトクロウ」/「ライトファング」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【主要】在對方回合結束前，對方的數碼寶貝和馴獸師各1隻無法休息。之後，從我方手牌中，1張擁有「夜之爪」/「光之牙」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【主要】直到对方的回合结束为止，对方的1只数码宝贝和1张驯兽师无法转换为休息状态。此后，可以从我方的手牌中，不支付费用登场1张拥有“夜之爪”/“光之牙”特征的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| good_night_moon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| good_night_moon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_DIGI: CardDef = CardDef {
        number: "T-OD",
        name: "OppDigi",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    // A [Night Claw] Tamer in hand — the free-play target.
    static NC_TAMER: CardDef = CardDef {
        number: "T-NCT",
        name: "NightClawTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    // A blue Digimon on your field — satisfies the §4-22 blue colour requirement of the Option.
    static BLUE_SRC: CardDef = CardDef {
        number: "T-BS",
        name: "BlueSrc",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EFFECT_IMMUNE: CardDef = CardDef {
        number: "T-IMM-EFFECT",
        name: "EffectImmuneMon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn is_suspend_locked(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::state::restriction_active(g, reg, iid, Restriction::Suspend)
    }

    // [Main]: 1 opponent Digimon + 1 opponent Tamer are locked, then a [Night Claw] Tamer is played free.
    #[test]
    fn main_locks_digimon_and_tamer_then_plays_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &OPP_TAMER, &NC_TAMER, &BLUE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-067".into(), "T-NCT".into()];
        g.players[0].battle.push(inst(1, &["T-BS"])); // blue colour source
        g.players[1].battle.push(inst(10, &["T-OD"])); // opponent Digimon
        g.players[1].battle.push(inst(11, &["T-OT"])); // opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            // Both the Digimon pick and the Tamer pick raise `ChooseDigimon` (pick_from_iids reuses
            // it) — distinguish by which iid is offered.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&11) { 11 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(is_suspend_locked(e.game(), &reg, 10));
                    assert!(is_suspend_locked(e.game(), &reg, 11));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            is_suspend_locked(c, &reg, 10),
            "the opponent Digimon can't suspend"
        );
        assert!(
            is_suspend_locked(c, &reg, 11),
            "the opponent Tamer can't suspend"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-NCT".to_string()]),
            "the [Night Claw] Tamer was played for free"
        );
    }

    // [Security] (effect index 1): checked off an opponent's attack, the same [Main] body runs from
    // the DEFENDER's seat — the attacking player's Digimon is locked and the [Night Claw] Tamer is
    // played free.
    #[test]
    fn security_locks_opponent_and_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &NC_TAMER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-OD"])); // the attacker
        g.players[0].security = vec!["EX5-067".into()];
        g.players[0].hand = vec!["T-NCT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![1]),    // the opponent Digimon that can't suspend
                Answer::Bool(true),       // the "you may play 1 Tamer" gate
                Answer::Indices(vec![0]), // the [Night Claw] Tamer in hand
            ],
        );
        let c = e.committed();
        assert!(
            is_suspend_locked(c, &reg, 1),
            "the attacking player's Digimon can't suspend"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NCT")),
            "the [Night Claw] Tamer was played from hand for free"
        );
        assert_eq!(c.memory, 0, "…without paying its cost");
    }

    // Q3672/Q3673: no opponent Digimon or Tamers → the play-Tamer clause still runs.
    #[test]
    fn plays_tamer_even_with_empty_opponent_board() {
        let reg = Registry::new(vec![&CARD, &NC_TAMER, &BLUE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-067".into(), "T-NCT".into()];
        g.players[0].battle.push(inst(1, &["T-BS"])); // blue colour source
        // opponent board empty.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-NCT".to_string()]),
            "the free Tamer play activates with an empty opponent board"
        );
    }

    #[test]
    fn free_play_runs_when_front_restriction_is_prevented() {
        let reg = Registry::new(vec![&CARD, &EFFECT_IMMUNE, &NC_TAMER, &BLUE_SRC]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into(), NC_TAMER.number.into()];
        g.players[0].battle.push(inst(1, &[BLUE_SRC.number]));
        g.players[1].battle.push(inst(10, &[EFFECT_IMMUNE.number]));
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
            StepResult::AwaitDecision
        );
        assert!(
            !is_suspend_locked(e.game(), &reg, 10),
            "immunity keeps the timed restriction dormant"
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(NC_TAMER.number))
        );
    }

    #[test]
    fn declining_tamer_play_keeps_the_applied_restriction() {
        let reg = Registry::new(vec![&CARD, &OPP_DIGI, &NC_TAMER, &BLUE_SRC]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into(), NC_TAMER.number.into()];
        g.players[0].battle.push(inst(1, &["T-BS"]));
        g.players[1].battle.push(inst(10, &["T-OD"]));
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
            StepResult::AwaitDecision
        );
        assert!(is_suspend_locked(e.game(), &reg, 10));
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert!(is_suspend_locked(e.committed(), &reg, 10));
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == NC_TAMER.number)
        );
    }
    #[test]
    fn security_good_night_moon_releases_both_recipients_at_current_opponent_end() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            game.players[owner].security = vec![SecCard::down("EX5-067".into())];
            game.players[1 - owner].battle = vec![
                witness::instance(10, &["ST1-03"]),
                witness::instance(11, &["BT1-085"]),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![11])),
                StepResult::Idle
            );
            for target in [10, 11] {
                assert!(crate::restriction_active(
                    engine.game(),
                    &registry,
                    target,
                    Restriction::Suspend
                ));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for target in [10, 11] {
                assert!(
                    !crate::restriction_active(
                        engine.game(),
                        &registry,
                        target,
                        Restriction::Suspend
                    ),
                    "both Digimon and Tamer locks end with the current opponent turn"
                );
            }
        }
    }
}
