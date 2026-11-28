//! AD1-016 ShineGreymon（シャイングレイモン） — Digimon / Yellow·Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Light Dragon]/[DATA SQUAD] / SR.
//! Digivolve (standard): Yellow·Red Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[RizeGreymon] in name or w/[DATA SQUAD] trait: Cost 3
//! [Effect]
//!   ＜Alliance＞ ＜Blocker＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 [Marcus Damon] from your
//!     hand or trash without paying the cost. Then, to 1 of your opponent's Digimon, give -3000 DP
//!     for each of your Digimon and Tamers until their turn ends.
//!   [All Turns] [Once Per Turn] When any of your [Marcus Damon]s are played or suspend, you may
//!     delete 1 of your opponent's Digimon with as much or less DP as this Digimon.
//! [Inherited Effect] (none)
//! [Security] (none)
//! Q&A: (no official Q&A for this card)
//!
//! References: §15-14-1, §2-3-1-2.

use crate::card_query::catalog::ad1_016 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_016::DEBUFF_PICK;
use crate::decision::prompt::catalog::ad1_016::DELETE_GATE;
use crate::decision::prompt::catalog::ad1_016::DELETE_PICK;

/// `[Marcus Damon]` — the §2-3-1-2 bare-bracket EXACT name, alias-aware (`name_is`: AD1-021's
/// "(Rule) Name: Also treated as [Marcus Damon]" qualifies); playable card types only (§9-1).
fn is_marcus_damon(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && query::PRINTED_1.matches(&d)
}

/// "for each of your Digimon and Tamers" — the controller's face-up battle instances whose top
/// is a field Digimon or a Tamer (one per instance; suspended ones count).
fn your_digimon_and_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count()
}

/// box1 (`[When Digivolving][When Attacking]`, one shared OPT key): optionally free-play 1
/// [Marcus Damon] from hand or trash; THEN (independent of part 1) 1 opponent Digimon gets
/// −3000 DP per your battle Digimon + Tamer until their turn ends, counted after the play.
fn play_marcus_then_mass_debuff(ctx: &Ctx) -> RunResult {
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], is_marcus_damon)? {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            debuff_after_play(ctx)
        })),
        None => debuff_after_play(ctx),
    }
}

