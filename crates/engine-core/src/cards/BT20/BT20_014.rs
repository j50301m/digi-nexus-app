//! BT20-014 SaviorHuckmon（セイバーハックモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Data / [Dragonkin].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: 【登場時】【進化時】DP5000以下の相手のデジモン1体を消滅させる。【自分のターン終了時】他の自分のデジモン1体をレストさせることで、このデジモンを手札の名称に「ジエスモン」を含むデジモンカードにコストを支払わずに進化できる。
//! Inherited: 【自分のターン】特徴に「ロイヤルナイツ」を持つこのデジモンは≪連携≫を得る。
//! Security: (none)

use crate::card_query::catalog::bt20_014 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_014::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_014::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt20_014::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt20_014::SUSPEND_PICK;

/// A Digimon card with [Jesmon] in its name (alias-aware).
fn jesmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_JESMON.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with ≤5000 DP.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[End of Your Turn]`: by suspending 1 of your other Digimon, digivolve this into a [Jesmon]-name
/// hand card without paying the cost.
const END_OF_TURN_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DIGIVOLVE_GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            if ctx.game.turn() != ctx.controller {
                return Vec::new(); // [End of Your Turn]
            }
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // The §15-7 cost: 1 of your OTHER (unsuspended) Digimon to suspend.
            let cost_cands: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon().suspended(false).exclude(Some(me)))
                .into_iter()
                .collect();
            // §15-7-5: only the cost decides whether to offer — an empty [Jesmon] hand is the benefit's
            // problem and is read in the continuation.
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // §15-7-2 / §15-8-3-7: the digivolve target is chosen from the hand the cost left.
        let hand_cands = jesmon_hand_slots(ctx, me.clone());
        if hand_cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&hand_index) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_PICK)?
            .first()
            .and_then(|&sel| hand_cands.get(sel))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            // Q1740: free is not a waiver of the requirements.
            Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt20_014::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
        ]))
    }),
});

/// The hand slots `source` may digivolve into — the engine's own enumeration, restricted to what
/// this card prints ("a Digimon card with [Jesmon] in its name"; Q1740: free is not a waiver).
fn jesmon_hand_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt20_014::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &jesmon_digimon,
    )
}

/// Inherited `[Your Turn]`: while the carrier has the [Royal Knight] trait, it gains ＜Alliance＞.
fn inherited_rk_alliance_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt20_014::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-014",
    name: "セイバーハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【登場時】【進化時】DP5000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值5000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending 1 of your other Digimon, this Digimon may digivolve into a Digimon card with [Jesmon] in its name in the hand without paying the cost.",
                "【自分のターン終了時】他の自分のデジモン1体をレストさせることで、このデジモンを手札の名称に「ジエスモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【我方回合結束時】使我方1隻其他的數碼寶貝休息，此數碼寶貝不需耗費消耗值即可進化成手牌中名稱包含「傑斯獸」的數碼寶貝卡。",
                "【我方的回合结束时】可将我方的另1只数码宝贝转换为休息状态，并可以不支付费用将此数码宝贝进化成手牌中的名称中包含“杰斯兽”的数码宝贝卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_DIGIVOLVE_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_rk_alliance_condition,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-RED4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤5000 → deletable
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000), // >5000 → not deletable
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A [Jesmon]-name Mega in hand (the EOT digivolve target); its printed Red Lv.5 line accepts
    // SaviorHuckmon.
    static JESMON: CardDef = CardDef {
        number: "T-JES",
        name: "ジエスモンGX",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // The same, but its only line wants a BLUE Lv.5 — the red SaviorHuckmon never meets it.
    static JESMON_BLUE: CardDef = CardDef {
        number: "T-JESB",
        name: "ジエスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OTHER_OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Royal Knight] top to test the inherited Alliance grant (it must be ON TOP).
    static RK_TOP: CardDef = CardDef {
        number: "T-RKT",
        name: "Royalナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 7;
        g.next_iid = 30;
        g
    }

    // [On Play]: digivolve onto a Lv.4 → delete only the ≤5000 opponent (the 8000 survives).
    #[test]
    fn digivolving_deletes_le_5000() {
        let reg = Registry::new(vec![&CARD, &RED4, &OPP_LOW, &OPP_HIGH]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RED4"]));
        g.players[0].hand = vec!["BT20-014".into()];
        g.players[0].deck = vec!["T-RED4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OLO"]));
        g.players[1].battle.push(inst(11, &["T-OHI"]));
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤5000 offered"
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 opponent survives"
        );
    }

    // box0 [On Play] (same body as box1 [When Digivolving]): delete a ≤5000 opponent Digimon.
    #[test]
    fn on_play_deletes_le_5000() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-014".into()];
        g.players[1].battle.push(inst(10, &["T-OLO"]));
        g.players[1].battle.push(inst(11, &["T-OHI"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤5000 offered"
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤5000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 opponent survives"
        );
    }

    // [End of Your Turn]: by suspending another Digimon, digivolve SaviorHuckmon into the hand Jesmon
    // for free.
    #[test]
    fn eot_suspends_other_and_digivolves_into_jesmon() {
        let reg = Registry::new(vec![&CARD, &RED4, &JESMON, &OTHER_OWN]);
        let mut g = base();
        g.memory = 0; // pass ends the turn
        g.players[0].battle.push(inst(1, &["T-RED4", "BT20-014"])); // SaviorHuckmon on top
        g.players[0].battle.push(inst(2, &["T-OWN"])); // the OTHER Digimon to suspend (cost)
        g.players[0].hand = vec!["T-JES".into()];
        g.players[0].deck = vec!["T-RED4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack_top().map(String::as_str) == Some("T-JES")),
            "SaviorHuckmon digivolved into the hand Jesmon for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the other Digimon was suspended (cost)"
        );
    }

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". The only
    // [Jesmon]-name hand card wants a BLUE Lv.5, so the cost is paid and nothing digivolves.
    #[test]
    fn a_source_the_printed_line_rejects_does_not_digivolve() {
        let reg = Registry::new(vec![&CARD, &RED4, &JESMON_BLUE, &OTHER_OWN]);
        let mut g = base();
        g.memory = 0; // pass ends the turn
        g.players[0].battle.push(inst(1, &["T-RED4", "BT20-014"]));
        g.players[0].battle.push(inst(2, &["T-OWN"]));
        g.players[0].hand = vec!["T-JESB".into()];
        g.players[0].deck = vec!["T-RED4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("SaviorHuckmon");
        assert_eq!(me.stack(), ["T-RED4", "BT20-014"]);
        assert_eq!(c.players[0].hand, ["T-JESB"]);
        // Only the turn pass moved memory (3 to the opponent); the refused digivolution paid none.
        assert_eq!(c.memory, -3);
    }

    // §15-7-5: the suspend cost is offered even when the hand holds no [Jesmon]-name card; saying yes
    // really suspends the other Digimon and the digivolve simply never happens.
    #[test]
    fn the_eot_gate_is_offered_with_no_jesmon_in_hand() {
        let reg = Registry::new(vec![&CARD, &RED4, &OTHER_OWN]);
        let mut g = base();
        g.memory = 0; // pass ends the turn
        g.players[0].battle.push(inst(1, &["T-RED4", "BT20-014"]));
        g.players[0].battle.push(inst(2, &["T-OWN"])); // the cost
        g.players[0].hand = vec!["T-RED4".into()]; // no [Jesmon]-name card
        g.players[0].deck = vec!["T-RED4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DIGIVOLVE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.stack_top().map(String::as_str) == Some("BT20-014")),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // Inherited [Your Turn]: a [Royal Knight] carrier with SaviorHuckmon buried gains ＜Alliance＞;
    // a non-RK carrier does not.
    #[test]
    fn inherited_grants_alliance_only_when_royal_knight() {
        let reg = Registry::new(vec![&CARD, &RK_TOP, &RED4]);
        let mut g = base();
        // SaviorHuckmon buried under a [Royal Knight] top.
        g.players[0].battle.push(inst(1, &["BT20-014", "T-RKT"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "Royal Knight carrier gains inherited ＜Alliance＞ on your turn"
        );
        // Buried under a non-RK top → no grant.
        let mut g2 = base();
        g2.players[0].battle.push(inst(1, &["BT20-014", "T-RED4"]));
        assert!(
            !crate::has_keyword(&g2, &reg, 1, Property::Alliance),
            "non-Royal-Knight carrier gets no ＜Alliance＞"
        );
        // Royal Knight carrier on the OPPONENT's turn → no grant ([Your Turn]).
        let mut g3 = base();
        g3.turn = 1;
        g3.players[0].battle.push(inst(1, &["BT20-014", "T-RKT"]));
        assert!(
            !crate::has_keyword(&g3, &reg, 1, Property::Alliance),
            "opponent's turn → no ＜Alliance＞"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &RED4, &JESMON, &OTHER_OWN]);
            let mut g = base();
            g.memory = 0;
            g.players[0].battle.push(inst(1, &["T-RED4", "BT20-014"]));
            g.players[0].battle.push(inst(2, &["T-OWN"]));
            g.players[0].hand = vec!["T-JES".into()];
            g.players[0].deck = vec!["T-RED4".into(); 2];
            g.players[1].deck = vec!["T-RED4".into(); 2];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, DIGIVOLVE_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("cost Digimon")
                    .suspended
            );
            assert_eq!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("source")
                    .stack_top()
                    .map(String::as_str),
                Some("BT20-014")
            );
            assert!(c.players[seat].hand.iter().any(|v| v == "T-JES"));
        }
    }
}
