//! P-240 アルクトゥルスモン — digimon; purple/black; play 13; Lv 6; DP 13000.
//! Form: Mega; Attribute: Virus; Traits: 竜人型/VB.
//! Digivolve: [{"colors": ["purple", "black"], "cost": 5, "level": 5}].
//! effect: [特殊進化] 〔進化〕「ガンマモン」の記述があるLv.5/特徴「VB」を持つLv.5:コスト4
//! effect: ≪衝突≫≪貫通≫≪再起動≫≪ブロッカー≫【登場時】【進化時】相手のデジモン1体を≪退化3≫。その後、自分のトラッシュから、「ガンマモン」の記述があるか特徴「VB」を持つカード2枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。【消滅時】自分の手札/トラッシュから、「プロキシマモン」1枚をコストを支払わず登場できる。
//! effect: [特殊登場] アセンブリ-6:「ガンマモン」の記述があるか特徴「VB」を持つ、Lv.5×Lv.4×Lv.3
//! inherited_effect: 【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。
//! Q&A: Q6924, Q6925, Q6926.
use crate::card_query::catalog::p_240 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_240::*;

static PAYMENT: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: |d| query::GAMMAMON.matches(&d) || query::VB.matches(&d),
        count: CostCardCount::Exact(2),
        auto_all: false,
        prompt: &PICK,
        below_top: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &HOST)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::GrantEffect {
            targets: vec![target],
            source: "P-240".to_string(),
            effect_idx: 4,
            expires: until_their_turn_end(ctx),
        }]))
    }),
});
static MAIN: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), false, &DE_DIGIVOLVE)?
            .into_iter()
            .map(|iid| Op::DeDigivolve { iid, max: 3 })
            .collect())
    },
    next: &PAYMENT,
};
fn inherited(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    ctx.activate_selection(&GATE, |_| {
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(target),
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn forced(ctx: &Ctx) -> RunResult {
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-240",
    name: "アルクトゥルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DRAGONKIN, TypeTrait::VB],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::Gammamon),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["VB"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Collision,
        Property::Piercing,
        Property::Reboot,
        Property::Blocker,
    ],
    assembly: Some(AssemblyReq {
        discount: 6,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                is: |d| query::ASSEMBLY_GAMMA.matches(&d) || query::ASSEMBLY_VB.matches(&d),
                count: 1,
                level: Some(5),
            },
            AssemblySlot {
                is: |d| query::ASSEMBLY_GAMMA.matches(&d) || query::ASSEMBLY_VB.matches(&d),
                count: 1,
                level: Some(4),
            },
            AssemblySlot {
                is: |d| query::ASSEMBLY_GAMMA.matches(&d) || query::ASSEMBLY_VB.matches(&d),
                count: 1,
                level: Some(3),
            },
        ]),
        distinct_names: false,
    }),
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
                "[On Play] [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, by placing 2 cards with [Gammamon] in their texts or the [VB] trait from your trash as this Digimon's bottom digivolution cards, give 1 of your opponent's Digimon \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体を≪退化3≫。その後、自分のトラッシュから、「ガンマモン」の記述があるか特徴「VB」を持つカード2枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、相手のデジモン1体に「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化3》。之後，從我方廢卡區中，將2張有記載「伽馬獸」或擁有「VB」特徵的卡片放置在此數碼寶貝的進化元下面，在對方回合結束前，造成對方1隻數碼寶貝「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化3》。此后，可从我方的废弃区中，将2张记述有“伽马兽”或拥有“VB”特征的卡牌置于此数码宝贝进化源最下方，直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的主要阶段开始时】用此数码宝贝攻击。”效果。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Proximamon] from your hand or trash without paying the cost.\n",
                "【消滅時】自分の手札/トラッシュから、「プロキシマモン」1枚をコストを支払わず登場できる。\n",
                "【消滅時】從我方手牌/廢卡區中，1張「比鄰星獸」不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张“比邻星兽”。\n【",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］ 對方數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[4],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝攻击。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
                PassiveEffectRef::Property(3),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Collision＞ ＜Piercing＞ ＜Reboot＞ ＜Blocker＞",
                "≪衝突≫≪貫通≫≪再起動≫≪ブロッカー≫",
                "《衝突》《貫通》《再起動》《格擋》",
                "《冲突》《贯通》《重启》《阻挡者》",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    play_one_card_from_zones_gated(
                        ctx,
                        &[Zone::Hand, Zone::Trash],
                        |d| query::PROXIMA.matches(&d),
                        &GATE,
                    )
                },
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: inherited,
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| forced(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, step: StepResult, accept: bool) {
        finish_expecting_refusals(e, r, step, accept, &[]);
    }
    fn finish_expecting_refusals<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        expected: &[Refusal],
    ) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice =
                if e.decision().expect("actual decision").prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![])
                } else if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                    Answer::Optional(None)
                } else {
                    match kind.selection_kind() {
                        DecisionKind::OrderCards {
                            selected,
                            constraints,
                            ..
                        } => Answer::Indices(
                            constraints
                                .complete_order(selected, selected)
                                .expect("explicit complete displayed order"),
                        ),
                        _ => crate::card_test_choices::first_complete_selection(kind),
                    }
                };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            e.refusals(),
            expected,
            "completed legal scenario refused unexpected processing: {}",
            serde_json::json!({
                "refusals": e.refusals(),
                "decision": e.decision(),
                "seat0_events": e.event_log().project(EventViewer::Seat(0)),
                "seat1_events": e.event_log().project(EventViewer::Seat(1)),
                "completed": e.completed_steps().iter().map(|step| serde_json::json!({
                    "action": step.action,
                    "actor": step.actor,
                    "turn_count": step.turn_count,
                    "refusals": step.refusals,
                    "notes": step.notes,
                    "seat0_events": step.events.project(EventViewer::Seat(0)),
                    "seat1_events": step.events.project(EventViewer::Seat(1)),
                })).collect::<Vec<_>>()
            })
        );
    }

    static MATERIAL3: CardDef = CardDef {
        number: "T537-L-M3",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static MATERIAL4: CardDef = CardDef {
        number: "T537-L-M4",
        name: "Material4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        traits: &[TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static MATERIAL5: CardDef = CardDef {
        number: "T537-L-M5",
        name: "Material5",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static PROXIMA: CardDef = CardDef {
        number: "T537-L-PROX",
        name: "プロキシマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-L-DRIVER",
        name: "Driver",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx.all_digimons(Filter::your_digimon()).first().cloned()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &MATERIAL3, &MATERIAL4, &MATERIAL5, &PROXIMA, &DRIVER,
        ])
    }
    #[test]
    fn partial_trash_payment_never_grants_attack_but_de_digivolve_still_resolves() {
        let r = registry();
        let mut g = setup();
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![MATERIAL3.number.into()];
        g.players[1].battle = vec![Instance::new(
            20,
            vec![
                MATERIAL3.number.into(),
                MATERIAL4.number.into(),
                MATERIAL5.number.into(),
            ],
        )];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        finish_expecting_refusals(
            &mut e,
            &r,
            step,
            true,
            &[Refusal::new(Some(100), FailReason::NoChange)],
        );
        assert_eq!(e.committed().players[1].battle[0].stack().len(), 2);
        assert!(e.committed().players[1].battle[0].installed().is_empty());
        assert_eq!(
            e.committed().players[0].trash,
            vec![MATERIAL3.number.to_string()]
        );
        assert_eq!(e.committed().memory, -3);
        assert_eq!(e.committed().turn, 1);
    }
    #[test]
    fn full_trash_payment_grants_opponent_own_main_attack_and_places_at_bottom() {
        for initially_resting in [true, false] {
            let r = registry();
            let mut g = setup();
            g.memory = 9;
            g.players[0].battle = vec![Instance::new(100, vec![MATERIAL5.number.into()])];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash = vec![MATERIAL3.number.into(), MATERIAL4.number.into()];
            g.players[1].battle = vec![Instance::new(
                20,
                vec![MATERIAL3.number.into(), MATERIAL4.number.into()],
            )];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 100,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[0].battle[0].stack().len(), 4);
            assert_eq!(
                e.committed().players[0].battle[0].stack()[2],
                MATERIAL5.number
            );
            assert_eq!(e.committed().memory, 5);
            assert_eq!(e.committed().turn, 0);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_bottom()
                    .map(String::as_str),
                Some(MATERIAL4.number)
            );
            assert_eq!(
                e.committed().players[0].battle[0].stack()[1],
                MATERIAL3.number
            );
            assert_eq!(e.committed().players[1].battle[0].installed().len(), 1);
            let boss = e.committed().players[0].battle[0].iid;
            // The paired trusted starting boards differ only in the boss's orientation.
            let mut before_opponent_turn = e.committed().clone();
            before_opponent_turn.players[0].battle[0].suspended = initially_resting;
            let mut e = Engine::new(before_opponent_turn, &r);
            let expected = if initially_resting {
                vec![]
            } else {
                vec![Refusal::new(Some(boss), FailReason::NoChange)]
            };
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish_expecting_refusals(&mut e, &r, step, true, &expected);
            let refused = e
                .completed_steps()
                .iter()
                .filter(|step| !step.refusals.is_empty())
                .collect::<Vec<_>>();
            assert_eq!(refused.len(), usize::from(!initially_resting));
            if let Some(step) = refused.first() {
                assert_eq!(step.action, Some(Action::OpenTurn));
                assert_eq!(step.actor, 1);
                assert_eq!(step.turn_count, 6);
                assert_eq!(step.refusals, expected);
            }
            assert!(e.notes().is_empty());
            assert!(e.completed_steps().iter().all(|step| step.notes.is_empty()));
            for seat in [0, 1] {
                let events = e.event_log().project(EventViewer::Seat(seat));
                assert_eq!(events.iter().filter(|event| matches!(event, ClientEvent::SuspendChanged{card,suspended:false} if card.iid == Some(boss))).count(), usize::from(initially_resting));
                assert!(events.iter().any(|event| matches!(event,ClientEvent::EffectActivated{effect_ref:Some(effect),source,granted:true,..} if effect.card==CARD.number && effect.id=="granted-1" && source.iid==Some(20))));
                assert!(events.iter().any(|event| matches!(event, ClientEvent::AttackDeclared{attacker,..} if attacker.iid==Some(20))));
                assert!(
                    events.iter().any(|event| matches!(
                        event,
                        ClientEvent::SecurityChecked { player: 0, .. }
                    ))
                );
            }
            assert!(!e.committed().players[0].battle[0].suspended);
            assert!(e.committed().players[1].battle.is_empty());
            assert_eq!(e.committed().players[0].security.len(), 4);
        }
    }
    #[test]
    fn assembly_requires_the_three_distinct_levels_and_pays_discount() {
        let r = registry();
        let mut g = setup();
        g.memory = 9;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![
            MATERIAL3.number.into(),
            MATERIAL4.number.into(),
            MATERIAL5.number.into(),
        ];
        let action = Action::Assembly {
            player: 0,
            hand_idx: 0,
            trash_indices: Vec::new(),
        };
        let mut e = Engine::new(g, &r);
        assert!(legal_actions(e.game(), &r).unwrap().contains(&action));
        let step = input(&mut e, &r, Ok(action));
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().memory, 2);
        assert_eq!(e.committed().players[0].battle[0].stack().len(), 4);
    }

    #[test]
    fn assembly_rejects_duplicate_missing_and_unqualified_materials_at_both_seats() {
        let r = registry();
        for player in [0, 1] {
            for materials in [
                vec![MATERIAL3.number, MATERIAL3.number, MATERIAL5.number],
                vec![MATERIAL3.number, MATERIAL4.number],
                vec![FILL.number, MATERIAL4.number, MATERIAL5.number],
            ] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[player].hand = vec![CARD.number.into()];
                g.players[player].trash = materials.into_iter().map(|card| card.into()).collect();
                let e = Engine::new(g, &r);
                assert!(
                    !legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&Action::Assembly {
                            player,
                            hand_idx: 0,
                            trash_indices: Vec::new(),
                        })
                );
            }
        }
    }

    static RED_VB5: CardDef = CardDef {
        number: "T537-L-RED-VB5",
        name: "VB source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static RED5: CardDef = CardDef {
        number: "T537-L-RED5",
        name: "Unrelated source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    static RED_GAMMA5: CardDef = CardDef {
        number: "T537-L-RED-GAMMA5",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    #[test]
    fn special_text_and_vb_evolution_pay_four_and_reject_wrong_source_or_level_at_both_seats() {
        let r = Registry::new(vec![&CARD, &FILL, &RED_VB5, &RED_GAMMA5, &RED5, &MATERIAL4]);
        for player in [0, 1] {
            for (source, allowed) in [
                (&RED_VB5, true),
                (&RED_GAMMA5, true),
                (&RED5, false),
                (&MATERIAL4, false),
            ] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[player].battle = vec![Instance::new(1, vec![source.number.into()])];
                g.players[player].hand = vec![CARD.number.into()];
                let mut e = Engine::new(g, &r);
                let action = Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1,
                };
                assert_eq!(
                    legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&action),
                    allowed
                );
                if allowed {
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().memory, if player == 0 { 5 } else { -5 });
                    assert_eq!(
                        e.committed().players[player].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }

    #[test]
    fn all_four_printed_keywords_are_live_only_as_top_card() {
        let r = registry();
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![CARD.number.into(), PROXIMA.number.into()]),
            Instance::new(3, vec![FILL.number.into()]),
        ];
        let e = Engine::new(g, &r);
        for property in [
            Property::Collision,
            Property::Piercing,
            Property::Reboot,
            Property::Blocker,
        ] {
            assert!(has_keyword(e.game(), &r, 1, property));
            assert!(!has_keyword(e.game(), &r, 2, property));
            assert!(!has_keyword(e.game(), &r, 3, property));
        }
    }
    #[test]
    fn deletion_free_plays_exact_proximamon_from_trash() {
        let r = registry();
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into()]),
            Instance::new(2, vec![DRIVER.number.into()]),
        ];
        g.players[0].trash = vec![PROXIMA.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
        finish(&mut e, &r, step, true);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == PROXIMA.number))
        );
        assert_eq!(e.committed().memory, 9);
    }
    #[test]
    fn inherited_opponent_attack_can_redirect_to_carrier() {
        let r = registry();
        let mut g = setup();
        g.turn = 1;
        g.memory = -9;
        g.players[0].battle = vec![Instance::new(
            1,
            vec![CARD.number.into(), PROXIMA.number.into()],
        )];
        g.players[1].battle = vec![Instance::new(20, vec![MATERIAL3.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            }),
        );
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step, true);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().players[0].security.len(), 5);
    }

    #[test]
    fn on_play_full_payment_uses_legal_gauge_and_runs_automatic_opponent_attack() {
        let r = registry();
        let mut g = setup();
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![MATERIAL3.number.into(), MATERIAL4.number.into()];
        g.players[1].battle = vec![Instance::new(
            20,
            vec![MATERIAL3.number.into(), MATERIAL4.number.into()],
        )];
        let mut e = Engine::new(g, &r);
        let mut step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        assert_eq!(step, StepResult::AwaitDecision);
        let expected = vec![Refusal::new(Some(100), FailReason::NoChange)];
        let mut saw_played_receipt = false;
        for _ in 0..49 {
            let played = e
                .completed_steps()
                .iter()
                .filter(|step| {
                    step.action == Some(Action::PlayFromHand { player: 0, idx: 0 })
                        && step.actor == 0
                })
                .collect::<Vec<_>>();
            assert!(played.len() <= 1);
            if let Some(played) = played.first() {
                assert!(!saw_played_receipt, "one actual PlayFromHand completion");
                assert!(played.refusals.is_empty());
                assert!(played.notes.is_empty());
                for seat in [0, 1] {
                    assert!(played.events.project(EventViewer::Seat(seat)).iter().any(|event| matches!(event,ClientEvent::EffectActivated{effect_ref:Some(effect),source,timing:Some(EffectTiming::OnPlay),granted:false,..} if effect.card==CARD.number&&effect.id=="main-1"&&source.iid==Some(100))));
                }
                saw_played_receipt = true;
            }
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = e.decision().expect("actual pause");
            let choice = if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                match decision.kind.selection_kind() {
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(
                        constraints
                            .complete_order(selected, selected)
                            .expect("complete displayed order"),
                    ),
                    kind => crate::card_test_choices::first_complete_selection(kind),
                }
            };
            step = answer(&mut e, &r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(
            saw_played_receipt,
            "completed actor0 PlayFromHand was observed before its next answer"
        );
        assert_eq!(e.refusals(), expected.as_slice());
        assert_eq!(e.committed().players[0].battle[0].iid, 100);
        assert_eq!(e.committed().players[0].battle[0].stack().len(), 3);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_bottom()
                .map(String::as_str),
            Some(MATERIAL4.number)
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack()[1],
            MATERIAL3.number
        );
        assert_eq!(
            e.committed().players[0].trash,
            vec![FILL.number.to_string()]
        );
        assert_eq!(e.committed().memory, -3);
        assert_eq!(e.committed().turn, 1);
        assert!(e.notes().is_empty());
        let refused = e
            .completed_steps()
            .iter()
            .filter(|step| !step.refusals.is_empty())
            .collect::<Vec<_>>();
        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].action, Some(Action::OpenTurn));
        assert_eq!(refused[0].actor, 1);
        assert_eq!(refused[0].refusals, expected);
        let opened = e
            .completed_steps()
            .iter()
            .filter(|step| step.action == Some(Action::OpenTurn) && step.actor == 1)
            .collect::<Vec<_>>();
        assert_eq!(opened.len(), 1);
        assert_eq!(opened[0].refusals, expected);
        assert!(opened[0].notes.is_empty());
        for seat in [0, 1] {
            let events = opened[0].events.project(EventViewer::Seat(seat));
            assert!(events.iter().any(|event|matches!(event,ClientEvent::EffectActivated{effect_ref:Some(effect),source,granted:true,..} if effect.card==CARD.number&&effect.id=="granted-1"&&source.iid==Some(20))));
            assert!(events.iter().any(|event|matches!(event,ClientEvent::AttackDeclared{attacker,..} if attacker.iid==Some(20))));
            assert!(
                events
                    .iter()
                    .any(|event| matches!(event, ClientEvent::SecurityChecked { player: 0, .. }))
            );
        }
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().players[0].security.len(), 4);
    }
}
