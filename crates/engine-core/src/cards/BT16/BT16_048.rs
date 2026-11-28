//! BT16-048 TyrantKabuterimon（タイラントカブテリモン） — Digimon / Green / Lv.6 / DP 14000 / play 14 / Mega / Virus /
//!   [Insectoid].
//! Digivolve: Green Lv.5: Cost 6.
//! Special Digivolution Condition: [Digivolve] Lv.6 w/[Insectoid] trait and play cost 13 or less:
//!   Cost 2.
//! Effect: [When Digivolving] You may play 1 Digimon card with the [Insectoid] or [Larva] trait from
//!           your hand with the play cost reduced by 8.
//!         [All Turns] While this Digimon is suspended, it isn't affected by the effects of your
//!           opponent's Digimon.
//!         [End of Your Turn] [Once Per Turn] By suspending 1 of your other Digimon, return 1 of your
//!           opponent's Digimon with as much or less DP as the Digimon this effect suspended to the
//!           bottom of the deck.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2640 — the [All Turns] suspended immunity also blocks opponent Security-Digimon [Security]
//!   effects (treated as Digimon effects).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_048::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_048::PLAY_PICK;
use crate::decision::prompt::catalog::bt16_048::RETURN_PICK;
use crate::decision::prompt::catalog::bt16_048::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt16_048::SUSPEND_PICK;

/// "a Digimon card with the [Insectoid] or [Larva] trait" — [Insectoid]/[Larva] are `digi_types`.
fn insectoid_or_larva(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt16_048::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt16_048::TRAIT_EXACT_2.matches(&d))
}

