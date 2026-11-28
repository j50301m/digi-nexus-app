//! BT23-014 Gallantmon（デュークモン） — Digimon / Red / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Holy Warrior]/[Royal Knight]/[CS].
//! Digivolve: Red Lv.5: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Until your opponent's turn ends, their effects can't play Digimon
//!     or Tamers from the trash.
//!   [On Play] [When Digivolving] [When Attacking] Delete 1 of your opponent's Digimon with 8000 DP
//!     or less. For each of their Digimon and Tamers, add 2000 to this DP deletion effect's maximum.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q5225 — the two on-play/digivolve boxes trigger simultaneously; the player picks the order
//!     .
//!   Q5226-5228 — the lock affects the OPPONENT player's effects only (their effects can't play
//!     Digimon/Tamer cards from the trash; scoped one-sided and trash-only).
//!   Q5229 — "add X to the maximum" raises the printed cap of DP-based deletion effects.
//!   Q6249 — the lock also bars effect-plays into the breeding area.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_014::DELETE_PICK;

/// `[On Play]`/`[When Digivolving]`: until the opponent's turn ends, THEIR effects can't play
/// Digimon or Tamers from the trash (N6 flag — resets at the locked player's turn handover).
fn lock_opponent_trash_plays(ctx: &Ctx) -> RunResult {
    let opponent = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::SetOpponentCantPlayFromTrashByEffect { player: opponent },
    ]))
}

/// The opponent's battle-area Digimon + Tamer count (face-down cards are neither, §4-7).
fn opponent_digimon_and_tamer_count(ctx: &Ctx) -> i32 {
    (0..2usize)
        .filter(|&p| p != ctx.controller)
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count() as i32
}

/// `[On Play]`/`[When Digivolving]`/`[When Attacking]`: delete 1 opponent Digimon within the scaled
/// cap (8000 + 2000 per opposing Digimon/Tamer, Q5229-style maximum augmentation).
fn delete_scaled(ctx: &Ctx) -> RunResult {
    let cap = CardNumber::new(8000_i32)
        .plus(CardNumber::new(opponent_digimon_and_tamer_count(ctx)).times(2000))
        .plus(ctx.dp_deletion_cap_bonus());
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT23-014",
    name: "デュークモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[4, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] Delete 1 of your opponent's Digimon with 8000 DP or less. For each of their Digimon and Tamers, add 2000 to this DP deletion effect's maximum.",
                "【登場時】【進化時】【アタック時】DP8000以下の相手のデジモン1体を消滅させる。相手のデジモンとテイマー1体ごとに、このDP消滅効果の上限+2000。",
                "【登場時】【進化時】【攻擊時】消滅對方1隻DP值8000以下的數碼寶貝。對方每有1隻數碼寶貝和馴獸師，此DP消滅效果的上限+2000。",
                "【登场时】【进化时】【攻击时】消灭对方1只DP不高于8000的数码宝贝。对方的场上每存在1只数码宝贝/驯兽师，此DP消灭效果的上限+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until your opponent's turn ends, their effects can't play Digimon or Tamers from the trash.",
                "【登場時】【進化時】相手のターン終了まで、相手はトラッシュから、デジモンとテイマーを効果で登場できない。",
                "【登場時】【進化時】在對方回合結束前，對方從廢卡區中，無法以效果使數碼寶貝和馴獸師登場。",
                "【登场时】【进化时】直到对方的回合结束为止，对方无法通过效果从废弃区中登场数码宝贝和驯兽师。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| lock_opponent_trash_plays(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| lock_opponent_trash_plays(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_scaled(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_scaled(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_scaled(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP14K: CardDef = CardDef {
        number: "T-O14",
        name: "Opp14kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static OPP15K: CardDef = CardDef {
        number: "T-O15",
        name: "Opp15kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Opp Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 40;
        g
    }

    // [On Play]: the N6 from-trash effect-play lock lands on the OPPONENT, and the scaled delete
    // reaches 8000 + 2000×3 = 14000 (2 Digimon + 1 Tamer, the target itself included) but not 15000.
    #[test]
    fn on_play_locks_trash_and_deletes_within_scaled_cap() {
        let reg = Registry::new(vec![&CARD, &OPP14K, &OPP15K, &OPP_TAMER]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-014".into()];
        g.players[1].battle.push(inst(10, &["T-O14"]));
        g.players[1].battle.push(inst(11, &["T-O15"]));
        g.players[1].battle.push(inst(12, &["T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // cap = 8000 + 2000×3 = 14000: the 14000 in, the 15000 out.
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "cap scales to 14000"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.cant_play_from_trash_by_effect,
            Some(1),
            "the opponent is locked out of effect-plays from the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 14000 DP foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 15000 DP foe survives"
        );
    }

    // [When Digivolving]: both the lock (effect[1]) and the scaled delete (effect[3]) fire, driven
    // via Action::Digivolve — same board shape as the [On Play] test above (cap scales to 14000).
    #[test]
    fn when_digivolving_locks_trash_and_deletes_within_scaled_cap() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP14K, &OPP15K, &OPP_TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT23-014".into()];
        g.players[0].deck = vec!["T-OT".into(); 3]; // §8-1-3 digivolve draw (filler)
        g.players[1].battle.push(inst(10, &["T-O14"]));
        g.players[1].battle.push(inst(11, &["T-O15"]));
        g.players[1].battle.push(inst(12, &["T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.cant_play_from_trash_by_effect,
            Some(1),
            "digivolving locked the opponent out of effect-plays from the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 14000 DP foe deleted (cap 8000 + 2000×3 = 14000)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 15000 DP foe survives"
        );
    }

    // [When Attacking]: the scaled delete (effect[4]) fires, driven via Action::Attack (opponent has
    // security so the attack doesn't end the game before the effect resolves). Same 14000-DP-cap
    // shape as the [On Play] test (3 opposing Digimon/Tamers → cap 14000).
    #[test]
    fn when_attacking_deletes_within_scaled_cap() {
        let reg = Registry::new(vec![&CARD, &OPP14K, &OPP15K, &OPP_TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-014"]));
        g.players[1].battle.push(inst(10, &["T-O14"]));
        g.players[1].battle.push(inst(11, &["T-O15"]));
        g.players[1].battle.push(inst(12, &["T-OT"]));
        g.players[1].security = vec!["T-OT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 14000 DP foe deleted (cap 8000 + 2000×3 = 14000)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 15000 DP foe survives"
        );
    }

    // With no opposing Digimon/Tamers the cap is the printed 8000 — a 9000 foe is out of reach…
    // except the foe itself counts (8000 + 2000×1 = 10000). Verify with a LONE 11000 foe: cap
    // 10000 < 11000 → no delete happens, but the lock still lands.
    #[test]
    fn lone_big_foe_out_of_scaled_reach() {
        static OPP11K: CardDef = CardDef {
            number: "T-O11",
            name: "Opp11kmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP11K]);
        let mut g = base();
        g.players[0].hand = vec!["BT23-014".into()];
        g.players[1].battle.push(inst(10, &["T-O11"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(!options.contains(&10), "an 11000 foe is over the 10000 cap");
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 11000 foe survives"
        );
        assert_eq!(
            c.cant_play_from_trash_by_effect,
            Some(1),
            "the lock still lands"
        );
    }
}
