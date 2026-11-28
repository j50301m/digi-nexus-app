//! BT22-090 Rie Kishibe（岸部リエ） — Tamer / Black / play cost 3 / [CS].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [End of Your Turn] [Once Per Turn] By deleting 1 of your other Digimon or Tamers with [Knightmon]
//!     in their texts or the [CS] trait, this Tamer may digivolve into [LordKnightmon] in the hand with
//!     the digivolution cost reduced by 3.
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4959 the [End of Your Turn] digivolve must MEET [LordKnightmon]'s digivolution requirements
//!   (its "[Rie Kishibe]: Cost 5 / while ≤3 security" line). Q4960 "[X] in its text" = a card with X in
//!   its name, traits, effects, inherited, (Rule), digivolve/DNA/DigiXros/App-Fusion/Link requirements.
//!
//! References: Q6051.

use crate::card_query::catalog::bt22_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_090::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt22_090::SAC_PICK;

use crate::decision::prompt::catalog::bt22_090::TARGET_PICK;

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main_gain(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Main Phase]
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing); // "if your opponent has a Digimon"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// A field card (Digimon or Tamer) with [Knightmon] in its text OR the [CS] trait — the sacrifice
/// predicate.
fn knightmon_or_cs(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer())
        && (crate::card_query::catalog::bt22_090::TEXT_KNIGHTMON.matches(d)
            || crate::card_query::catalog::bt22_090::TRAIT_EXACT_1.matches(&d))
}

