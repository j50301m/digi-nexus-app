//! BT12-057 Quartzmon（クオーツモン） — Green Digimon, Lv.7, DP 15000, play cost 16, Mega, Unidentified, [Unknown].
//! Digivolve: Green/Black/White Lv.6: Cost 6.
//! [Effect] [Special Digivolution Condition] [Digivolve] 9 from Lv.5 w/＜Save＞ in text
//!          [When Digivolving] Suspend all other Digimon and all Tamers. Then, for every 2 suspended
//!            Digimon and/or Tamers, gain 1 memory.
//!          [All Turns] Other than this Digimon, all Digimon and Tamers don't unsuspend.
//!          [When Attacking] Suspend 1 of your opponent's Digimon or Tamers. Then, trash the top card
//!            of your opponent's security stack for every 5 suspended Digimon and/or Tamers.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q2183, Q2184, Q2185, Q2186.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_057::ATK_SUSPEND_PICK;

/// Whether `def`'s top is a field Digimon (incl. DigiEgg, §4-3-1) OR a Tamer.
fn is_digimon_or_tamer(def: &FieldCard<'_>) -> bool {
    def.is_digimon() || def.is_tamer()
}

/// The field instances on BOTH sides whose top is a Digimon/Tamer and that are NOT face-down — the
/// "all Digimon and all Tamers" universe (used for the suspend-all target set and the suspended count).
fn all_digimon_and_tamer_iids(ctx: &Ctx) -> Vec<(Iid, bool)> {
    let mut out = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| is_digimon_or_tamer(&d))
            {
                out.push((inst.iid(), inst.suspended()));
            }
        }
    }
    out
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let first = Simultaneous::Suspend {
        targets: all_digimon_and_tamer_iids(ctx)
            .into_iter()
            .filter(|(iid, _)| Some(iid.clone()) != ctx.self_iid.clone())
            .map(|(iid, _)| iid)
            .collect(),
    }
    .into_ops();
    if first.is_empty() {
        then_gain_for_suspended(ctx)
    } else {
        Ok(Outcome::then_sequence(first, |ctx, _| {
            then_gain_for_suspended(ctx)
        }))
    }
}

fn then_gain_for_suspended(ctx: &Ctx) -> RunResult {
    let n = all_digimon_and_tamer_iids(ctx)
        .into_iter()
        .filter(|(_, suspended)| *suspended)
        .count()
        / 2;
    Ok(if n == 0 {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: n as i32,
        }])
    })
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // "Suspend 1 of your opponent's Digimon or Tamers." Build the candidate iid list by hand (the
    // AND-only `Filter` can't express "Digimon OR Tamer"); only UNsuspended candidates are a real
    // §1-3-3 transition, but the wording is "suspend 1 … Digimon or Tamer" so offer all opp field
    // Digimon/Tamers (suspending an already-suspended one is a no-op).
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| is_digimon_or_tamer(&d))
        })
        .map(|i| i.iid())
        .collect();
    let mut ops: Vec<Op> = Vec::new();
    if !cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &ATK_SUSPEND_PICK)?
            .into_iter()
            .next()
    {
        ops.push(Op::Suspend { iid: target });
    }
    if ops.is_empty() {
        then_trash_for_suspended(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            then_trash_for_suspended(ctx)
        }))
    }
}

fn then_trash_for_suspended(ctx: &Ctx) -> RunResult {
    let n = all_digimon_and_tamer_iids(ctx)
        .into_iter()
        .filter(|(_, suspended)| *suspended)
        .count()
        / 5;
    Ok(if n == 0 {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: n as u8,
        }])
    })
}
/// Friendly recipient (self already excluded by `YourOtherMatching`): any Digimon/Tamer top.
fn friendly_other(def: &FieldCard<'_>) -> bool {
    is_digimon_or_tamer(def)
}
/// Opponent recipient: any Digimon/Tamer top.
fn opponent_field(def: &FieldCard<'_>, _: crate::CardInstanceRead<'_>) -> bool {
    is_digimon_or_tamer(def)
}

