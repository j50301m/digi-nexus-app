//! BT15-056 Ryudamon（リュウダモン） — Digimon / Black·Green / Lv.3 / DP 2000 / play 3 /
//!   digivolve Black 1 from Lv.2, Green 1 from Lv.2 / Rookie / Vaccine / [Beast]/[X Antibody]/[DigiPolice].
//! [Special Digivolution Condition]
//!   [Digivolve] [Kyokyomon]: Cost 0
//! [Effect]
//!   [Start of Your Main Phase] By placing 1 [Shuu Yulin] from your hand as this Digimon's bottom
//!     digivolution card, this Digimon isn't affected by the effects of your opponent's Digimon until
//!     the end of their turn.
//! [Inherited]
//!   [All Turns][Once Per Turn] When this Digimon becomes suspended, suspend 1 of your opponent's
//!     Digimon or Tamers with a play cost less than or equal to this Digimon's play cost.
//! [Security] (none)
//! Q&A: Q2541 — the "isn't affected by the effects of your opponent's Digimon" also blocks the
//!   [Security] effects of the opponent's Security Digimon (they are Digimon effects).
//!
//! References: §15-7.

use crate::card_query::catalog::bt15_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_056::PLACE_GATE;
use crate::decision::prompt::catalog::bt15_056::SUSPEND_PICK;

/// "[Shuu Yulin]" — name-contains, alias-aware (a Tamer card named Shuu Yulin).
fn is_shuu_yulin(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

static START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: is_shuu_yulin,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&common::CARD_PLACEMENT_PICK),
            host: CostPlacementHost::This,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![me],
                immunity: Immunity::OpponentDigimonEffects,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// Inherited `[All Turns][OPT]` `When::WhenSuspended` (self): when THIS Digimon becomes suspended,
