//! P-094 Destromon（デストロモン） — Digimon, black, play 10.
//! Lv.5, DP 10000, Ultimate / Unknown / 不明.
//! Digivolve: black Lv.4: Cost 5.
//! Effect: 【登場時】【進化時】登場コスト合計3以下になるように相手のデジモンとテイマーを選び、選んだデジモンとテイマー全てを消滅させる。このデジモンの進化元の「ベムモン」1枚ごとに、この効果で選べる登場コスト合計の上限+1。
//! [特殊登場] デジクロス-1:「スナッチモン」×「ベムモン」4枚登場するとき、手札/バトルエリアからこのカードの下に置ける。1枚ごとに登場コストをマイナスする
//! Inherited: 【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分の「ラグナモン」の進化元から、「ベムモン」2枚をデッキの下に戻すことで、アタックの対象をこのデジモンに変更する。
//! Security: none

use crate::cards::prelude::*;

fn delete_budget(ctx: &Ctx) -> RunResult {
    let count = ctx
        .self_iid
        .clone()
        .and_then(|me| ctx.game.instance(&me))
        .map_or(3_i32, |i| {
            i.under_cards(ctx.registry)
                .filter(|(_, c)| crate::card_query::catalog::p_094::VEMMON_MAIN.matches(c))
                .fold(3_i32, |cap, _| cap.saturating_add(1))
        });
    let options = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|c| c.is_digimon() || c.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let targets = ctx.pick_from_iids_sum_capped_play_cost_prompt(
        options,
        count,
        &crate::decision::prompt::catalog::p_094::DELETE_PICK,
    )?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-094",
    name: "デストロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    play_cost: CardNumber::new(10),
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    form: Form::Ultimate,
    attribute: Attribute::Unknown,
    traits: &[TypeTrait::UNKNOWN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: NameRequirement::Exact(&["スナッチモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: NameRequirement::Exact(&["ベムモン"]),
                max: 4,
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Choose any number of your opponent's Digimon and Tamers so that their play cost total is up to 3 and delete them. For each [Vemmon] in this Digimon's digivolution cards, add 1 to the maximum play cost total this effect can choose.",
                "【登場時】【進化時】登場コスト合計3以下になるように相手のデジモンとテイマーを選び、選んだデジモンとテイマー全てを消滅させる。このデジモンの進化元の「ベムモン」1枚ごとに、この効果で選べる登場コスト合計の上限+1。",
                "【登場時】【進化時】選擇對方的數碼寶貝和馴獸師合計在登場消耗值3以內，消滅全數所選擇的數碼寶貝和馴獸師。此數碼寶貝的進化元卡每有1張「異眼獸」，使用此效果可以選擇的登場消耗值合計上限+1。",
                "【登场时】【进化时】选择对方登场费用合计不高于3的数码宝贝和驯兽师，消灭所有被选中的数码宝贝和驯兽师。此数码宝贝的进化源中每存在1张“贝姆兽”，通过此效果可以选择的登场费用合计的上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by returning 2 [Vemmon] from one of your [Galacticmon]'s digivolution cards to the bottom of the deck, switch the target of attack to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分の「ラグナモン」の進化元から、「ベムモン」2枚をデッキの下に戻すことで、アタックの対象をこのデジモンに変更する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從我方「末日浩劫獸」的進化元中，將２張「異眼獸」放回卡組下面，攻擊對象變為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可将我方“诸神黄昏兽”进化源中的2张“贝姆兽”放回到卡组最下方，并将攻击对象变更为此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_budget(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(
                        &crate::decision::prompt::catalog::p_094::SWITCH_GATE,
                    ),
                    payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
                        host: CostPlacementHost::Field {
                            candidates: |ctx| {
                                ctx.all_digimons(
                                    Filter::your_digimon().matches_name(
                                        &crate::card_query::catalog::p_094::GALACTICMON,
                                    ),
                                )
                            },
                            prompt: &crate::decision::prompt::catalog::p_094::GALACTIC_PICK,
                            auto_single: true,
                        },
                        accept: |c| crate::card_query::catalog::p_094::VEMMON_INHERITED.matches(&c),
                        count: CostCardCount::Exact(2),
                        distinct_names: false,
                        auto_all: false,
                        prompt: &crate::decision::prompt::catalog::p_094::VEMMON_PICK,
                    }),
                    benefit: &EffectStage::Process(|ctx, _| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(Outcome::Nothing);
                        };
                        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
                            target: AttackTarget::Digimon(me),
                        }]))
                    }),
                }),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-GHOST-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-GHOST-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert!(e.decision().unwrap().is_explained());
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let mut twin = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap(),
            r,
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                serde_json::to_value(e.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap(),
                serde_json::to_value(twin.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap()
            );
        }
        let s = e.resume(a.clone());
        assert_eq!(twin.resume(a), s);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(twin.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(twin.events()).unwrap()
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
        }
        s
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut s: StepResult, accept: bool) {
        for _ in 0..80 {
            if s != StepResult::AwaitDecision {
                assert_eq!(s, StepResult::Idle);
                return;
            }
            let d = e.decision().unwrap();
            let raw = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                        Answer::Iids(vec![options[0]])
                    }
                    DecisionKind::ChooseCards { min, .. } => Answer::Indices(
                        (0..usize::from(if accept && *min == 0 { 1 } else { *min })).collect(),
                    ),
                    DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                        options
                            .iter()
                            .take(usize::from(if accept && *min == 0 { 1 } else { *min }))
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(accept),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected decision {other:?}"),
                }
            };
            s = answer(e, r, raw);
        }
        panic!("resolution did not finish");
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action, accept: bool) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s, accept);
    }
    fn attack<'a>(e: &mut Engine<'a>, r: &'a Registry, attacker: crate::Iid, accept: bool) {
        act(
            e,
            r,
            Action::Attack {
                attacker,
                target: crate::AttackTargetData::Player,
            },
            accept,
        );
    }

    static VEMMON: CardDef = CardDef {
        number: "T-GHOST-VEMMON",
        name: "ベムモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SNATCH: CardDef = CardDef {
        number: "T-GHOST-SNATCH",
        name: "スナッチモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static GALACTIC: CardDef = CardDef {
        number: "T-GHOST-GALACTIC",
        name: "ラグナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TINY: CardDef = CardDef {
        number: "T-GHOST-TINY",
        name: "Tiny",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-GHOST-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    fn budget_registry() -> Registry {
        let mut c = crate::cards::all_cards();
        c.extend([&FILL, &HOST, &VEMMON, &SNATCH, &GALACTIC, &TINY, &TAMER]);
        Registry::new(c)
    }
    #[test]
    fn on_play_combined_digimon_and_tamer_budget_three_deletes_actual_pair() {
        let r = budget_registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![
            inst(8, &[TINY.number]),
            inst(9, &[TAMER.number]),
            inst(10, &[SNATCH.number]),
        ];
        let mut e = Engine::new(g, &r);
        let a = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        let s = answer(&mut e, &r, Answer::Iids(vec![8, 9]));
        finish(&mut e, &r, s, false);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.committed().players[1].battle[0].iid, 10);
        assert_eq!(e.committed().players[1].trash.len(), 2);
    }
    #[test]
    fn digivolution_budget_adds_each_exact_under_vemmon_not_other_sources() {
        let r = budget_registry();
        for count in [0, 2, 3] {
            let mut g = game();
            let mut stack = vec![VEMMON.number; count];
            stack.extend([FILL.number, SNATCH.number]);
            g.players[0].battle = vec![inst(1, &stack)];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[1].battle = vec![inst(9, &[SNATCH.number])];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                false,
            );
            assert_eq!(e.committed().players[1].battle.is_empty(), count == 3);
            assert_eq!(e.committed().memory, 5);
        }
    }
    #[test]
    fn real_digixros_uses_one_snatchmon_and_four_vemmon_for_five_discount() {
        let r = budget_registry();
        let mut g = game();
        g.players[0].hand = vec![
            CARD.number.into(),
            SNATCH.number.into(),
            VEMMON.number.into(),
            VEMMON.number.into(),
            VEMMON.number.into(),
            VEMMON.number.into(),
        ];
        let mut e = Engine::new(g, &r);
        let action = Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![],
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        let indices = match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseMaterials {
                options,
                constraints,
                ..
            } => {
                assert_eq!(
                    options,
                    &[
                        SNATCH.number,
                        VEMMON.number,
                        VEMMON.number,
                        VEMMON.number,
                        VEMMON.number
                    ]
                );
                let indices = (0..options.len()).collect::<Vec<_>>();
                assert!(constraints.accepts(&indices));
                indices
            }
            other => panic!("expected DigiXros material decision, got {other:?}"),
        };
        let step = answer(&mut e, &r, Answer::Indices(indices));
        finish(&mut e, &r, step, false);
        assert_eq!(e.committed().memory, 5);
        assert_eq!(e.committed().players[0].battle[0].stack().len(), 6);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack()
                .iter()
                .filter(|c| c.as_str() == VEMMON.number)
                .count(),
            4
        );
    }
    #[test]
    fn inherited_two_from_one_galacticmon_switches_attack_and_only_once() {
        let r = budget_registry();
        for count in [1, 2, 4] {
            let mut g = game();
            g.turn = 1;
            g.memory = -10;
            let mut stack = vec![VEMMON.number; count];
            stack.extend([CARD.number, GALACTIC.number]);
            g.players[0].battle = vec![inst(1, &stack)];
            g.players[1].battle = vec![inst(9, &[HOST.number]), inst(10, &[HOST.number])];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 9, true);
            assert_eq!(
                e.committed().players[0].security.len(),
                if count >= 2 { 5 } else { 4 }
            );
            assert_eq!(
                e.committed().players[0].battle[0].stack().len(),
                if count >= 2 { count } else { count + 2 }
            );
            assert_eq!(
                e.committed().players[0].deck.len(),
                if count >= 2 { 22 } else { 20 }
            );
            if count == 4 {
                attack(&mut e, &r, 10, true);
                assert_eq!(e.committed().players[0].security.len(), 4);
                assert_eq!(e.committed().players[0].deck.len(), 22);
            }
        }
    }
    #[test]
    fn two_vemmon_cannot_be_pooled_from_two_separate_galacticmon() {
        let r = budget_registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![
            inst(1, &[VEMMON.number, CARD.number, GALACTIC.number]),
            inst(2, &[VEMMON.number, GALACTIC.number]),
        ];
        g.players[1].battle = vec![inst(9, &[HOST.number])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 9, true);
        assert_eq!(e.committed().players[0].security.len(), 4);
        assert_eq!(e.committed().players[0].deck.len(), 20);
        assert_eq!(e.committed().players[0].battle[0].stack().len(), 3);
        assert_eq!(e.committed().players[0].battle[1].stack().len(), 2);
    }
    #[test]
    fn successful_payment_does_not_override_attack_target_switch_prohibition() {
        let r = budget_registry();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(
            1,
            &[VEMMON.number, VEMMON.number, CARD.number, GALACTIC.number],
        )];
        g.players[0].hand = vec![FILL.number.into(); 8];
        g.players[1].battle = vec![inst(9, &["BT13-029"])];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 9, true);
        assert_eq!(e.committed().players[0].security.len(), 4);
        assert_eq!(e.committed().players[0].deck.len(), 22);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            [CARD.number, GALACTIC.number]
        );
        assert_eq!(e.committed().players[1].battle.len(), 1);
    }
}
