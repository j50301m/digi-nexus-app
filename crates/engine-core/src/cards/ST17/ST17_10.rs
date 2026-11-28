//! ST17-10 Henry Wong.
//! tamer; green; play cost 3; level none; DP none.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory. [Main] By placing this Tamer and 1 [Gargomon] and 1 [Rapidmon] from your trash in any order as one of your [Terriermon]'s bottom digivolution cards, that Digimon may digivolve into [MegaGargomon] in the hand for a digivolution cost of 4, ignoring its digivolution requirements. If this effect digivolved, that Digimon gains ＜Rush＞ for the turn.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::st17_10 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st17_10::MAIN_GATE;

use crate::decision::prompt::catalog::st17_10::HOST_PROMPT;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// §2-3-1-2: the first trash index of a Digimon card NAMED `name`. Both names this card places
/// are printed as bare brackets, so [MegaGargomon] is not a [Gargomon].
fn trash_pos(ctx: &Ctx, p: Pid, name: &crate::NameRef) -> Option<usize> {
    ctx.game.trash(p).iter().position(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_card_type() == CardType::Digimon && name.matches(&d))
    })
}

/// §15-8-4-4-1: the `[Main]` may be declared only while its §15-7 cost can be performed — a
/// [Terriermon] host to place under, plus a [Gargomon] and a [Rapidmon] in the trash. §15-7-5: a
/// [MegaGargomon] in hand belongs to the half AFTER the cost, so it is not part of this test.
/// Paying still moves three cards, so an unrewarded activation is not a repeatable no-op.
fn can_combo(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    ctx.self_iid.clone().is_some()
        && !ctx
            .all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_TERRIERMON))
            .is_empty()
        && trash_pos(
            ctx,
            p,
            &crate::card_query::catalog::st17_10::NAME_EXACT_GARGOMON,
        )
        .is_some()
        && trash_pos(
            ctx,
            p,
            &crate::card_query::catalog::st17_10::NAME_EXACT_RAPIDMON,
        )
        .is_some()
}

