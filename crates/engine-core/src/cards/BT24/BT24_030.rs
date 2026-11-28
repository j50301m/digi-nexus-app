//! BT24-030 Neptunemon（ネプトゥーンモン） — Digimon / Blue+Black / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Blue/Black Lv.5: Cost 4 (dual-colour line — §4-24: TWO single-colour lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Aqua] or [Sea Animal] in any trait or
//!     w/[TS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if your opponent has 2 or more Digimon, reduce the play
//!     cost by 5.
//!   [On Play] [When Digivolving] Return all of your opponent's Digimon with the fewest
//!     digivolution cards to the bottom of the deck.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, it may unsuspend.
//!   [All Turns] When any of your Digimon with the [TS] trait or [Aqua] or [Sea Animal] in any
//!     of their traits would leave the battle area by your opponent's effects, by suspending
//!     this Digimon, they don't leave.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited] (none) / [Security] (none)
//! Q5610: when multiple qualifying Digimon would leave simultaneously, this effect prevents all of them.

use crate::card_query::catalog::bt24_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_030::RESCUE_GATE;
use crate::decision::prompt::catalog::bt24_030::UNSUSPEND_GATE;

/// The special-condition source predicate: 「特徴に「水棲」を含むLv.5/特徴に「TS」を持つLv.5」.
fn lv5_aqua_sea_or_ts(d: &LiveCard<'_>) -> bool {
    d.is_level(5)
        && (d.matches_trait(&query::TRAIT_EXACT_TS)
            || has_aqua_trait(
                d,
                &crate::card_query::catalog::bt24_030::TRAIT_CONTAINS_AQUA_SEA_ANIMAL,
            ))
}