fn debuff_after_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let count = your_digimon_and_tamer_count(ctx);
    if count > 0 {
        // Mandatory labeled pick (silently skipped without an opponent Digimon).
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
        {
            ops.push(Op::ModifyDp {
                iid: target,
                delta: (count as i32).saturating_mul(-3000),
                duration: until_their_turn_end(ctx),
            });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// box2 `[All Turns][OPT]` (NEW-2 `When::WhenTamerPlayedOrSuspended` — one key across both
/// halves): when any of YOUR [Marcus Damon]s (effective name, alias-aware) are played or
/// suspend, you may delete 1 opponent Digimon with DP ≤ this Digimon's.
fn marcus_played_or_suspended_delete_trigger(ctx: &Ctx) -> bool {
    match &ctx.event {
        Event::CardsPlayed { .. } => ctx.event.tamer_plays().any(|play| {
            play.player == ctx.controller && ctx.matches_name(&play.iid, &query::PRINTED_1)
        }),
        Event::Suspended { members } => members
            .iter()
            .any(|m| m.owner == ctx.controller && m.facts.matches_name(&query::PRINTED_1)),
        _ => false,
    }
}

fn marcus_played_or_suspended_delete(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dp = ctx.dp(&me);
    // "you may" — labeled gate, offered only with a ≤-DP candidate; declining keeps the OPT key.
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_dp(dp));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DELETE_GATE, |ctx| {
        let Some(victim) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(dp), false, &DELETE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-016",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::LIGHT_DRAGON, crate::TypeTrait::DATA_SQUAD],
    digivolve: &[
        // §4-24: the printed Yellow·Red Lv.5 Cost 4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.5 w/[RizeGreymon] in name (§2-3-1-3 contains) or w/[DATA SQUAD] trait: Cost 3.
        DigivolveReq {
            name: Some("ライズグレイモン"),
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Alliance, Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 [Marcus Damon] from your hand or trash without paying the cost. Then, to 1 of your opponent's Digimon, give -3000 DP for each of your Digimon and Tamers until their turn ends.",
                "【進化時】【アタック時】[ターンに1回]自分の手札/トラッシュから、「大門大」1枚をコストを支払わずに登場できる。その後、相手のターン終了まで、相手のデジモン1体を自分のデジモンとテイマー1体ごとに、DP-3000。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，1張「大門大」不需耗費消耗值即可登場。之後，在對方回合結束前，我方每有1隻數碼寶貝和馴獸師，對方1隻數碼寶貝的DP值-3000。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌/废弃区中，不支付费用登场1张“大门大”。此后，选择对方的1只数码宝贝，直到对方的回合结束为止，我方的场上每存在1只数码宝贝/驯兽师，被选中的数码宝贝DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Marcus Damon]s are played or suspend, you may delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【お互いのターン】[ターンに1回]自分の「大門大」が登場したときかレストしたとき、このデジモンのDP以下の相手のデジモン1体を消滅できる。",
                "【雙方回合】［每回合1次］我方的「大門大」登場時或休息時，可以消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的“大门大”登场时或转换为休息状态时，可以消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| play_marcus_then_mass_debuff(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::WhenTamerPlayedOrSuspended,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: Some(EffectCondition::AtTrigger(
                        marcus_played_or_suspended_delete_trigger,
                    )),
                    run: |ctx| marcus_played_or_suspended_delete(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Tamer that is [Marcus Damon] only through its alias — proves the §A7 name_is path.
    static PAIRT: CardDef = CardDef {
        number: "T-PAIRT",
        name: "Testpair Buddy",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        also_named: &["大門大"],
        ..CardDef::EMPTY
    };
    // A plainly-named [Marcus Damon] Tamer.
    static MARC: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // [Main]: suspend every OWN battle instance (Digimon + Tamers) — drives box2's suspend half.
    static SUSOWN: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let ops = ctx
                        .game
                        .battle(ctx.controller)
                        .map(|i| crate::OpData::Suspend { iid: i.iid() })
                        .collect();
                    Ok(crate::OutcomeData::Sequence(ops))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static O10: CardDef = CardDef {
        number: "T-O10",
        name: "Tenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static O8: CardDef = CardDef {
        number: "T-O8",
        name: "Eightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static O12: CardDef = CardDef {
        number: "T-O12",
        name: "Twelvemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static O13: CardDef = CardDef {
        number: "T-O13",
        name: "Thirteenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static O9: CardDef = CardDef {
        number: "T-O9",
        name: "Ninemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &PAIRT, &MARC, &SUSOWN, &ALLY, &O10, &O8, &O12, &O13, &O9, &FILL,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // box1 [When Attacking]: the alias-named Marcus is free-played from the TRASH, and the
    // "Then" debuff counts your board AFTER that play (this Digimon + the suspended ally + the
    // played Tamer = 3 → −9000, until their turn ends). Playing the Tamer then fires box2's
    // TamerPlayed half (its gate appearing proves the alias-aware instance name check).
    #[test]
    fn box1_attack_plays_marcus_from_trash_then_mass_debuff() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-016"], false));
        // Suspended so the printed ＜Alliance＞ has no legal partner (no extra prompt).
        g.players[0].battle.push(inst(2, &["T-ALY"], true));
        g.players[0].trash = vec!["T-PAIRT".into()];
        g.players[1].battle.push(inst(10, &["T-O10"], false));
        g.players[1].battle.push(inst(11, &["T-O8"], false));
        g.players[1].security = vec!["T-FIL".into(), "T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut seen: Vec<&str> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (e
                    .decision()
                    .unwrap()
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(label.as_ref())
                    == Some(&DELETE_GATE))
            {
                seen.push("box2-gate");
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&DELETE_GATE) => {
                    seen.push("box2-gate");
                    e.answer_choice(Answer::Bool(false)) // keep this test on box1
                }
                // The gated helper's zoned card pick (the sole trash candidate).
                DecisionKind::ChooseCards {
                    options, min: 0, ..
                } => {
                    seen.push("play-pick");
                    assert_eq!(options, vec!["T-PAIRT".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(label.as_ref(), Some(DEBUFF_PICK.text()));
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-PAIRT")),
                        "Marcus is in play before the DP choice"
                    );
                    seen.push("debuff-pick");
                    assert_eq!(options, vec![10, 11]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(
            seen.contains(&"play-pick"),
            "the optional free-play selection was offered"
        );
        assert!(
            seen.contains(&"debuff-pick"),
            "the Then half picked a target"
        );
        assert!(
            seen.contains(&"box2-gate"),
            "playing the alias-named Tamer fired box2's TamerPlayed half"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PAIRT".to_string()]),
            "the [Marcus Damon]-aliased Tamer was played"
        );
        assert!(c.players[0].trash.is_empty(), "it left the trash");
        // The actual board has this Digimon, its ally, and the played Tamer: 3 → −9000.
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "10000 − 3000 × 3 (this Digimon + ally + the played Tamer)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            8000,
            "the unpicked one is untouched"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack still checked security"
        );
    }

    // box0 [When Digivolving]: digivolving via the base Yellow line also fires the shared handler
    // (box #0, not [When Attacking]'s #1 — a fresh game, since they share one OPT key).
    #[test]
    fn box0_when_digivolving_plays_marcus_then_mass_debuff() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5AD16",
            name: "T-SRC5AD16",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &PAIRT, &O10]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5AD16"], false));
        g.players[0].hand = vec!["AD1-016".into()];
        g.players[0].trash = vec!["T-PAIRT".into()];
        g.players[1].battle.push(inst(10, &["T-O10"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),       // the free-play gate
                Answer::Indices(vec![0]), // the sole trash candidate
                Answer::Iids(vec![10]),   // parent Then debuff before the played Tamer's triggers
                Answer::Bool(false),      // box2's TamerPlayed gate
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-PAIRT".to_string()]),
            "the [Marcus Damon]-aliased Tamer was played"
        );
        assert!(c.players[0].trash.is_empty());
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-016"));
    }

    // box2 via the SUSPEND half: a plainly-named [Marcus Damon] suspends → gate → the ≤-DP pick
    // offers ONLY opponents at or below this Digimon's 12000 DP (equal qualifies, 13000 is out).
    #[test]
    fn box2_deletes_leq_dp_when_your_marcus_suspends() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-016"], false));
        g.players[0].battle.push(inst(5, &["T-MARC"], false));
        g.players[0].battle.push(inst(6, &["T-SUS"], false));
        g.players[1].battle.push(inst(10, &["T-O12"], false));
        g.players[1].battle.push(inst(11, &["T-O13"], false));
        g.players[1].battle.push(inst(12, &["T-O9"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 6 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(label.as_ref(), Some(DELETE_GATE.text()));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(label.as_ref(), Some(DELETE_PICK.text()));
                    assert_eq!(
                        options,
                        vec![10, 12],
                        "12000 (equal) and 9000 only — 13000 is out"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 12000 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "13000 > 12000 survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the unpicked one survives"
        );
    }

    // box2 via the PLAY half: playing a [Marcus Damon] from hand fires the same box.
    #[test]
    fn box2_deletes_when_your_marcus_is_played() {
        let reg = registry();
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["AD1-016"], false));
        g.players[0].hand = vec!["T-MARC".into()];
        g.players[1].battle.push(inst(10, &["T-O9"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 9000 was deleted"
        );
        assert_eq!(c.memory, 7, "the Tamer's play cost 3 was paid");
    }

    // §15-14-1 through the NEW-2 union: ONE key across BOTH halves — a play burning the key
    // means a same-turn suspend of that very Marcus must not re-offer the delete.
    #[test]
    fn box2_one_key_across_play_and_suspend_halves() {
        let reg = registry();
        let mut g = base();
        g.memory = 10;
        g.next_iid = 50; // the played Marcus mints iid 50 — SUSOWN then suspends it too
        g.players[0].battle.push(inst(1, &["AD1-016"], false));
        g.players[0].battle.push(inst(6, &["T-SUS"], false));
        g.players[0].hand = vec!["T-MARC".into()];
        g.players[1].battle.push(inst(10, &["T-O9"], false));
        g.players[1].battle.push(inst(12, &["T-O9"], false));
        let mut e = Engine::new(g, &reg);
        // Play the Marcus → the play half fires and the key burns on the delete.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10, 12]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        // Same turn: suspend the board (incl. the played Marcus, iid 50) — the suspend half
        // matches but the ONE key is spent, so no second offer.
        let mut r = e.act(Action::ActivateMain { iid: 6 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&DELETE_GATE) {
                panic!("[Once Per Turn] spans both halves — no second offer");
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 50)
                .is_some_and(|i| i.suspended),
            "the played Marcus did suspend (the half fired, the key blocked it)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "no second delete"
        );
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.dp, 12000);
        assert_eq!(CARD.play_cost, 12);
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "two §4-24 colour lines + two SDC alternative lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ライズグレイモン") && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["セイバーズ"] && r.level == Some(5) && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!((1..2).all(|i| CARD.effects[0].shares_box_with(&CARD.effects[i])));
        assert!(matches!(
            CARD.effects[2].when,
            When::WhenTamerPlayedOrSuspended
        ));
        assert!((CARD.effects[2].uses_per_turn == 1));
        // The alias fixture matches [Marcus Damon] via name_is, not name_contains on the print.
        assert!(test_name_is(&PAIRT, "大門大"));
    }
}