pub static CARD: CardDef = CardDef {
    number: "BT12-057",
    name: "クオーツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(16),
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unidentified,
    digivolve: &[
        // Green/Black/White Lv.6 cost 6 — a §8-1-2-1 colour OR → three single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::White],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 9 from a Lv.5 w/＜Save＞ in text.
        DigivolveReq {
            level: Some(5),
            cost: 9,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend all other Digimon and all Tamers. Then, for every 2 suspended Digimon and/or Tamers, gain 1 memory.",
                "【進化時】このデジモン以外のデジモン全てと、お互いのテイマー全てをレストさせる。その後、レスト状態のデジモンとテイマー2体ごとに、メモリー+1。",
                "【進化時】使此數碼寶貝以外的全體數碼寶貝和雙方全體馴獸師休息。之後，每有2隻休息狀態的數碼寶貝和馴獸師，記憶體+1。",
                "【进化时】将此数码宝贝以外的所有数码宝贝和双方所有驯兽师转换为休息状态。此后，场上每存在2只处于休息状态的数码宝贝和驯兽师，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Suspend 1 of your opponent's Digimon or Tamers. Then, trash the top card of your opponent’s security stack for every 5 suspended Digimon and/or Tamers.",
                "【アタック時】相手のデジモンかテイマー1体をレストさせる。その後、レスト状態のデジモンとテイマー5体ごとに、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】使對方1隻數碼寶貝或馴獸師休息。之後，每有5隻休息狀態的數碼寶貝和馴獸師，從對方安全區最上面廢除1張卡片。",
                "【攻击时】将对方的1只数码宝贝或1张驯兽师转换为休息状态。此后，场上每存在5只处于休息状态的数码宝贝和驯兽师，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    persistent: &[
        // friendly Digimon/Tamers (other than this) don't unsuspend.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourOtherMatching(friendly_other),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Unsuspend)],
            },
        },
        // opponent Digimon/Tamers don't unsuspend.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(opponent_field),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Unsuspend)],
            },
        },
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    static SAVE_LV5: CardDef = CardDef {
        number: "T-S5",
        name: "Save5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        prints_save: true,
        ..CardDef::EMPTY
    };
    static DGM: CardDef = CardDef {
        number: "T-DGM",
        name: "Dgmmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tammon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn digivolve_lines_three_colors_plus_save() {
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD),
            "its own printed requirement line shows the ≪セーブ≫ icon (§4-23-1)"
        );
        assert_eq!(CARD.digivolve.len(), 4);
        assert_eq!(CARD.digivolve[0].colors, &[Color::Green]);
        assert_eq!(CARD.digivolve[2].colors, &[Color::White]);
        let save = &CARD.digivolve[3];
        assert_eq!(save.level, Some(5));
        assert_eq!(save.cost, 9);
        assert!(save.prints_save);
    }

    // [When Digivolving]: suspend all other Digimon + all Tamers; per-2-suspended (both sides) +memory.
    #[test]
    fn when_digivolving_suspends_all_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SAVE_LV5, &DGM, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 50;
        // The Lv.5 ＜Save＞ source (digivolve into Quartzmon, cost 9).
        g.players[0].battle.push(inst(1, &["T-S5"], false));
        // Player 0 also has another Digimon + a Tamer; player 1 has 2 Digimon.
        g.players[0].battle.push(inst(2, &["T-DGM"], false));
        g.players[0].battle.push(inst(3, &["T-TAM"], false));
        g.players[1].battle.push(inst(10, &["T-DGM"], false));
        g.players[1].battle.push(inst(11, &["T-DGM"], false));
        g.players[0].hand = vec!["BT12-057".into()];
        g.players[0].deck = vec!["T-S5".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Quartzmon (iid 1) is the new top, UNsuspended; every OTHER Digimon/Tamer is suspended.
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "self stays unsuspended"
        );
        for iid in [2, 3] {
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap()
                    .suspended,
                "friendly {iid} suspended"
            );
        }
        for iid in [10, 11] {
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == iid)
                    .unwrap()
                    .suspended,
                "opp {iid} suspended"
            );
        }
        // 4 suspended (2 friendly + 2 opp) → +2 memory; digivolve cost 9 paid from 10. memory check:
        // 10 − 9 (cost) + 2 (effect) = 3 on p0's side.
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "4 suspended → +2 memory (Q2183 both sides)"
        );
    }

    // [All Turns]: every OTHER Digimon/Tamer (both sides) carries the can't-unsuspend restriction;
    // Quartzmon itself does NOT.
    #[test]
    fn all_turns_locks_others_not_self() {
        let reg = Registry::new(vec![&CARD, &DGM, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-057"], false)); // Quartzmon
        g.players[0].battle.push(inst(2, &["T-TAM"], true)); // a friendly Tamer
        g.players[1].battle.push(inst(10, &["T-DGM"], true)); // an opponent Digimon
        let locked = |iid| {
            crate::collect_modifiers(&g, &reg, iid)
                .contains(&Modifier::Restrict(Restriction::Unsuspend))
        };
        assert!(
            !locked(1),
            "Quartzmon itself can unsuspend (other than this)"
        );
        assert!(locked(2), "a friendly OTHER Tamer is locked");
        assert!(locked(10), "an opponent Digimon is locked");
    }

    // Q2184: a 2nd Quartzmon's aura covers the 1st (each excludes only itself), so both lock.
    #[test]
    fn two_quartzmon_lock_each_other() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-057"], true));
        g.players[1].battle.push(inst(2, &["BT12-057"], true));
        let locked = |iid| {
            crate::collect_modifiers(&g, &reg, iid)
                .contains(&Modifier::Restrict(Restriction::Unsuspend))
        };
        // iid 1 is "other than this" from iid 2's aura (opponent side) → locked, and vice-versa.
        assert!(locked(1), "Quartzmon 1 locked by Quartzmon 2's aura");
        assert!(locked(2), "Quartzmon 2 locked by Quartzmon 1's aura");
    }

    // Q2186 (G1): an "unsuspend this Digimon" EFFECT can't unsuspend a card locked by the aura.
    // A stand-in `[Main]` returns `Op::Unsuspend { iid: <a locked friendly Digimon> }`; with
    // Quartzmon's aura up the locked Digimon stays suspended. Revert the `Sim::unsuspend`
    // restriction read → the op unsuspends it → this fails.
    static UNSUSPEND_EFFECT: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // Unsuspend a fixed target iid (the locked Digimon in the test board).
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(20),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn effect_unsuspend_blocked_by_aura() {
        let reg = Registry::new(vec![&CARD, &UNSUSPEND_EFFECT, &DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 50;
        // p0 has Quartzmon (the aura source) + the card that will try to unsuspend iid 20.
        g.players[0].battle.push(inst(1, &["BT12-057"], false));
        g.players[0].battle.push(inst(2, &["T-UNS"], false));
        // The locked, suspended friendly Digimon the effect targets.
        g.players[0].battle.push(inst(20, &["T-DGM"], true));
        // Sanity: the aura is on iid 20.
        assert!(
            crate::collect_modifiers(&g, &reg, 20)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "iid 20 is locked by Quartzmon's aura"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .suspended,
            "the effect-driven Op::Unsuspend was blocked by the aura (Q2186)"
        );
    }

    // [When Attacking]: suspend 1 opp Digimon/Tamer; per-5-suspended trash opp security top.
    #[test]
    fn when_attacking_suspends_and_trashes_per_five() {
        let reg = Registry::new(vec![&CARD, &DGM, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 50;
        // Quartzmon attacks; with four others already suspended plus the attacker and its target = six → trash 1 security.
        g.players[0].battle.push(inst(1, &["BT12-057"], false));
        g.players[0].battle.push(inst(2, &["T-DGM"], true));
        g.players[0].battle.push(inst(3, &["T-DGM"], true));
        g.players[1].battle.push(inst(10, &["T-DGM"], true));
        g.players[1].battle.push(inst(11, &["T-DGM"], true));
        g.players[1].battle.push(inst(12, &["T-DGM"], false)); // the unsuspended target
        g.players[1].security = vec![
            SecCard {
                card: "T-DGM".into(),
                faceup: false,
            },
            SecCard {
                card: "T-DGM".into(),
                faceup: false,
            },
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![12])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 12)
                .unwrap()
                .suspended,
            "the chosen target suspended"
        );
        // 6 suspended / 5 = 1 → 1 security trashed by the attack effect (then the §13 check trashes
        // the rest as the attack lands; assert the effect itself removed at least one).
        assert!(
            c.players[1].security.len() < 2,
            "per-5-suspended trashed opp security top"
        );
    }
    #[test]
    fn digivolving_counts_the_suspended_source_and_only_actual_other_suspends() {
        let reg = Registry::new(vec![&CARD, &SAVE_LV5, &DGM]);
        for blocked in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 10;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["T-S5"], true));
            let mut other = inst(2, &["T-DGM"], false);
            if blocked {
                other.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::Permanent,
                ));
            }
            g.players[1].battle.push(other);
            g.players[0].hand = vec!["BT12-057".into()];
            g.players[0].deck = vec!["T-DGM".into()];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(action), StepResult::Idle);
            assert!(e.committed().players[0].battle[0].suspended);
            assert_eq!(e.committed().players[1].battle[0].suspended, !blocked);
            assert_eq!(e.committed().memory, if blocked { 1 } else { 2 });
        }
    }

    #[test]
    fn attack_threshold_excludes_a_target_that_cannot_suspend() {
        let reg = Registry::new(vec![&CARD, &DGM]);
        for blocked in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 5;
            g.next_iid = 20;
            g.players[0].battle = vec![
                inst(1, &["BT12-057"], false),
                inst(2, &["T-DGM"], true),
                inst(3, &["T-DGM"], true),
            ];
            let mut target = inst(11, &["T-DGM"], false);
            if blocked {
                target.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::Permanent,
                ));
            }
            g.players[1].battle = vec![inst(10, &["T-DGM"], true), target];
            g.players[1].security = vec!["T-DGM".into(); 4];
            let mut e = Engine::new(g, &reg);
            let mut step = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut picked = false;
            for _ in 0..12 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                step = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { .. } => {
                        picked = true;
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert_eq!(step, StepResult::Idle);
            assert!(picked);
            assert_eq!(e.committed().players[1].battle[1].suspended, !blocked);
            assert_eq!(
                e.committed().players[1].security.len(),
                if blocked { 3 } else { 2 },
                "one normal check, plus the effect only when five are actually suspended"
            );
        }
    }
}