/// The opponent's battle-area Digimon count.
fn opponent_digimon_count<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
) -> usize {
    let registry = registry.read_registry();

    let opp = 1 - controller;
    game.battle(opp)
        .filter(|i| top_card_def(game, registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .count()
}

/// "When this card would be played, if your opponent has 2 or more Digimon, reduce the play
/// cost by 5."
fn play_discount_two_opp_digimon(pctx: &PersistentCtx) -> i32 {
    if opponent_digimon_count(pctx.game, pctx.registry, pctx.controller) >= 2 {
        5
    } else {
        0
    }
}

/// `[On Play]`/`[When Digivolving]`: return ALL of the opponent's Digimon tied at the FEWEST
/// digivolution cards to the bottom of the deck (mass — no choice).
fn return_fewest_dv(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let opp_digimon: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_digimon()))
        .map(|i| i.iid())
        .collect();
    let Some(min_count) = opp_digimon
        .iter()
        .map(|iid| digivolution_card_count(ctx.game, iid))
        .min()
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon
    };
    let ops = Simultaneous::ReturnToDeck {
        targets: opp_digimon
            .into_iter()
            .filter(|iid| digivolution_card_count(ctx.game, iid) == min_count)
            .collect(),
        top: false,
    }
    .into_ops();
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns][OPT]` (`When::WhenSuspended`, self): when this Digimon suspends, it may
/// unsuspend.
fn on_suspend_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "this Digimon"
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

/// `[All Turns]` (`When::WouldLeaveBoard`): your [TS]/[Aqua]/[Sea Animal] Digimon would leave by
/// the opponent's effects → by suspending this Digimon, it doesn't leave.
static WOULD_LEAVE_RESCUE_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                m.by_player == Some(1 - ctx.controller)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && d.is_digimon
                            && (d.matches_trait(&query::TRAIT_EXACT_TS)
                                || d.matches_trait(&query::TRAIT_CONTAINS_AQUA_SEA_ANIMAL))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RESCUE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static WOULD_LEAVE_RESCUE_STAGES: EffectStage = WOULD_LEAVE_RESCUE_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT24-030",
    name: "ネプトゥーンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Blue/Black Lv.5: Cost 4 — the §4-24 dual-colour requirement = two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] Lv.5 w/[Aqua]|[Sea Animal] in any trait or w/[TS]: Cost 3.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: None,
        from_pred: Some(lv5_aqua_sea_or_ts),
        cost: 3,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["水棲型"],
    play_cost_mods: &[PlayCostMod {
        reduction: play_discount_two_opp_digimon,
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
                "[On Play] [When Digivolving] Return all of your opponent's Digimon with the fewest digivolution cards to the bottom of the deck.",
                "【登場時】【進化時】最も進化元枚数が少ない相手のデジモン全てをデッキの下に戻す。",
                "【登場時】【進化時】將對方進化元卡張數最少的數碼寶貝全數放回卡組下面。",
                "【登场时】【进化时】将对方所有进化源张数最少的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, it may unsuspend.",
                "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon with the [TS] trait or [Aqua] or [Sea Animal] in any of their traits would leave the battle area by your opponent's effects, by suspending this Digimon, they don't leave.",
                "【お互いのターン】特徴に「水棲」を含むか特徴に「TS」を持つ自分のデジモンが相手の効果でバトルエリアを離れるとき、このデジモンをレストさせることで、離れない。",
                "【雙方回合】我方含有「水棲」特徵或擁有「TS」特徵的數碼寶貝因對方的效果即將離開戰鬥區時，使此數碼寶貝休息，即不會離開。",
                "【双方的回合】当我方特征中包含“水栖”或拥有“TS”特征的数码宝贝因对方效果将要离开战斗区时，可将此数码宝贝转换为休息状态，并使其不会离开。",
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
                run: |ctx| return_fewest_dv(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_fewest_dv(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [All Turns] [Once Per Turn]
                condition: None,
                run: |ctx| on_suspend_may_unsuspend(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_RESCUE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPPA: CardDef = CardDef {
        number: "T-OPA",
        name: "Oppamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [TS] Digimon of ours (the rescue subject).
    static MYTS: CardDef = CardDef {
        number: "T-MTS",
        name: "Mytsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // An opponent Digimon whose [On Play] deletes our iid-1 Digimon (drives the would-leave).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Blue Lv.5 digivolve target for the printed line (cost 4).
    static HOST5: CardDef = CardDef {
        number: "T-HOST5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // The would-be-played reduction: with 2 opponent Digimon the play costs 12 − 5 = 7; the
    // [On Play] then bounces BOTH (tied at 0 digivolution cards).
    #[test]
    fn play_discount_and_mass_return_fewest() {
        let reg = Registry::new(vec![&CARD, &OPPA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-OPA"], false)); // 0 dv cards
        g.players[1].battle.push(inst(2, &["T-OPA"], false)); // 0 dv cards
        g.players[0].hand = vec!["BT24-030".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, 1, "play cost 12 − 5 = 7 paid (8 → 1)");
        assert!(
            c.players[1].battle.is_empty(),
            "both tied-at-fewest Digimon returned"
        );
        assert_eq!(c.players[1].deck.len(), 2, "both went to the deck bottom");
    }

    // With fewer than 2 opponent Digimon the full cost is paid, and only the Digimon tied at
    // the MINIMUM count is returned (the stacked one stays).
    #[test]
    fn full_cost_and_only_fewest_returned() {
        let reg = Registry::new(vec![&CARD, &OPPA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 30;
        g.players[1]
            .battle
            .push(inst(1, &["T-FILL", "T-OPA"], false)); // 1 dv card
        g.players[0].hand = vec!["BT24-030".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, 0, "only 1 opponent Digimon → full cost 12 paid");
        assert!(
            c.players[1].battle.is_empty(),
            "the single Digimon IS the fewest — returned"
        );
    }

    // [All Turns][OPT]: attacking suspends Neptunemon → it may unsuspend (answer yes) → after
    // the attack it stands.
    #[test]
    fn on_suspend_unsuspends_during_attack() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-030"], false));
        g.players[1].security = vec!["T-FILL".into()]; // DP 1000 < 12000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Neptunemon unsuspended itself after the attack-declaration suspend"
        );
    }

    // [All Turns]: the opponent's effect would delete our [TS] Digimon → by suspending
    // Neptunemon, it doesn't leave.
    #[test]
    fn rescues_ts_digimon_from_opponent_effect() {
        let reg = Registry::new(vec![&CARD, &MYTS, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — they play the deleter
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p1 side
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MTS"], false)); // the delete target (iid 1)
        g.players[0].battle.push(inst(2, &["BT24-030"], false)); // the rescuer
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Yes ONLY to the rescue gate — the cost suspend re-raises the [All Turns][OPT]
            // "may unsuspend" gate, which must be declined to observe the paid cost.
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = e.answer_choice(Answer::Bool(label.as_ref() == Some(&RESCUE_GATE)));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the [TS] Digimon did not leave"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "Neptunemon paid the suspend cost"
        );
    }

    // Regression (D4/Q5610): TWO [TS] Digimon leaving in ONE op batch are BOTH saved by
    // a single suspend ("affects all Digimon without having to choose them"). Revert to
    // `Replace::PreventLeave` (no covered re-run) → only the first is saved (the suspend cost is
    // unpayable for the second) → this fails.
    #[test]
    fn one_suspend_saves_all_simultaneous_ts_leavers() {
        // The opponent's [On Play]: delete BOTH our [TS] Digimon in one op batch.
        static MASS_DELETER: CardDef = CardDef {
            number: "T-MDEL",
            name: "Massdeletemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(1),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(
                            crate::SimultaneousData::Delete {
                                targets: vec![
                                    ctx.game.test_reference(1),
                                    ctx.game.test_reference(3),
                                ],
                            }
                            .into_ops(),
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MYTS, &MASS_DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — they play the mass deleter
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MTS"], false)); // qualifier A
        g.players[0].battle.push(inst(3, &["T-MTS"], false)); // qualifier B
        g.players[0].battle.push(inst(2, &["BT24-030"], false)); // the rescuer
        g.players[1].hand = vec!["T-MDEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            // Yes ONLY to the rescue gate; decline the post-suspend "may unsuspend" gate so the
            // paid cost stays observable.
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(label.as_ref() == Some(&RESCUE_GATE))),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1)
                && c.players[0].battle.iter().any(|i| i.iid == 3),
            "ONE activation saved BOTH simultaneously-leaving [TS] Digimon (Q5610)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "Neptunemon paid the suspend cost exactly once"
        );
    }

    // A SUSPENDED Neptunemon can't pay — the deletion goes through (§15-7-2 unpayable cost).
    #[test]
    fn no_rescue_while_suspended() {
        let reg = Registry::new(vec![&CARD, &MYTS, &DELETER, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MTS"], false));
        g.players[0].battle.push(inst(2, &["BT24-030"], true)); // already suspended
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "no payable cost → the [TS] Digimon was deleted"
        );
    }

    // Static shape: OR-split dual lines + the special predicate line + (Rule) Aquatic.
    #[test]
    fn static_shape() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 4)
        );
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        assert!(
            test_base_traits(&CARD).any(|t| t == "水棲型"),
            "(Rule) [Aquatic]"
        );
        // The special-line predicate: a Lv.5 [Aquabeast] (substring) or [TS] source qualifies.
        assert!(lv5_aqua_sea_or_ts(&LiveCard::loose(&CardDef {
            level: CardNumber::new(5),
            traits: &[crate::TypeTrait::AQUABEAST],
            ..CardDef::EMPTY
        })));
        assert!(!lv5_aqua_sea_or_ts(&LiveCard::loose(&CardDef {
            level: CardNumber::new(4),
            traits: &[crate::TypeTrait::TS],
            ..CardDef::EMPTY
        })));
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Neptunemon returns ALL opponent Digimon tied at the fewest digivolution cards.
    #[test]
    fn when_digivolving_mass_returns_fewest() {
        let reg = Registry::new(vec![&CARD, &HOST5, &OPPA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST5"], false));
        g.players[0].hand = vec!["BT24-030".into()];
        g.players[1].battle.push(inst(2, &["T-OPA"], false)); // 0 dv cards
        g.players[1].battle.push(inst(3, &["T-OPA"], false)); // 0 dv cards
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "both tied-at-fewest Digimon returned"
        );
        assert_eq!(c.players[1].deck.len(), 2, "both went to the deck bottom");
    }
}
