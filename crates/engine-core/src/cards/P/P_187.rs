//! P-187 Mastemon / マスティモン — digimon; purple,yellow.
//! Lv: 6; DP: 13000; play cost: 13; form: Mega; attribute: Vaccine.
//! Traits: 天使型.
//! Digivolve: [{"colors": ["purple", "yellow"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [DNA Digivolve] Purple Lv.5 + yellow Lv.5: Cost 0 Stack the 2 specified Digimon and digivolve unsuspended.
//! effect (en): [When Digivolving] ＜Recovery +1 ≪Deck≫＞. Then, if DNA digivolving, by placing 1 other Digimon or Tamer as the top or bottom security card, trash your opponent's top security card.[When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card, you may play 1 purple or yellow Digimon card with 6000 DP or less from your hand or trash without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔ジョグレス〕紫Lv.5+黄Lv.5:コスト0 指定のデジモン2体を重ね、アクティブで進化する
//! effect (ja): 【進化時】≪リカバリー+1《デッキ》≫。その後、ジョグレス進化していたなら、他のデジモン/テイマー1体をセキュリティの上か下に置くことで、相手のセキュリティを上から1枚破棄する。【進化時】【アタック時】[ターンに1回]自分のセキュリティを上から1枚破棄することで、自分の手札/トラッシュから、DP6000以下の紫/黄のデジモンカード1枚をコストを支払わずに登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔合體進化〕紫Lv.5+黃Lv.5:消耗值0 將2隻指定的數碼寶貝重疊，以活動狀態進化【進化時】《復活+1《卡組》》。之後，若進行合體進化，將1隻其他的數碼寶貝/馴獸師放置在安全區上面或下面，並從對方安全區最上面廢除1張卡片。【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，並從我方手牌/廢卡區中，1張DP值6000以下的紫色/黃色數碼寶貝卡不需耗費消耗值即可登場。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔合步〕紫色Lv.5+黄色Lv.5：费用0 将指定的2只数码宝贝重叠，以活跃状态进化
//! effect (zh-Hans): 【进化时】《恢复+1〈卡组〉》。此后，若进行了合步进化，则可将另1只数码宝贝/驯兽师置于安防区的最上方或最下方，并丢弃对方安防区最上方的1张卡牌。
//! effect (zh-Hans): 【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并可以从我方的手牌/废弃区中，不支付费用登场1张DP不高于6000的紫色/黄色数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q4631, Q4632.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_187::*;

