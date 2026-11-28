//! BT23-090 Keisuke Amasawa.
//! tamer; white; play cost 4; level none; DP none.
//! Traits: Hudie, CS.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Turn] If you have 2 or less memory, set it to 3.[End of Your Turn] By suspending this Tamer and returning 1 of your Digimon with the [Hudie] trait to the hand, you may play 1 Tamer card with the [CS] trait from your hand without paying the cost.[All Turns] All of your [Hudie] trait Digimon get +1000 DP.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_090::COST_GATE;
use crate::decision::prompt::catalog::bt23_090::HUDIE_PICK;
use crate::decision::prompt::catalog::bt23_090::TAMER_PICK;

/// "All of your [Hudie] trait Digimon" — the persistent DP recipients (§4-3-1 top read).
fn hudie_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt23_090::TRAIT_EXACT_1.matches(&d)
}

/// "1 Tamer card with the [CS] trait" — the free-play hand target.
fn cs_tamer_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && crate::card_query::catalog::bt23_090::TRAIT_EXACT_2.matches(&d)
}

/// `(hand index, card)` for each [CS] Tamer card in hand.
fn cs_tamer_slots(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(cs_tamer_card))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[End of Your Turn]`: suspend this Tamer + return 1 [Hudie] Digimon to hand → play 1 [CS] Tamer
/// card from hand for free (Q5363: the shared cost is all-or-nothing).
static END_OF_TURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::suspend_self(),
        CostStep::material(SuspendMaterial::ReturnFieldToHand {
            candidates: |ctx| {
                ctx.all_digimons(
                    Filter::your_digimon()
                        .with_trait(&crate::card_query::catalog::bt23_090::TRAIT_EXACT_1)
                        .exclude(ctx.self_iid.clone()),
                )
            },
            prompt: &HUDIE_PICK,
        }),
    )),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, after the return.
        let cands = cs_tamer_slots(ctx);
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&(index, _)) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &TAMER_PICK),
            )?
            .first()
            .and_then(|&pos| cands.get(pos))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "BT23-090",
    name: "天沢ケイスケ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer and returning 1 of your Digimon with the [Hudie] trait to the hand, you may play 1 Tamer card with the [CS] trait from your hand without paying the cost.",
                "【自分のターン終了時】このテイマーをレストさせ、特徴に「フーディエ」を持つ自分のデジモン1体を手札に戻すことで、自分の手札から、特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方回合結束時】使此馴獸師休息、將我方1隻擁有「蝴蝶」特徵的數碼寶貝放回手牌，從我方手牌中，1張擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，然后将我方1只拥有“Hudie”特征的数码宝贝放回到手牌中，并可以从我方的手牌中，不支付费用登场1张拥有“CS”特征的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(hudie_field_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HUDIE: CardDef = CardDef {
        number: "T-HUD",
        name: "Hudmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CSTamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [End of Your Turn]: suspend Keisuke + return the [Hudie] to hand → play the [CS] Tamer free.
    #[test]
    fn end_of_turn_returns_hudie_and_plays_cs_tamer() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &HUDIE, &CS_TAMER, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 2;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT23-090"]));
            g.players[0].battle.push(inst(2, &["T-HUD"]));
            g.players[0].hand = vec!["T-CST".into()];
            g.players[1].deck = vec!["T-FILL".into(); 3]; // the next turn's draw
            let mut e = Engine::new(g, &reg);
            let mut saw_benefit = false;
            let mut r = e.act(Action::AdvancePhase); // Main → end of turn fires [End of Your Turn]
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChooseCards { min, max, .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.label.as_ref(),
                            Some(TAMER_PICK.text())
                        );
                        assert_eq!((min, max), (0, 1));
                        saw_benefit = true;
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .unwrap()
                                .suspended
                        );
                        assert!(e.game().players[0].hand.iter().any(|x| x == "T-HUD"));
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(
                saw_benefit,
                "the optional benefit was offered after payment"
            );
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended
            );
            assert!(c.players[0].hand.iter().any(|x| x == "T-HUD"));
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            if accept {
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .is_some_and(|i| i.suspended),
                    "Keisuke suspended (cost part 1)"
                );
                assert!(
                    !c.players[0].battle.iter().any(|i| i.iid == 2),
                    "the [Hudie] left the field"
                );
                assert!(
                    c.players[0].hand.iter().any(|x| x == "T-HUD"),
                    "the [Hudie] returned to the hand"
                );
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some("T-CST")),
                    "the [CS] Tamer played for free"
                );
            } else {
                assert!(c.players[0].hand.iter().any(|x| x == "T-CST"));
                assert_eq!(c.players[0].battle.len(), 1);
            }
        }
    }

    // Q5363 all-or-nothing: no [Hudie] Digimon on the field → the shared cost is unpayable, the
    // gate is never offered even with a [CS] Tamer in hand.
    #[test]
    fn no_hudie_no_offer() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-090"]));
        g.players[0].battle.push(inst(2, &["T-FILL"])); // not [Hudie]
        g.players[0].hand = vec!["T-CST".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::AdvancePhase),
            StepResult::Idle,
            "unpayable → no offer"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Keisuke never suspended (Q5363: no partial payment)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CST"),
            "the Tamer stayed in hand"
        );
    }

    // §15-7-4/-5: no [CS] Tamer in hand → the gate is still offered; answering yes pays the whole
    // shared cost (suspend + return) and the free play is simply skipped.
    #[test]
    fn the_cost_gate_is_offered_with_no_cs_tamer_in_hand() {
        let reg = Registry::new(vec![&CARD, &HUDIE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-090"]));
        g.players[0].battle.push(inst(2, &["T-HUD"]));
        g.players[0].hand = vec!["T-FILL".into()]; // not a [CS] Tamer
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                    == Some(&COST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_gate, "the gate was offered with no [CS] Tamer in hand");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Keisuke suspended"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HUD"),
            "…and the [Hudie] returned to the hand"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FILL")),
            "nothing was played for free"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [All Turns]: all your [Hudie] Digimon get +1000 DP (both turns); a non-[Hudie] doesn't.
    #[test]
    fn hudie_dp_boost() {
        let reg = Registry::new(vec![&CARD, &HUDIE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-090"]));
        g.players[0].battle.push(inst(2, &["T-HUD"]));
        g.players[0].battle.push(inst(3, &["T-FILL"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000 + 1000,
            "[Hudie] +1000 on your turn"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            1000,
            "non-[Hudie] unchanged"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000 + 1000,
            "[All Turns] — the opponent's turn too"
        );
    }

    // [Start of Your Turn]: memory 2 or less → set to 3 (raw-Ctx read of the gate + the op).
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["BT23-090"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-090".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Unsuspend),
            When::StartOf(Phase::Unsuspend),
            None,
            None,
            None,
            &[],
            0,
        );
        match start_of_turn(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(
                    ops.as_slice(),
                    [crate::OpData::SetMemory {
                        player: 0,
                        value: 3
                    }]
                ),
                "sets memory to 3, got {ops:?}"
            ),
            _ => panic!("expected a set-memory op"),
        }
        // Above 2 → no-op.
        g.memory = 3;
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-090".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Unsuspend),
            When::StartOf(Phase::Unsuspend),
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(matches!(
            start_of_turn(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // Box coverage: the pure test above never applies its op through the engine, so it
    // leaves no trace attribution — drive the box end-to-end via Action::AdvancePhase too.
    #[test]
    fn start_of_turn_sets_memory_to_three_full_engine() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-090"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3 (was ≤ 2)");
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT23-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-090")),
            "Keisuke Amasawa played from security for free"
        );
    }
}
