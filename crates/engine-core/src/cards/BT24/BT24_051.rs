//! BT24-051 Merukimon（メルクリモン） — Digimon / Green·Blue / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Green·Blue Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Beastkin]/[TS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if there are 3 or more Digimon, reduce the play cost by 5.
//!   [On Play] [When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Then, 1 of your
//!     Digimon may get +5000 DP for the turn and attack your opponent's Digimon.
//!   [When Digivolving] [When Attacking] [Once Per Turn] 1 of your Digimon may unsuspend.
//!   [Your Turn] All of your [Iliad] trait Digimon gain ＜Rush＞ and ＜Piercing＞.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q5641.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_051::SUSPEND_PICK;

use crate::decision::prompt::catalog::bt24_051::PUMP_PICK;
use crate::decision::prompt::catalog::bt24_051::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt24_051::UNSUSPEND_PICK;

/// The opponent's battle-area Digimon + Tamers (the card-type OR the AND-only `Filter` can't
/// express).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: suspend up to 2 opponent Digimon-or-Tamers; then 1 of your
/// Digimon may take +5000 DP and be forced to attack an opponent's Digimon (Q5641).
fn suspend_then_pump_attack(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend 2 of your opponent's Digimon or Tamers." (up to 2 — a mass pick, no yes/no gate.)
    let pool = opponent_digimon_or_tamers(ctx);
    let want = u8::try_from(pool.len().min(2)).unwrap_or(2);
    if want > 0 {
        let batch_targets = ctx.pick_from_iids_prompt(pool, want, want, &SUSPEND_PICK)?;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        // "Then, 1 of your Digimon MAY get +5000 DP … and attack." — one optional decision; taking the
        // DP obliges the attack (Q5641), so the pump + the forced attack ride together.
        let mine = ctx.all_digimons(Filter::your_digimon());
        if !mine.is_empty()
            && let Some(target) = ctx
                .pick_from_iids_prompt(mine, 0, 1, &PUMP_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::ModifyDp {
                iid: target.clone(),
                delta: 5000,
                duration: Duration::ThisTurn,
            });
            ops.push(Op::ForceAttack {
                attacker: target,
                end_of_turn: false,
                suspend: true,
                digimon_only: true, // "attack your opponent's Digimon" (never the player)
            });
        }
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

/// `[When Digivolving][When Attacking][OPT]`: 1 of your Digimon may unsuspend.
fn may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let mine = ctx.all_digimons(Filter::your_digimon());
    if mine.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(mine, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn]` recipients: your [Iliad] trait Digimon (Merukimon itself included).
fn iliad_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt24_051::TRAIT_EXACT_1.matches(&d)
}
pub static CARD: CardDef = CardDef {
    number: "BT24-051",
    name: "メルクリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Beastkin]/[TS] trait: Cost 3 (two trait lines).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["獣人型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    play_cost_mods: &[PlayCostMod {
        reduction: three_or_more_digimon_discount,
    }],
    effect_texts: &[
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
                "[On Play] [When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Then, 1 of your Digimon may get +5000 DP for the turn and attack your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン/テイマー2体をレストさせる。その後、ターン終了まで、自分のデジモン1体をDP+5000し、相手のデジモンにアタックできる。",
                "【登場時】【進化時】使對方2隻數碼寶貝/馴獸師休息。之後，在回合結束前，我方1隻數碼寶貝的DP值+5000、可以攻擊對方的數碼寶貝。",
                "【登场时】【进化时】将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到回合结束为止，我方的1只数码宝贝可以DP+5000，并攻击对方的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] 1 of your Digimon may unsuspend.",
                "【進化時】【アタック時】[ターンに1回]自分のデジモン1体をアクティブにできる。",
                "【進化時】【攻擊時】［每回合1次］我方1隻數碼寶貝可置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可以将我方的1只数码宝贝转换为活跃状态。",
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
                run: |ctx| suspend_then_pump_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_pump_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| may_unsuspend(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(iliad_digimon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Rush),
                Modifier::Keyword(Property::Piercing),
            ],
        },
    }],
    ..CardDef::EMPTY
};

/// Would-be-played: -5 while there are 3 or more Digimon on the field (both sides combined).
fn three_or_more_digimon_discount(pctx: &PersistentCtx) -> i32 {
    let count: usize = (0..2)
        .flat_map(|p| pctx.game.battle(p))
        .filter(|i| top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .count();
    if count >= 3 { 5 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    static OPPMON: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPPTAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ILIAD: CardDef = CardDef {
        number: "T-ILI",
        name: "Iliadmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static PLAIN5: CardDef = CardDef {
        number: "T-P5",
        name: "Plainfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // [On Play]: suspend 2 opponent Digimon-or-Tamers, then a chosen own Digimon takes +5000 DP and
    // is FORCED to attack an opponent Digimon (Q5641 — mandatory, deletes the weak suspended one).
    #[test]
    fn on_play_suspends_two_then_pumps_and_force_attacks() {
        let reg = Registry::new(vec![&CARD, &OPPMON, &OPPTAMER, &PLAIN5]);
        let mut g = game();
        // The attacker: a 7000-DP own Digimon (not summoning-sick) that will battle the opp Digimon.
        g.players[0].battle.push(inst(1, &["T-P5"], false));
        g.players[0].hand = vec!["BT24-051".into()];
        g.players[0].battle.push(inst(2, &["T-P5"], false));
        // Three existing Digimon qualify for the reduction.
        g.players[0].deck = vec!["T-P5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended DP-4000 target
        g.players[1].battle.push(inst(11, &["T-OTAM"], false)); // a Tamer (suspendable)
        g.players[1].security = vec![SecCard::down("T-OPP".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().expect("d").prompt.label.as_ref() == Some(&PUMP_PICK) {
                assert!(
                    e.game().players[1]
                        .battle
                        .iter()
                        .any(|i| i.iid == 11 && i.suspended)
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The suspend pick: choose the opp Digimon (10) + the Tamer (11).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // take the pump+attack
                // The pump pick: only own Digimon (1). ForceAttack has a single Digimon target (10).
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 11 && i.suspended),
            "the Tamer suspended"
        );
        // The forced attack battled the DP-4000 suspended Digimon (10) with the +5000-pumped DP-7000
        // attacker (12000 vs 4000) → the opponent Digimon is deleted; the player security is untouched.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the forced attack deleted the opp Digimon"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "the player was never attacked (Digimon-only)"
        );
        assert_eq!(c.memory, 3, "play cost 12 - 5 = 7");
    }

    // Declining the pump gate: no DP, no attack.
    #[test]
    fn declining_the_pump_does_not_attack() {
        let reg = Registry::new(vec![&CARD, &OPPMON, &PLAIN5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-P5"], false));
        g.players[0].hand = vec!["BT24-051".into()];
        g.players[0].deck = vec!["T-P5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].security = vec![SecCard::down("T-OPP".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the pump/attack
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no attack — the opp Digimon survives"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the own Digimon did not attack (not suspended)"
        );
    }

    // [When Digivolving][When Attacking][OPT]: 1 of your Digimon may unsuspend.
    #[test]
    fn combined_box_unsuspends_one_of_yours() {
        let reg = Registry::new(vec![&CARD, &PLAIN5]);
        let mut g = game();
        // Merukimon on top of a Lv.5 base (a valid digivolve trigger source).
        g.players[0].battle.push(inst(1, &["T-P5"], true)); // suspended — the unsuspend target
        g.players[0].hand = vec!["BT24-051".into()];
        g.players[0].deck = vec!["T-P5".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Digivolve Merukimon onto the base (fires [When Digivolving] + the combined box).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // digivolve line pick
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && !i.suspended),
            "the combined box unsuspended the Digimon"
        );
    }

    // [Your Turn]: your [Iliad] Digimon gain ＜Rush＞ + ＜Piercing＞.
    #[test]
    fn iliad_gain_rush_piercing_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &ILIAD, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-051"], false)); // Merukimon (has [Iliad])
        g.players[0].battle.push(inst(2, &["T-ILI"], false)); // an [Iliad] Digimon
        g.players[0].battle.push(inst(3, &["T-P5"], false)); // a non-[Iliad] Digimon
        for iid in [1, 2] {
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Rush),
                "{iid} gains ＜Rush＞"
            );
            assert!(
                crate::has_keyword(&g, &reg, iid, Property::Piercing),
                "{iid} gains ＜Piercing＞"
            );
        }
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Rush),
            "a non-[Iliad] Digimon does not"
        );
        // On the opponent's turn the grant is off.
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Rush),
            "[Your Turn] only"
        );
    }

    // `play_cost_mods`, actually charged: −5 while 3+ Digimon are already on the field. Asserted on
    // memory after a real play, not by calling `three_or_more_digimon_discount` and agreeing with it.
    #[test]
    fn play_cost_is_reduced_by_a_crowded_field() {
        static CROWD: CardDef = CardDef {
            number: "T-CROWD",
            name: "Crowdmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CROWD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT24-051".into()];
        for iid in 1..=3 {
            g.players[0].battle.push(inst(iid, &["T-CROWD"], false));
        }
        // The opponent has nothing to suspend, so the [On Play] body reduces to its optional
        // "1 of your Digimon may attack" gate — declined, leaving the cost as the only measurement.
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![])],
        );
        assert_eq!(e.committed().memory, 10 - (12 - 5), "printed 12 − 5 paid");
    }

    // Negative: with fewer than 3 Digimon on the field the printed condition is not met and the
    // full cost is paid. Without this, deleting the `count >= 3` test leaves this file green.
    #[test]
    fn play_cost_is_full_on_an_empty_field() {
        static CROWD2: CardDef = CardDef {
            number: "T-CROWD2",
            name: "Crowdmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CROWD2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT24-051".into()];
        for iid in 1..=2 {
            g.players[0].battle.push(inst(iid, &["T-CROWD2"], false));
        }
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![])],
        );
        assert_eq!(
            e.committed().memory,
            10 - 12,
            "2 Digimon is not 3 — printed 12 paid"
        );
    }
}