fn when_digivolving_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(insectoid_or_larva))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_idx, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::PrintedCost { discount: 8 },
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns]` while THIS Digimon is suspended → immune to opponent Digimon effects (Q2640).
fn while_suspended_immune_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .is_some_and(|instance| instance.suspended())
}

const END_OF_YOUR_TURN_RETURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            if ctx.game.turn() != ctx.controller {
                return Vec::new(); // [End of Your Turn]
            }
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7 cost = "by suspending 1 of your OTHER Digimon" — candidates: your unsuspended Digimon,
            // excluding self, that can actually suspend.
            let cost_cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon().suspended(false).exclude(Some(me)))
                .into_iter()
                .filter(|iid| !ctx.restricted(iid, Restriction::Suspend))
                .collect();
            // §15-7-5: only the cost decides whether to ask — an opponent with no Digimon (or none under the
            // cap the suspend sets) is the BENEFIT's candidate set and does not withhold the offer.
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(cost_iid) = _input.paid().and_then(|paid| paid.field_target(0)) else {
            return Ok(Outcome::Nothing);
        };

        // "as much or less DP as the Digimon this effect suspended" — the cap and the targets are
        // read on the post-cost board (§15-8-3-7).
        let cap = ctx.dp(&cost_iid);
        let targets: Vec<Iid> = ctx.all_digimons(Filter::opponent_digimon().max_dp(cap));
        if targets.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &RETURN_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT16-048",
    name: "タイラントカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.6 w/[Insectoid] trait AND play cost ≤13: Cost 2.
        // ADR-0012 operation 1 (a threshold on ONE card): `source_play_cost` reads the cost the
        // SOURCE has now (Q5100), so a 14-cost source reduced to 13 by an effect DOES satisfy it.
        DigivolveReq {
            level: Some(6),
            cost: 2,
            traits: &["昆虫型"],
            source_play_cost: Some(PlayCostBound::AtMost(13)),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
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
                "[When Digivolving] You may play 1 Digimon card with the [Insectoid] or [Larva] trait from your hand with the play cost reduced by 8.",
                "【進化時】自分の手札から、特徴に「昆虫型」/「幼虫型」を持つデジモンカード1枚を支払う登場コスト-8で登場できる。",
                "【進化時】從我方手牌中，1張擁有「昆蟲型」/「幼蟲型」特徵的數碼寶貝卡耗費登場消耗值-8即可登場。",
                "【进化时】可以从我方的手牌中，以需支付的登场费用-8登场1张拥有“昆虫型”/“幼虫型”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By suspending 1 of your other Digimon, return 1 of your opponent's Digimon with as much or less DP as the Digimon this effect suspended to the bottom of the deck.",
                "【自分のターン終了時】[ターンに1回]他の自分のデジモン1体をレストさせることで、この効果でレストしたデジモンのDP以下の相手のデジモン1体をデッキの下に戻す。",
                "【我方回合結束時】［每回合1次］使我方1隻其他的數碼寶貝休息，並將對方1隻DP值低於等於以此效果休息的數碼寶貝的數碼寶貝放回卡組下面。",
                "【我方的回合结束时】[每回合1次]可将我方的另1只数码宝贝转换为休息状态，并将对方1只DP不高于因此效果转换为休息状态的数码宝贝DP的数码宝贝放回到其卡组最下方。",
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
                run: |ctx| when_digivolving_play(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_YOUR_TURN_RETURN_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_suspended_immune_condition,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static INSECT_HAND: CardDef = CardDef {
        number: "T-INSH",
        name: "InsectHandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10), // 10 - 8 = 2 to pay
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static MY_OTHER: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: play an [Insectoid] Digimon (cost 10) from hand for 10-8 = 2 memory.
    #[test]
    fn digivolving_plays_insectoid_discounted() {
        let reg = Registry::new(vec![&CARD, &SRC5, &INSECT_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT16-048".into(), "T-INSH".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                // Paying the digivolve cost crosses memory, so the turn ends and the
                // [End of Your Turn] suspend gate is offered (§15-7-5); decline it here.
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE) =>
                {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-INSH")),
            "the [Insectoid] entered (cost reduced by 8)"
        );
    }

    // [All Turns]: while suspended, immune to opponent Digimon effects.
    #[test]
    fn suspended_grants_opponent_digimon_immunity() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-048"], true)); // suspended
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "suspended → immune to opponent Digimon effects"
        );
        // Unsuspended → no immunity.
        g.players[0].battle[0].suspended = false;
        let mods2 = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods2.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "no immunity while unsuspended"
        );
    }

    // [End of Your Turn][OPT]: suspend your other Digimon (8000 DP) → return an opponent ≤8000 to deck
    // bottom (the 5000 is a candidate, the 12000 is not).
    #[test]
    fn end_of_turn_returns_opponent_capped_by_suspended_dp() {
        let reg = Registry::new(vec![&CARD, &MY_OTHER, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-048"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // the suspend cost (8000)
        g.players[1].battle.push(inst(10, &["T-OS"], false)); // 5000 (≤8000)
        g.players[1].battle.push(inst(11, &["T-OB"], false)); // 12000 (>8000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // end the main phase → end of turn
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the suspend cost
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2])) // suspend my other Digimon (8000)
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the ≤8000 opponent is a valid return target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000 opponent returned to deck bottom"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 opponent (>cap) survives"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "my other Digimon paid the cost"
        );
    }

    // §15-7-5: the suspend cost is payable, so the gate is offered with no opponent Digimon at all —
    // the ally really suspends and the return half finds nothing.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &MY_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-048"], false));
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // the suspend cost
        // the opponent controls nothing
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the gate is offered — the suspend cost is payable"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the suspend cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // ── The [Special Digivolution Condition]'s play-cost cap ──
    //
    // The card prints "Lv.6 w/[Insectoid] trait **and play cost 13 or less**: Cost 2". The engine
    // used to drop the cap entirely, on the argument that "the only Lv.6 [Insectoid] Digimon over
    // 13 is TyrantKabuterimon itself, and a Digimon is never its own digivolution source". That is
    // false: a deck runs up to 4 copies, and the 14-cost copy standing on the board digivolving
    // into the copy in hand is an ordinary, legal play.

    /// A second TyrantKabuterimon print, so the board copy and the hand copy are distinct
    /// registry entries (a card cannot be its own digivolution source, but its TWIN can).
    static TYRANT_ON_BOARD: CardDef = CardDef {
        number: "T-TYR14",
        name: "タイラントカブテリモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    /// The same card at 13 — the other side of the bound.
    static INSECT6_13: CardDef = CardDef {
        number: "T-INS13",
        name: "Thirteenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    /// Drops one Digimon's play cost by 1 (the BT16-060 Tankdramon shape, as a `[Main]` op).
    static COST_CUTTER: CardDef = CardDef {
        number: "T-CUT",
        name: "Cuttermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ModifyPlayCost {
                            iid: ctx.game.test_reference(1),
                            delta: -1,
                            duration: crate::DurationData::ThisTurn,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn sdc_board(source: &str, extra: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[source], false));
        for (k, c) in extra.iter().enumerate() {
            g.players[0]
                .battle
                .push(inst(2 + k as crate::Iid, &[c], false));
        }
        g.players[0].hand = vec!["BT16-048".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        g
    }

    /// The digivolve, driven to a settled board; `memory` afterwards says which line paid.
    fn digivolve_and_settle(reg: &Registry, g: Game) -> Game {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        e.committed().clone()
    }

    /// Direction 1 — WITHIN the cap: a 13-cost Lv.6 [Insectoid] source uses the cost-2 line.
    #[test]
    fn the_sdc_accepts_a_source_at_the_cap() {
        let reg = Registry::new(vec![&CARD, &SRC5, &INSECT6_13]);
        let c = digivolve_and_settle(&reg, sdc_board("T-INS13", &[]));
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT16-048"),
            "the digivolve happened"
        );
        assert_eq!(
            c.memory, 3,
            "the cost-2 [Special Digivolution Condition] line"
        );
    }

    /// Direction 2 — OVER the cap: the 14-cost copy on the board cannot use the cost-2 line. The
    /// printed Green Lv.5 cost-6 line does not accept a Lv.6 source either, so the digivolve is
    /// refused outright and the board is untouched.
    ///
    /// REVERT-PROOF: drop `source_play_cost` from the SDC line (the legacy state) and this
    /// fails — the 14-cost source digivolves for 2.
    #[test]
    fn the_sdc_refuses_a_source_over_the_cap() {
        let reg = Registry::new(vec![&CARD, &SRC5, &TYRANT_ON_BOARD]);
        let c = digivolve_and_settle(&reg, sdc_board("T-TYR14", &[]));
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-TYR14".to_string()],
            "a 14-cost source is over the printed 13 cap — no digivolve"
        );
        assert_eq!(c.memory, 5, "nothing was paid");
        assert_eq!(c.players[0].hand, vec!["BT16-048".to_string()]);
    }

    /// ADR-0012 operation 1: the cap reads the cost the source HAS now, not what it prints. The
    /// same 14-cost copy, with an effect that has taken it to 13, IS accepted (EX10-028 Q5100 —
    /// "play cost N or less" sees the modified number; §2-3-5-1 makes a digivolve line a predicate
    /// over the source's INFORMATION).
    ///
    /// REVERT-PROOF: read `from.printed_play_cost()` in `digivolve_line_ok`'s `source_play_cost`
    /// clause and this fails — the reduced source is refused.
    #[test]
    fn the_sdc_cap_reads_the_cost_the_source_has_now() {
        let reg = Registry::new(vec![&CARD, &SRC5, &TYRANT_ON_BOARD, &COST_CUTTER]);
        let mut e = Engine::new(sdc_board("T-TYR14", &["T-CUT"]), &reg);
        // The real op, not a hand-poked buff: the cutter takes iid 1 from 14 to 13.
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT16-048"),
            "at 13 the source meets the cap and digivolves"
        );
    }
}