/// N4 `[End of Your Turn][Once Per Turn]`: by deleting 1 of your other [Knightmon]/[CS] Digimon or
/// Tamers, this Tamer may digivolve into [LordKnightmon] in hand for the cost reduced by 3.
static END_OF_TURN_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller || ctx.self_iid.clone().is_none() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|i| Some(i.iid()) != ctx.self_iid.clone())
                    .filter(|i| {
                        top_card_def(ctx.game, ctx.registry, i.iid())
                            .is_some_and(|d| knightmon_or_cs(&d))
                    })
                    .map(|i| i.iid())
                    .collect()
            },
            prompt: &SAC_PICK,
            read: None,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let controller = ctx.controller;

            // §15-8-3-7: the hand slot is read on the post-cost board — the deleted card's own
            // [On Deletion] can move the hand around.
            let candidates = normal_hand_digivolution_candidates(
                ctx,
                me.clone(),
                Payment::PrintedCost { discount: 3 },
                |d| d.matches_name(&query::NAME_EXACT_LORDKNIGHTMON),
            );
            if candidates.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // The may evolution can be declined while retaining the actual deletion cost.
            let options = candidates.iter().map(|(_, card)| card.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(options, 0, 1, &TARGET_PICK)?
                .first()
                .and_then(|&position| candidates.get(position))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller,
                target: me,
                hand_index,
                payment: Payment::PrintedCost { discount: 3 },
                requirements: crate::effect_evolution::catalog::bt22_090::RESPECT.mode(),
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-090",
    name: "岸部リエ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By deleting 1 of your other Digimon or Tamers with [Knightmon] in their texts or the [CS] trait, this Tamer may digivolve into [LordKnightmon] in the hand with the digivolution cost reduced by 3.",
                "【自分のターン終了時】[ターンに1回]「ナイトモン」の記述があるか特徴に「CS」を持つ他の自分のデジモン/テイマー1体を消滅させることで、このテイマーを手札の「ロードナイトモン」に支払う進化コスト-3で進化できる。",
                "【我方回合結束時】［每回合1次］消滅我方1隻其他有記載「騎士獸」或擁有「CS」特徵的數碼寶貝/馴獸師，此馴獸師可以耗費進化消耗值-3進化成手牌中的「劍皇獸」。",
                "【我方的回合结束时】[每回合1次]可消灭我方另1只记述有“骑士兽”或拥有“CS”特征的数码宝贝/驯兽师，并可以将此驯兽师以需支付的进化费用-3进化成手牌中的“领主骑士兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_gain(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_TURN_DIGIVOLVE_STAGES,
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_bt22_067::CARD as LORDKNIGHTMON;

    static KNIGHTMON: CardDef = CardDef {
        number: "T-KN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::WARRIOR],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn security_data() {
        assert!(test_base_traits(&CARD).any(|t| t == "CS"));
        assert_eq!(CARD.play_cost, 3);
    }

    // [Start of Your Main Phase]: with an opponent Digimon, gain 1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT22-090"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        // advance Breeding → Main → the [Start of Your Main Phase] trigger fires.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e.committed().memory >= 1,
            "gained ≥1 memory at the start of the main phase"
        );
    }

    // N4 [End of Your Turn]: delete a [Knightmon] Digimon → Rie digivolves into LordKnightmon (−3).
    // A ＜Evade＞ [Knightmon]: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_KNIGHTMON: CardDef = CardDef {
        number: "T-EKN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the [Knightmon] evades ⇒ the "by deleting 1 …" cost was not executed ⇒ Rie
    // does NOT digivolve (and no discount is handed out).
    #[test]
    fn an_evaded_cost_withholds_the_digivolve() {
        let reg = Registry::new(vec![&CARD, &LORDKNIGHTMON, &KNIGHTMON, &EVADE_KNIGHTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-090"]));
        g.players[0].battle.push(inst(2, &["T-EKN"]));
        g.players[0].hand = vec!["BT22-067".into()];
        g.players[0].deck = vec!["T-KN".into(); 5];
        g.players[0].security = vec!["T-KN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Accept the digivolve gate AND the ＜Evade＞ offer that follows the cost.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) {
                        vec![2]
                    } else {
                        options.first().copied().into_iter().collect()
                    };
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the [Knightmon] evaded (suspended, still on the field)"
        );
        let rie = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            rie.and_then(|i| i.stack_top().map(String::as_str)),
            Some("BT22-090"),
            "§15-7-2: the cost was not executed ⇒ Rie did not digivolve"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT22-067".to_string()),
            "the LordKnightmon is still in hand"
        );
    }

    #[test]
    fn invoked_delete_preserves_optional_cost_no_benefit_parent_tail_and_restore() {
        static TAIL: PromptRef =
            PromptRef::new("Gain 1 memory?", "メモリー+1？", "記憶體+1？", "内存值+1？");
        static DRIVER: CardDef = CardDef {
            number: "T-PUBLIC-DELETE-DRIVER",
            name: "Cost invocation driver",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::ActivateEffectBox {
                                target_iid: ctx.game.test_reference(1),
                                when: When::EndOfTurn,
                                include_under: false,
                                only_bottom: false,
                                only_top_under: false,
                                invocation: crate::EffectInvocationData {
                                    ..crate::EffectInvocationData::default()
                                },
                            }],
                            |ctx, _| {
                                Ok(crate::OutcomeData::Sequence(
                                    if ctx.pick_yesno_prompt(&TAIL)? {
                                        vec![crate::OpData::GainMemory {
                                            player: ctx.controller,
                                            delta: 1,
                                        }]
                                    } else {
                                        vec![]
                                    },
                                ))
                            },
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static IMMUNE: CardDef = CardDef {
            number: "T-PUBLIC-DELETE-KNIGHTMON",
            name: "ナイトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LORDKNIGHTMON, &KNIGHTMON, &IMMUNE, &DRIVER]);
        for target in [&KNIGHTMON, &IMMUNE] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 0;
            g.next_iid = 40;
            g.players[0].battle = vec![
                inst(1, &[CARD.number]),
                inst(2, &[target.number]),
                inst(3, &[DRIVER.number]),
            ];
            g.players[0].hand = vec![LORDKNIGHTMON.number.into()];
            g.players[0].security = vec![KNIGHTMON.number.into(); 3];
            g.players[0].deck = vec![KNIGHTMON.number.into(); 5];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 3 }),
                StepResult::AwaitDecision
            );
            if target.number != IMMUNE.number {
                assert_eq!(
                    e.decision().unwrap().prompt.processing_label.as_ref().or(e
                        .decision()
                        .unwrap()
                        .prompt
                        .label
                        .as_ref()),
                    Some(DIGIVOLVE_GATE.text())
                );
                let mut declined = Engine::restore(e.snapshot(), &reg);
                assert_eq!(
                    declined.answer_choice(Answer::Bool(false)),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    declined.decision().unwrap().prompt.label.as_ref(),
                    Some(TAIL.text())
                );
                assert_eq!(
                    declined.answer_choice(Answer::Bool(false)),
                    StepResult::Idle
                );
                assert!(
                    declined.committed().players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2)
                );

                assert_eq!(
                    e.decision().unwrap().prompt.label.as_ref(),
                    Some(SAC_PICK.text())
                );
                assert_eq!(
                    e.answer_choice(Answer::Iids(vec![2])),
                    StepResult::AwaitDecision
                );
                assert_eq!(
                    e.decision().unwrap().prompt.label.as_ref(),
                    Some(TARGET_PICK.text())
                );
                assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 2));
                e = Engine::restore(e.snapshot(), &reg);
                assert_eq!(
                    e.answer_choice(Answer::Indices(vec![])),
                    StepResult::AwaitDecision
                );
            }
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(TAIL.text())
            );
            let mut restored = Engine::restore(e.snapshot(), &reg);
            for engine in [&mut e, &mut restored] {
                assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
                let g = engine.committed();
                assert_eq!(
                    g.players[0].battle.iter().any(|i| i.iid == 2),
                    target.number == IMMUNE.number
                );
                assert_eq!(
                    g.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .stack(),
                    &[CARD.number]
                );
                assert_eq!(g.players[0].hand, [LORDKNIGHTMON.number]);
                assert_eq!(g.memory, 0);
                assert_eq!(g.next_digivolve_discount, 0);
            }
            assert_eq!(
                serde_json::to_value(e.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
        }
    }

    #[test]
    fn end_of_turn_digivolves_into_lordknightmon() {
        let reg = Registry::new(vec![&CARD, &LORDKNIGHTMON, &KNIGHTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-090"])); // Rie Tamer (the digivolve source)
        g.players[0].battle.push(inst(2, &["T-KN"])); // a [Knightmon] to delete as the cost
        g.players[0].hand = vec!["BT22-067".into()]; // LordKnightmon in hand
        g.players[0].deck = vec!["T-KN".into(); 5]; // §8-1-3 draw
        g.players[0].security = vec!["T-KN".into(); 3]; // ≤3 → the [Rie Kishibe] line is available
        let mut e = Engine::new(g, &reg);
        // advancing past Main ends the turn → the [End of Your Turn] trigger fires (BT20-003 idiom).
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_no_benefit = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&TARGET_PICK) {
                saw_no_benefit = true;
                let mut declined = Engine::restore(e.snapshot(), &reg);
                assert_eq!(
                    declined.answer_choice(Answer::Indices(vec![])),
                    StepResult::Idle
                );
                let g = declined.committed();
                assert!(!g.players[0].battle.iter().any(|i| i.iid == 2));
                assert_eq!(
                    g.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .stack(),
                    &[CARD.number]
                );
                assert_eq!(g.players[0].hand, [LORDKNIGHTMON.number]);
                assert_eq!(
                    g.memory, 5,
                    "AdvancePhase preserves memory while the end condition is unmet"
                );
                assert_eq!(g.next_digivolve_discount, 0);
            }
            let d = e.decision().expect("d");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                // accept the digivolve gate; decline any other yes/no (e.g. LordKnightmon's may-attack).
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(label.as_ref() == Some(&DIGIVOLVE_GATE)))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // sac pick → the [Knightmon] (iid 2); otherwise pick the first legal target.
                    let pick = if options.contains(&2) {
                        vec![2]
                    } else {
                        options.first().copied().into_iter().collect()
                    };
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_no_benefit,
            "fresh may benefit was exercised after its actual cost"
        );
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.next_digivolve_discount, 0);
        let rie = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            rie.and_then(|i| i.stack_top().map(String::as_str)),
            Some("BT22-067"),
            "Rie digivolved into LordKnightmon at end of turn"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Knightmon] was deleted (cost)"
        );
    }

    // §15-7-5: with no [LordKnightmon] in hand the digivolve cannot happen, but the sacrifice is
    // still offered and still paid — deleting your own Digimon is what other cards read.
    #[test]
    fn the_digivolve_gate_is_offered_with_no_lordknightmon_in_hand() {
        let reg = Registry::new(vec![&CARD, &LORDKNIGHTMON, &KNIGHTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-090"]));
        g.players[0].battle.push(inst(2, &["T-KN"]));
        g.players[0].deck = vec!["T-KN".into(); 5];
        g.players[0].security = vec!["T-KN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE)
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
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) {
                        vec![2]
                    } else {
                        options.first().copied().into_iter().collect()
                    };
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the gate was offered with nothing to digivolve into"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was really paid — the [Knightmon] was deleted"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT22-090"),
            "and Rie stayed a Tamer"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security] (effect index 2): a checked Rie is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["BT22-090".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-090".to_string()]),
            "Rie entered the field as a Tamer from security"
        );
    }
}