/// suspend 1 opponent Digimon-or-Tamer with play cost ≤ this Digimon's play cost.
fn inherited_on_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Self-trigger: only react to THIS Digimon's own suspend (§4-13 broadcast event).
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    // "this Digimon's play cost" = the carrier's active-top current play cost.
    // Ruling 56 / Q843: with no play cost on this Digimon there is no bound at all — absence is
    // outside the play-cost order, not the value 0.
    let cap =
        top_card_def(ctx.game, ctx.registry, me).map_or(CardNumber::ABSENT, |d| d.play_cost());
    if !cap.exists() {
        return Ok(Outcome::Nothing);
    }
    // Opponent Digimon OR Tamers with play cost ≤ cap. Tamers aren't `Filter::opponent_digimon()`
    // targets, so build the OR-pool over the opponent's battle area (Digimon + Tamer tops).
    let opp = 1 - ctx.controller;
    let mut options: Vec<Iid> = Vec::new();
    {
        for inst in ctx.game.battle(opp) {
            let ok = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(cap));
            if ok {
                options.push(inst.iid());
            }
        }
    }
    if options.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(options, 1, 1, &SUSPEND_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Suspend {
            iid: target.clone(),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT15-056",
    name: "リュウダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Two single-colour OR lines (the dual-colour card digivolves from EITHER colour).
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Kyokyomon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("キョキョモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 [Shuu Yulin] from your hand as this Digimon's bottom digivolution card, this Digimon isn't affected by the effects of your opponent's Digimon until the end of their turn.",
                "【自分のメインフェイズ開始時】自分の手札から、「徐月鈴」1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、このデジモンは相手のデジモンの効果を受けない。",
                "【我方主要階段開始時】從我方手牌中，將1張「徐月鈴」放置到此數碼寶貝的進化元下面，並在對方回合結束前，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张“徐 月铃”置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon becomes suspended, suspend 1 of your opponent's Digimon or Tamers with a play cost less than or equal to this Digimon's play cost.",
                "【お互いのターン】［ターンに1回］このデジモンがレストしたとき、このデジモンの登場コスト以下の相手のデジモン/テイマー1体をレストさせる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，使對方1隻登場消耗值小於等於此數碼寶貝的數碼寶貝/馴獸師休息。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方1只登场费用不高于此数码宝贝登场费用的数码宝贝/驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHUU: CardDef = CardDef {
        number: "T-SHUU",
        name: "徐月鈴",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_DIGI: CardDef = CardDef {
        number: "T-OD",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A buried Ryudamon over a top whose printed play cost is 5 (the inherited cap source).
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: place Shuu Yulin under → SELF gains the opp-Digimon-effect immunity.
    #[test]
    fn start_main_places_shuu_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &SHUU]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main, firing [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-056"]));
        g.players[0].hand = vec!["T-SHUU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // pay the place cost
        }
        let c = e.committed();
        let ry = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            ry.stack_bottom().map(String::as_str),
            Some("T-SHUU"),
            "Shuu Yulin placed at the bottom"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "SELF is unaffected by opponent Digimon effects"
        );
    }

    // inherited [OPT] When this Digimon becomes suspended → suspend an opponent Digimon-or-Tamer with
    // play cost ≤ this Digimon's cost. Driven by an opponent effect that suspends the carrier (iid 1).
    #[test]
    fn inherited_suspends_on_suspend() {
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP5, &OPP_DIGI, &OPP_BIG, &DRIVER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-056", "T-TOP5"]));
        g.players[1].battle.push(inst(2, &["T-DRV"])); // p1's driver — suspends p0's iid 1
        g.players[1].battle.push(inst(10, &["T-OD"]));
        g.players[1].battle.push(inst(11, &["T-OB"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The cost-12 opponent must NOT be offered (cap 5).
                    assert!(options.contains(&10), "the cost-3 opponent is eligible");
                    assert!(
                        !options.contains(&11),
                        "the cost-12 opponent is over the cap"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.suspended)
                .unwrap_or(false),
            "the chosen opponent Digimon was suspended by the inherited box"
        );
    }

    static DRIVER2: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Drives the inherited box with `carrier` (p0, iid 1) and `foe` (p1, iid 11); returns whether
    // the cost-12-printed foe was offered and suspended.
    fn foe_11_suspended(carrier: Instance, foe: Instance) -> bool {
        let reg = Registry::new(vec![&CARD, &TOP5, &OPP_BIG, &DRIVER2]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(carrier);
        g.players[1].battle.push(inst(2, &["T-DRV"]));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .is_some_and(|i| i.suspended)
    }

    // Regression (the cap side): "this Digimon's play cost" is the carrier's CURRENT play
    // cost (N2, Q2647). Printed 5 under a +7 buff ⇒ cap 12 ⇒ the cost-12 foe is eligible. (The
    // printed read capped at 5 and never offered it.)
    #[test]
    fn inherited_cap_is_the_carriers_current_play_cost() {
        let mut carrier = inst(1, &["BT15-056", "T-TOP5"]); // printed 5
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(7),
            crate::DurationData::Permanent,
        ));
        assert!(
            foe_11_suspended(carrier, inst(11, &["T-OB"])),
            "cap 5 + 7 = 12 NOW ⇒ the cost-12 foe was offered and suspended"
        );
    }

    // Regression (the target side): the foe's play cost is its CURRENT play cost. Printed
    // 12 under a −7 buff costs 5 ⇒ within the printed-5 cap. (The printed read saw 12 > 5.)
    #[test]
    fn inherited_target_is_judged_by_its_current_play_cost() {
        let mut foe = inst(11, &["T-OB"]); // printed 12
        foe.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-7),
            crate::DurationData::Permanent,
        ));
        assert!(
            foe_11_suspended(inst(1, &["BT15-056", "T-TOP5"]), foe),
            "the foe costs 12 − 7 = 5 NOW ⇒ within the cap ⇒ suspended"
        );
    }
    #[test]
    fn placement_cost_lets_the_player_choose_between_matching_hand_cards() {
        let reg = Registry::new(vec![&CARD, &SHUU, &crate::cards::card_bt15_087::CARD]);
        let mut g = Game::new();
        g.phase = Phase::Breeding;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["BT15-056"]));
        g.players[0].hand = vec!["BT15-056".into(), "T-SHUU".into(), "BT15-087".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);

        let DecisionKind::ChooseMaterials { options, min, .. } =
            e.decision().expect("placement cost").kind.selection_kind()
        else {
            panic!("expected card choice");
        };
        assert_eq!(options, &["T-SHUU", "BT15-087"]);
        assert_eq!(*min, 1);
        common::resume_with_placement_order(&mut e, Answer::Indices(vec![1]));
        assert!(e.decision().is_none());
        assert_eq!(e.committed().players[0].hand, ["BT15-056", "T-SHUU"]);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_bottom()
                .map(String::as_str),
            Some("BT15-087")
        );
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
    }
}