static MAIN_COMBO_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |d| d.is_digimon_card() && query::NAME_EXACT_GARGOMON.matches(&d),
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        second: CostTrashCard {
            accept: |d| d.is_digimon_card() && query::NAME_EXACT_RAPIDMON.matches(&d),
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_TERRIERMON))
            },
            prompt: &HOST_PROMPT,
            auto_single: false,
        },
        host_first: false,
        include_self: true,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        // §15-8-3-7: the hand is read after the placements were paid.
        let Some(&mega) = ctx
            .pick_zone_cards_prompt(
                ctx.controller,
                CardZone::Hand,
                CardFilter::any()
                    .card_type(CardType::Digimon)
                    .matches_name(&query::NAME_EXACT_4),
                0,
                1,
                &OPTIONAL_DIGIVOLVE_CARD_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: host.clone(),
                hand_index: mega,
                payment: Payment::Specified(4),
                requirements: crate::effect_evolution::catalog::st17_10::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            move |_ctx, applied| {
                if !applied.took_effect(0) {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: vec![host],
                    keyword: Kw::Rush,
                    duration: Duration::ThisTurn,
                }]))
            },
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "ST17-10",
    name: "李健良",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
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
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By placing this Tamer and 1 [Gargomon] and 1 [Rapidmon] from your trash in any order as one of your [Terriermon]'s bottom digivolution cards, that Digimon may digivolve into [MegaGargomon] in the hand for a digivolution cost of 4, ignoring its digivolution requirements. If this effect digivolved, that Digimon gains ＜Rush＞ for the turn.",
                "【メイン】このテイマーと自分のトラッシュの「ガルゴモン」と「ラピッドモン」1枚ずつを好きな順番で自分の「テリアモン」の進化元の下に置くことで、そのデジモンを手札の「セントガルゴモン」に進化条件を無視して進化コスト4で進化できる。この効果で進化したなら、ターン終了まで、そのデジモンは≪速攻≫を得る。",
                "【主要】將這隻馴獸師和我方廢卡區的「加魯哥獸」和「拉比獸」各1張依任意順序放置在我方「大耳獸」的進化元下面，該數碼寶貝即可無視進化條件耗費進化消耗值4進化成手牌中的「撒多格杜獸」。若以此效果進化，在回合結束前，該數碼寶貝獲得《速攻》。",
                "【主要】可将此驯兽师，和我方废弃区中的1张“加鲁哥兽”和1张“拉比兽”自选顺序置于我方“梗犬兽”的进化源最下方，并可以无视进化条件，支付4费用将该数码宝贝进化成手牌中的“圣加鲁哥兽”。若通过此效果进化，则直到回合结束为止，该数码宝贝获得《速攻》效果。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: offered only while the placement cost can be performed.
                condition: Some(EffectCondition::AtActivation(can_combo)),
                stages: &MAIN_COMBO_STAGES,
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

    static TERRIERMON: CardDef = CardDef {
        number: "ST17-02",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GARGOMON: CardDef = CardDef {
        number: "ST17-05",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static RAPIDMON: CardDef = CardDef {
        number: "ST17-07",
        name: "ラピッドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MEGAGARGOMON: CardDef = CardDef {
        number: "ST17-08",
        name: "セントガルゴモンACE",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        also_named: &["セントガルゴモン"],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &TERRIERMON,
            &GARGOMON,
            &RAPIDMON,
            &MEGAGARGOMON,
            &OPP,
        ])
    }

    #[test]
    fn main_payment_orders_all_three_cards_before_moving_them() {
        let reg = reg();
        for order in [
            vec![0, 1, 2],
            vec![0, 2, 1],
            vec![1, 0, 2],
            vec![1, 2, 0],
            vec![2, 0, 1],
            vec![2, 1, 0],
        ] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 8;
            g.players[0].battle = vec![stack_of(1, &["ST17-10"]), stack_of(2, &["ST17-02"])];
            g.players[0].trash = vec!["ST17-05".into(), "ST17-07".into()];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            let decision = e.decision().unwrap();
            let DecisionKind::ChooseMaterials {
                options, locations, ..
            } = decision.kind.selection_kind()
            else {
                panic!("select all payment cards and their host together");
            };
            assert_eq!(options, &["ST17-05", "ST17-07", "ST17-10", "ST17-02"]);
            assert_eq!(decision.prompt.selection_order, vec![0, 1, 2]);
            assert_eq!(locations[2].as_ref().unwrap().iid, 1);
            assert_eq!(locations[3].as_ref().unwrap().iid, 2);
            let expected: Vec<_> = order.iter().map(|&i| options[i].clone()).collect();
            assert_eq!(e.game().players[0].battle.len(), 2);
            assert_eq!(e.game().players[0].trash.len(), 2);
            e = Engine::restore(
                serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap(),
                &reg,
            );
            let mut selected = order;
            selected.push(3);
            assert_eq!(
                e.resume(Answer::Optional(Some(Box::new(Answer::Indices(selected))))),
                StepResult::Idle
            );
            let host = &e.committed().players[0].battle[0];
            assert_eq!(host.stack().len(), 4);
            assert_eq!(
                &host.stack()[..3],
                expected.iter().rev().cloned().collect::<Vec<_>>()
            );
            assert_eq!(host.stack_top().map(String::as_str), Some("ST17-02"));
            assert_eq!(e.game().memory, 8);
            assert!(e.game().players[0].trash.is_empty());
        }
    }

    #[test]
    fn start_of_main_gains_memory_with_opponent_digimon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing → Main fires the trigger
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST17-10"]));
        g.players[1].battle.push(stack_of(2, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 1);
    }

    // §15-8-4-4-1: without the placement cost's own ingredients (a [Terriermon] host, a [Gargomon]
    // and a [Rapidmon] in the trash) the [Main] is not declarable.
    #[test]
    fn main_not_offered_without_the_placement_cost() {
        use crate::legal_actions;
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["ST17-10"])); // Henry
        g.players[0].battle.push(stack_of(2, &["ST17-02"])); // a [Terriermon] host
        g.players[0].hand = vec!["ST17-08".into()]; // MegaGargomon in hand
        // The trash holds neither Gargomon nor Rapidmon → the cost can't be paid.
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "an unpayable placement cost is not declarable"
        );
        g.players[0].trash = vec!["ST17-05".into(), "ST17-07".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "with the cost payable the [Main] is offered"
        );
    }

    // §15-7-5 (ruling 99): with the placement cost payable the [Main] is declarable even with no
    // [MegaGargomon] in hand. Activating really places all three cards under the host, the digivolve
    // half does nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_main_is_declarable_with_no_megagargomon_in_hand() {
        use crate::legal_actions;
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["ST17-10"]));
        g.players[0].battle.push(stack_of(2, &["ST17-02"]));
        g.players[0].trash = vec!["ST17-05".into(), "ST17-07".into()];
        // no MegaGargomon in hand
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the placement cost is payable, so the [Main] is declarable"
        );
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // the activation gate
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert!(
            host.stack().contains(&"ST17-10".to_string())
                && host.stack().contains(&"ST17-05".to_string())
                && host.stack().contains(&"ST17-07".to_string()),
            "the cost really was paid — all three cards are under the host"
        );
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("ST17-02"),
            "the host is still Terriermon — nothing digivolved"
        );
        assert_eq!(c.memory, 8, "no digivolution cost was paid");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    #[test]
    fn main_combo_assembles_and_digivolves_into_megagargomon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["ST17-10"])); // Henry (self)
        g.players[0].battle.push(stack_of(2, &["ST17-02"])); // a [Terriermon] host
        g.players[0].hand = vec!["ST17-08".into()]; // MegaGargomon in hand
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["ST17-05".into(), "ST17-07".into()]; // Gargomon + Rapidmon
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                } // the activation gate
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                } // host pick (the Terriermon)
            };
        }
        let c = e.committed();
        // The host became MegaGargomon, with Henry + Gargomon + Rapidmon as digivolution cards.
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("ST17-08"));
        assert!(
            host.stack().contains(&"ST17-10".to_string()),
            "Henry placed under host"
        );
        assert!(
            host.stack().contains(&"ST17-05".to_string()),
            "Gargomon placed under host"
        );
        assert!(
            host.stack().contains(&"ST17-07".to_string()),
            "Rapidmon placed under host"
        );
        // Henry's own field instance is gone (placed under the host).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Henry left the field"
        );
        // Trash no longer holds Gargomon / Rapidmon.
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST17-05".to_string())
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST17-07".to_string())
        );
        // Cost 4 paid (memory 8 → 4) and the host gained ＜Rush＞.
        assert_eq!(c.memory, 4);
        assert!(crate::has_keyword(c, &reg, 2, Property::Rush));
    }

    #[test]
    fn paid_placement_preserves_decline_and_failed_digivolution_has_no_rush() {
        for blocked in [false, true] {
            let reg = reg();
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 8;
            g.players[0].battle = vec![stack_of(1, &["ST17-10"]), stack_of(2, &["ST17-02"])];
            if blocked {
                g.players[0].battle[1].buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Digivolve),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].hand = vec!["ST17-08".into()];
            g.players[0].deck = vec!["T-OPP".into()];
            g.players[0].trash = vec!["ST17-05".into(), "ST17-07".into()];
            let mut e = Engine::new(g, &reg);
            let action = Action::ActivateMain { iid: 1 };
            assert!(
                crate::legal_actions(e.game(), &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            assert_eq!(
                crate::cards::common::act_with_placement_order(&mut e, action),
                StepResult::AwaitDecision
            );
            let mut result = crate::cards::common::resume_with_placement_order(
                &mut e,
                Answer::Indices(vec![0, 1, 2, 3]),
            );
            if result == StepResult::AwaitDecision {
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseCards { min: 0, .. }
                ));
                assert_eq!(e.game().players[0].battle.len(), 1);
                assert_eq!(e.game().players[0].battle[0].stack().len(), 4);
                result = crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Indices(if blocked { vec![0] } else { vec![] }),
                );
            } else {
                assert!(
                    blocked,
                    "paid placement must still offer the may-digivolve choice"
                );
            }
            assert_eq!(result, StepResult::Idle);
            let c = e.committed();
            assert_eq!(c.memory, 8);
            assert_eq!(c.players[0].hand, vec!["ST17-08".to_string()]);
            assert_eq!(c.players[0].deck.len(), 1);
            assert!(c.players[0].trash.is_empty());
            assert_eq!(c.players[0].battle.len(), 1);
            assert_eq!(c.players[0].battle[0].stack().len(), 4);
            assert_eq!(
                c.players[0].battle[0].stack_top().map(String::as_str),
                Some("ST17-02")
            );
            assert!(!crate::has_keyword(c, &reg, 2, Property::Rush));
        }
    }

    // box #2 [Security]: a checked Henry Wong plays himself to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // the opponent attacks into p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // the attacker
        g.players[0].security = vec!["ST17-10".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST17-10")),
            "the Tamer played itself from security"
        );
        assert_eq!(c.memory, -3, "played without paying the cost");
        assert!(
            c.players[0].security.is_empty(),
            "the security card checked"
        );
    }

    // §15-7-4: declining the gate places nothing and leaves Henry on the field.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["ST17-10"]));
        g.players[0].battle.push(stack_of(2, &["ST17-02"]));
        g.players[0].hand = vec!["ST17-08".into()];
        g.players[0].trash = vec!["ST17-05".into(), "ST17-07".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Henry stayed on the field"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(1),
            "nothing was placed under the [Terriermon]"
        );
        assert_eq!(c.players[0].trash.len(), 2, "the trash is untouched");
        assert_eq!(c.memory, 8, "no digivolution cost was paid");
    }

    /// §2-3-1-2: 「「ガルゴモン」と「ラピッドモン」1枚ずつ」 — both bare. A [MegaGargomon] holds
    /// "Gargomon" and a [BlackGargomon] holds it too, and neither pays; and when a [MegaGargomon]
    /// sits AHEAD of the real [Gargomon] in the trash, the real one is the card taken.
    #[test]
    fn a_lookalike_in_the_trash_is_neither_the_cost_nor_the_card_taken() {
        use crate::legal_actions;
        static BLACK_GARGOMON: CardDef = CardDef {
            number: "T-BGARGO",
            name: "ブラックガルゴモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &TERRIERMON,
            &GARGOMON,
            &RAPIDMON,
            &MEGAGARGOMON,
            &BLACK_GARGOMON,
            &OPP,
        ]);
        let board = |trash: &[&str]| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 8;
            g.next_iid = 50;
            g.players[0].battle.push(stack_of(1, &["ST17-10"]));
            g.players[0].battle.push(stack_of(2, &["ST17-02"]));
            g.players[0].trash = trash.iter().map(|c| (*c).into()).collect();
            g
        };
        let main = Action::ActivateMain { iid: 1 };
        assert!(
            !legal_actions(&board(&["T-BGARGO", "ST17-07"]), &reg)
                .expect("board query settles")
                .contains(&main),
            "[BlackGargomon] holds the name but is not [Gargomon]"
        );
        assert!(
            !legal_actions(&board(&["ST17-08", "ST17-07"]), &reg)
                .expect("board query settles")
                .contains(&main),
            "[MegaGargomon] holds the name but is not [Gargomon] either"
        );

        // A [MegaGargomon] sits in front of the real [Gargomon]: the real one is what moves.
        let mut e = Engine::new(board(&["ST17-08", "ST17-05", "ST17-07"]), &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, main);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3]),
                    )
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![2]))
                }
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            ["ST17-08"],
            "the [MegaGargomon] stayed in the trash; [Gargomon] and [Rapidmon] were placed"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Terriermon host");
        assert!(
            host.stack().iter().any(|x| x == "ST17-05"),
            "the real [Gargomon] is under the host, got {:?}",
            host.stack()
        );
    }
}