fn candidates(ctx: &Ctx) -> Vec<Iid> {
    (0..2)
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| Some(i.iid()) != ctx.self_iid)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
static DNA_PAYMENT: EffectStage = EffectStage::If {
    condition: |ctx, _| matches!(ctx.event, Event::Digivolved { dna: true, .. }),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE),
        payment: CostPlan::Either {
            first: (
                &TOP,
                AlternativeCost::FieldToSecurity {
                    candidates,
                    top: true,
                    face_up: false,
                },
            ),
            second: (
                &BOTTOM,
                AlternativeCost::FieldToSecurity {
                    candidates,
                    top: false,
                    face_up: false,
                },
            ),
            prompt: &DESTINATION,
        },
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: 1,
            }]))
        }),
    }),
};
static RECOVER: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }])
    },
    next: &DNA_PAYMENT,
};
static PLAY_SMALL: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH),
    payment: CostPlan::One(CostPart::TrashSecurityTop {
        opponent: false,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ops_or_nothing(
            pick_free_play_from_zones_offered(
                ctx,
                &[Zone::Hand, Zone::Trash],
                |d| {
                    d.is_digimon_card()
                        && d.printed_dp().at_most(6000)
                        && (d.printed_colors().contains(&Color::Purple)
                            || d.printed_colors().contains(&Color::Yellow))
                },
                &PLAY,
            )?
            .into_iter()
            .collect(),
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "P-187",
    name: "マスティモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::ANGEL],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(5),
        },
        cost: 0,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Recovery +1 ≪Deck≫＞. Then, if DNA digivolving, by placing 1 other Digimon or Tamer as the top or bottom security card, trash your opponent's top security card.",
                "【進化時】≪リカバリー+1《デッキ》≫。その後、ジョグレス進化していたなら、他のデジモン/テイマー1体をセキュリティの上か下に置くことで、相手のセキュリティを上から1枚破棄する。",
                "【進化時】《復活+1《卡組》》。之後，若進行合體進化，將1隻其他的數碼寶貝/馴獸師放置在安全區上面或下面，並從對方安全區最上面廢除1張卡片。",
                "【进化时】《恢复+1〈卡组〉》。此后，若进行了合步进化，则可将另1只数码宝贝/驯兽师置于安防区的最上方或最下方，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing your top security card, you may play 1 purple or yellow Digimon card with 6000 DP or less from your hand or trash without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]自分のセキュリティを上から1枚破棄することで、自分の手札/トラッシュから、DP6000以下の紫/黄のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，並從我方手牌/廢卡區中，1張DP值6000以下的紫色/黃色數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并可以从我方的手牌/废弃区中，不支付费用登场1张DP不高于6000的紫色/黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RECOVER,
            },
        ),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PLAY_SMALL,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-EARLY-SOURCE",
        name: "Source",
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
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::TS,
            TypeTrait::ROYAL_BASE,
            TypeTrait::SOC,
            TypeTrait::OLYMPOS_XII,
            TypeTrait::APPMON,
        ],
        ..CardDef::EMPTY
    };
    static TARGET: CardDef = CardDef {
        number: "T537-EARLY-TARGET",
        name: "Target",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOND: CardDef = CardDef {
        number: "T537-EARLY-SECOND",
        name: "Second",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-EARLY-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-EARLY-MATCH",
        name: "Match",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            TypeTrait::TS,
            TypeTrait::LIBERATOR,
            TypeTrait::ROYAL_BASE,
            TypeTrait::WICKED_GOD,
        ],
        digivolve: &[DigivolveReq {
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static EVOLUTION: CardDef = CardDef {
        number: "T537-EARLY-EVOLUTION",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::TS, TypeTrait::ROYAL_BASE, TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-EARLY-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup() -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE, &TARGET, &SECOND, &TAMER, &MATCH, &EVOLUTION, &DRIVER,
        ]);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        game.manual_breeding_skip = true;
        game.players[0].hand = vec![CARD.number.into()];
        game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
        game.players[1].battle = vec![Instance::new(10, vec![TARGET.number.into()])];
        for p in &mut game.players {
            p.deck = vec![TARGET.number.into(); 12];
            p.security = vec![SecCard::down(TARGET.number.into()); 3];
        }
        (game, registry)
    }
    fn choose(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(choose(selection, false))))
                }
            }
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } if decline && (*min == 0 || *allow_none) => Answer::Iids(vec![]),
            DecisionKind::ChooseCards {
                min, allow_none, ..
            } if decline && (*min == 0 || *allow_none) => Answer::Indices(vec![]),
            DecisionKind::ChooseRevealedRoles { roles, .. } => {
                let mut used = std::collections::BTreeSet::new();
                Answer::RoleIndices(
                    roles
                        .iter()
                        .map(|r| {
                            r.groups
                                .iter()
                                .flat_map(|g| {
                                    let chosen = g
                                        .eligible
                                        .iter()
                                        .filter(|i| !used.contains(*i))
                                        .take(usize::from(g.min))
                                        .copied()
                                        .collect::<Vec<_>>();
                                    used.extend(chosen.iter().copied());
                                    chosen
                                })
                                .collect()
                        })
                        .collect(),
                )
            }
            other => crate::card_test_choices::first_complete_selection(other),
        }
    }
    fn finish<'r>(engine: &mut Engine<'r>, registry: &'r Registry, decline: bool) {
        for _ in 0..64 {
            let Some(d) = engine.decision().cloned() else {
                return;
            };
            let a = choose(&d.kind, decline);
            assert!(!matches!(
                answer(engine, registry, a),
                StepResult::Failed(_)
            ));
        }
        panic!("real public choices did not complete")
    }
    fn act<'r>(engine: &mut Engine<'r>, registry: &'r Registry, action: Action, decline: bool) {
        assert!(!matches!(
            input(engine, registry, Ok(action)),
            StepResult::Failed(_)
        ));
        finish(engine, registry, decline);
    }
    #[test]
    fn ordinary_evolution_recovers_without_field_payment() {
        let (mut g, r) = setup();
        g.players[0].hand.push(MATCH.number.into());
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            true,
        );
        assert_eq!(e.game().players[0].security.len(), 4);
        assert_eq!(e.game().players[1].battle.len(), 1);
        assert_eq!(e.game().players[1].security.len(), 3);
    }
    #[test]
    fn actual_security_fee_precedes_free_play() {
        let (mut g, r) = setup();
        g.players[0].hand.push(MATCH.number.into());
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
        assert_eq!(e.game().players[0].security.len(), 3);
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some(MATCH.number))
        );
        assert_eq!(e.game().memory, 5);
    }
    #[test]
    fn dna_payment_selects_card_and_owner_security_direction_in_one_real_window() {
        for owner in [0, 1] {
            for top in [false, true] {
                let (mut game, registry) = setup();
                game.players[0].battle = vec![
                    Instance::new(1, vec![SOURCE.number.into()]),
                    Instance::new(2, vec![SOURCE.number.into()]),
                ];
                game.players[owner]
                    .battle
                    .push(Instance::new(20, vec![TAMER.number.into()]));
                let mut engine = Engine::new(game, &registry);
                input(
                    &mut engine,
                    &registry,
                    Ok(Action::DnaDigivolve {
                        player: 0,
                        hand_idx: 0,
                        sources: [1, 2],
                    }),
                );
                let mut saw_payment = false;
                let mut pauses = Vec::new();
                for _ in 0..32 {
                    let Some(decision) = engine.decision().cloned() else {
                        break;
                    };
                    pauses.push(serde_json::to_value(&decision).unwrap());
                    let response = if let DecisionKind::ChoosePendingEffect { options } =
                        decision.kind.selection_kind()
                    {
                        Answer::Number(
                            options
                                .iter()
                                .position(|option| {
                                    option.effect_ref.as_ref().is_some_and(|reference| {
                                        reference.card == CARD.number && reference.id == "main-1"
                                    })
                                })
                                .unwrap_or(options.len()) as i32,
                        )
                    } else if matches!(decision.kind.selection_kind(), DecisionKind::ChooseGrouped { groups, locations, .. } if groups.len() == 2 && locations.iter().flatten().any(|location| location.iid == 20))
                    {
                        let DecisionKind::ChooseGrouped {
                            groups,
                            locations,
                            combos,
                            ..
                        } = decision.kind.selection_kind()
                        else {
                            panic!("one field plus direction choice")
                        };
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(groups.len(), 2);
                        assert_eq!(
                            groups[0].label,
                            GroupLabel::Text(PromptText::new(
                                "top",
                                "上",
                                "安全區上面",
                                "安防区的最上方"
                            ))
                        );
                        assert_eq!(
                            groups[1].label,
                            GroupLabel::Text(PromptText::new(
                                "bottom security card",
                                "下",
                                "下面",
                                "最下方"
                            ))
                        );
                        assert!(locations.iter().flatten().all(|l| l.iid != 1));
                        let index = *groups[usize::from(!top)]
                            .eligible
                            .iter()
                            .find(|i| locations[**i].as_ref().is_some_and(|l| l.iid == 20))
                            .unwrap();
                        assert!(combos.contains(&vec![index]));
                        saw_payment = true;
                        Answer::Indices(vec![index])
                    } else {
                        choose(&decision.kind, true)
                    };
                    assert!(!matches!(
                        answer(&mut engine, &registry, response),
                        StepResult::Failed(_)
                    ));
                }
                assert!(saw_payment, "real DNA payment pauses: {pauses:#?}");
                assert!(engine.decision().is_none());
                assert!(
                    !engine.game().players[owner]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20)
                );
                assert_eq!(
                    engine.game().players[0].security.len(),
                    if owner == 0 { 5 } else { 4 }
                );
                assert_eq!(
                    engine.game().players[1].security.len(),
                    if owner == 1 { 3 } else { 2 }
                );
                let stored = engine.game().players[owner]
                    .security
                    .iter()
                    .position(|s| s.card == TAMER.number);
                if owner == 1 && top {
                    assert!(
                        stored.is_none(),
                        "the paid card is then trashed from the opponent security top"
                    )
                } else {
                    assert_eq!(stored, Some(if top { 4 } else { 0 }));
                }
            }
        }
    }
    #[test]
    fn unreturnable_opponent_is_excluded_from_actual_dna_cost() {
        let (mut game, registry) = setup();
        game.players[0]
            .battle
            .push(Instance::new(2, vec![SOURCE.number.into()]));
        game.players[1].battle[0].buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByEffects),
            crate::DurationData::Permanent,
        ));
        let mut engine = Engine::new(game, &registry);
        act(
            &mut engine,
            &registry,
            Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            },
            true,
        );
        assert_eq!(engine.game().players[0].security.len(), 4);
        assert_eq!(engine.game().players[1].security.len(), 3);
        assert_eq!(engine.game().players[1].battle.len(), 1);
    }
    #[test]
    fn dna_requires_purple_yellow_level_five_and_pays_zero_at_both_seats() {
        const MATERIAL: CardDef = CardDef {
            name: "Material",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            ..CardDef::EMPTY
        };
        static CASES: &[CardDef] = &[
            CardDef {
                number: "T537-P187-PURPLE",
                ..MATERIAL
            },
            CardDef {
                number: "T537-P187-WRONG-COLOR",
                colors: &[Color::White],
                ..MATERIAL
            },
            CardDef {
                number: "T537-P187-WRONG-LEVEL",
                level: CardNumber::new(4),
                ..MATERIAL
            },
            CardDef {
                number: "T537-P187-YELLOW",
                colors: &[Color::Yellow],
                ..MATERIAL
            },
        ];
        for seat in [0, 1] {
            for (source, qualifies) in CASES[..3].iter().zip([true, false, false]) {
                let (mut game, _) = setup();
                let mut cards = crate::cards::all_cards();
                cards.push(&TARGET);
                cards.extend(CASES.iter());
                let registry = Registry::new(cards);
                game.players[0].battle = vec![
                    Instance::new(1, vec![source.number.into()]),
                    Instance::new(2, vec![CASES[3].number.into()]),
                ];
                game.players[1].battle.clear();
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let action = Action::DnaDigivolve {
                    player: seat,
                    hand_idx: 0,
                    sources: [1, 2],
                };
                assert_eq!(
                    crate::legal_actions(&game, &registry)
                        .unwrap()
                        .contains(&action),
                    qualifies
                );
                if qualifies {
                    let mut engine = Engine::new(game, &registry);
                    act(&mut engine, &registry, action, true);
                    assert_eq!(engine.game().memory, if seat == 0 { 10 } else { -10 });
                    assert_eq!(engine.game().players[seat].battle.len(), 1);
                    assert!(!engine.game().players[seat].battle[0].suspended);
                    assert_eq!(
                        engine.game().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                }
            }
        }
    }
    #[test]
    fn main_two_declined_unpayable_and_shared_limit_at_both_seats() {
        for seat in [0, 1] {
            for mode in ["paid", "declined", "unpayable"] {
                let (mut game, registry) = setup();
                game.players[0]
                    .hand
                    .extend([MATCH.number.into(), MATCH.number.into()]);
                if mode == "unpayable" {
                    game.players[0].hand.remove(0);
                    game.players[0].battle[0] = Instance::new(1, vec![CARD.number.into()]);
                    game.players[0].security.clear();
                }
                if seat == 1 {
                    game.players.swap(0, 1);
                    game.turn = 1;
                    game.memory = -10;
                }
                let mut engine = Engine::new(game, &registry);
                if mode != "unpayable" {
                    act(
                        &mut engine,
                        &registry,
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        },
                        mode == "declined",
                    );
                }
                let security_after_evolution = engine.game().players[seat].security.len();
                let battle_after_evolution = engine.game().players[seat].battle.len();
                assert_eq!(
                    security_after_evolution,
                    match mode {
                        "paid" => 3,
                        "declined" => 4,
                        _ => 0,
                    }
                );
                assert_eq!(battle_after_evolution, if mode == "paid" { 2 } else { 1 });
                act(
                    &mut engine,
                    &registry,
                    Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    },
                    mode == "declined",
                );
                assert_eq!(
                    engine.game().players[seat].security.len(),
                    security_after_evolution
                );
                assert_eq!(
                    engine.game().players[seat].battle.len(),
                    battle_after_evolution
                );
                assert!(
                    engine.game().players[seat]
                        .hand
                        .iter()
                        .any(|c| c == MATCH.number)
                );
                assert_eq!(engine.game().players[1 - seat].security.len(), 2);
            }
        }
    }
}
