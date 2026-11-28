//! EX13-036 Kentaurosmon.
//! digimon; yellow; play cost 12; level 6; DP 12000.
//! Traits: Holy Warrior, Royal Knight, DATA SQUAD.
//! Form: Mega. Attribute: Vaccine.
//! Digivolve: yellow Lv.5: Cost 3.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Holy Beast]/[DATA SQUAD] trait: Cost 3
//! [Security] [On Play] 1 of your opponent's Digimon gets -7000 DP for the turn. If there are 6 or fewer total cards in both players' security stacks, instead all of their Digimon get -7000 DP for the turn.[When Digivolving] By trashing the top security card of 1 player with the most security cards, you may activate 1 of this Digimon's [Security] effects.[When Digivolving] [End of Attack] [Counter] [Once Per Turn] You may place 1 of each player's Digimon as the top security cards.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all yellow w/[Holy Beast] trait
//! Inherited:
//! None.
//! Security:
//! [Security] [On Play] 1 of your opponent's Digimon gets -7000 DP for the turn. If there are 6 or fewer total cards in both players' security stacks, instead all of their Digimon get -7000 DP for the turn.

use crate::card_query::catalog::ex13_036::HOLY_BEAST;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_036::{
    INVOKE_SECURITY, OPPONENT, OPPONENT_SECURITY, OWN, OWN_SECURITY, PAY, PLACE, REDUCE,
};

fn reduce(ctx: &Ctx) -> RunResult {
    let opponents = ctx.all_digimons(Filter::opponent_digimon());
    let targets = if ctx.game.security_len(0) + ctx.game.security_len(1) <= 6 {
        opponents
    } else {
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
            .into_iter()
            .collect()
    };
    Ok(ops_or_nothing(
        targets
            .into_iter()
            .map(|iid| Op::ModifyDp {
                iid,
                delta: -7000,
                duration: Duration::ThisTurn,
            })
            .collect(),
    ))
}
static DP_BOX: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| reduce(ctx),
};
static INVOKE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::TrashMostSecurityTop {
        may_decline: false,
        prompt: &PAY,
        own_label: &OWN_SECURITY,
        opponent_label: &OPPONENT_SECURITY,
    }),
    benefit: &EffectStage::Optional {
        prompt: &INVOKE_SECURITY,
        then: &EffectStage::Process(|ctx, _| {
            Ok(ops_or_nothing(
                ctx.self_iid
                    .clone()
                    .map(|iid| Op::ActivateOwnSecurityEffectBox { iid })
                    .into_iter()
                    .collect(),
            ))
        }),
    },
});
fn place(ctx: &Ctx, _: &StageInput) -> RunResult {
    let own = ctx.all_digimons(Filter::your_digimon());
    let opponent = ctx.all_digimons(Filter::opponent_digimon());
    let (pairs, first) = if own.is_empty() {
        (
            opponent
                .iter()
                .map(|iid| (iid.clone(), None))
                .collect::<Vec<_>>(),
            &OPPONENT,
        )
    } else if opponent.is_empty() {
        (own.iter().map(|iid| (iid.clone(), None)).collect(), &OWN)
    } else {
        (
            own.iter()
                .flat_map(|a| opponent.iter().map(move |b| (a.clone(), Some(b.clone()))))
                .collect(),
            &OWN,
        )
    };
    if pairs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some((a, b)) = ctx.pick_field_pairs_prompt(&pairs, first, &OPPONENT)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(
        Simultaneous::FieldToSecurity {
            targets: std::iter::once(a).chain(b).collect(),
            top: true,
            face_up: false,
        }
        .into_ops(),
    ))
}
static PLACE_BOX: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    stages: &EffectStage::Optional {
        prompt: &PLACE,
        then: &EffectStage::Process(place),
    },
};
fn assembly_material(card: LiveCard<'_>) -> bool {
    card.is_digimon_card() && card.has_color(Color::Yellow) && HOLY_BEAST.matches(&card)
}
pub static CARD: CardDef = CardDef {
    number: "EX13-036",
    name: "スレイプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        TypeTrait::HOLY_WARRIOR,
        TypeTrait::ROYAL_KNIGHT,
        TypeTrait::DATA_SQUAD,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["聖獣型"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                count: 1,
                level: Some(5),
                is: assembly_material,
            },
            AssemblySlot {
                count: 1,
                level: Some(4),
                is: assembly_material,
            },
            AssemblySlot {
                count: 1,
                level: Some(3),
                is: assembly_material,
            },
        ]),
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Security] [On Play]",
                "【セキュリティ】【登場時】",
                "【安全區】【登場時】",
                "【安防】【登场时】",
            )),
            text: PromptText::new(
                "[Security] [On Play] 1 of your opponent's Digimon gets -7000 DP for the turn. If there are 6 or fewer total cards in both players' security stacks, instead all of their Digimon get -7000 DP for the turn.",
                "【セキュリティ】【登場時】ターン終了まで、相手のデジモン1体をDP-7000。お互いのセキュリティ合計が6枚以下なら、代わりにターン終了まで、相手のデジモン全てをDP-7000。",
                "【安全區】【登場時】在回合結束前，對方1隻數碼寶貝的DP值-7000。若雙方安全區卡片合計6張以下，則替換成在回合結束前，對方全數數碼寶貝的DP值-7000。",
                "【安防】【登场时】直到回合结束为止，对方1只数码宝贝的DP-7000。若双方持有的安防卡牌合计不多于6张，则改为直到回合结束为止，对方所有数码宝贝的DP-7000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing the top security card of 1 player with the most security cards, you may activate 1 of this Digimon's [Security] effects.",
                "【進化時】最もセキュリティ枚数が多いプレイヤー1人のセキュリティを上から1枚破棄することで、このデジモンの【セキュリティ】効果1つを発揮できる。",
                "【進化時】從其中一位安全區卡片張數較多的玩家的安全區最上面廢除1張卡片，可以發揮此數碼寶貝1項【安全區】的效果。",
                "【进化时】可丢弃安防卡牌张数最多的1名玩家安防区最上方的1张卡牌，并可以发动此数码宝贝的1个【安防】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3, 4, 5],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [End of Attack] [Counter] [Once Per Turn]",
                "【進化時】【アタック終了時】【カウンター】[ターン1回]",
                "【進化時】【攻擊結束時】【反擊】［每回合1次］",
                "【进化时】【攻击结束时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [End of Attack] [Counter] [Once Per Turn] You may place 1 of each player's Digimon as the top security cards.",
                "【進化時】【アタック終了時】【カウンター】[ターン1回]お互いのデジモン1体ずつをセキュリティの上に置ける。",
                "【進化時】【攻擊結束時】【反擊】［每回合1次］可將雙方各1隻數碼寶貝放置在安全區上面。",
                "【进化时】【攻击结束时】【反击】[每回合1次]可以将双方的各1只数码宝贝置于各自的安防区最上方。",
            ),
        },
    ],
    effects: &[
        DP_BOX.at_security(),
        DP_BOX.at(When::OnPlay),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &INVOKE,
            },
        ),
        PLACE_BOX.at(When::WhenDigivolving),
        PLACE_BOX.at(When::EndOfAttack),
        PLACE_BOX.at(When::Counter),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    fn setup(own: usize, opponent: usize) -> (Game, Registry) {
        let registry = Registry::new(crate::cards::all_cards());
        let mut players = [Player::default(), Player::default()];
        for p in &mut players {
            p.deck = vec!["BT1-051".into(); 8];
        }
        players[0].security = vec![SecCard::down("BT1-027".into()); own];
        players[1].security = vec![SecCard::down("BT1-027".into()); opponent];
        players[0].battle = vec![Instance::new(1, vec!["BT1-058".into()])];
        players[0].hand = vec![CARD.number.into()];
        players[1].battle = vec![
            Instance::new(2, vec!["BT1-063".into()]),
            Instance::new(3, vec!["BT12-112".into()]),
        ];
        let mut game = Game::from_players(players);
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.ensure_next_iid(100);
        (game, registry)
    }
    fn settle<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        pay: bool,
        placement: bool,
        placement_first: bool,
        pay_opponent: bool,
    ) -> (usize, Vec<ClientEvent>) {
        let mut events = Vec::new();
        for questions in 0..20 {
            events.extend(
                engine
                    .completed_steps()
                    .iter()
                    .flat_map(|s| s.events.project(EventViewer::Public)),
            );
            let Some(d) = engine.decision() else {
                if engine.completed_steps().is_empty() {
                    events.extend(engine.event_log().project(EventViewer::Public));
                }
                return (questions, events);
            };
            let kind = d.kind.selection_kind();
            let placing = d
                .prompt
                .effect_ref
                .as_ref()
                .is_some_and(|r| r.id == "main-3");
            let raw = match kind {
                DecisionKind::ChoosePendingEffect { options } if !pay && !placement_first => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                    options
                        .iter()
                        .position(|o| {
                            o.effect_ref.as_ref().is_some_and(|r| {
                                r.id == if placement_first { "main-3" } else { "main-2" }
                            })
                        })
                        .unwrap_or(0) as i32,
                ),
                DecisionKind::ChooseMode { .. } => {
                    if matches!(
                        d.prompt.intent,
                        PickIntent::DigivolveCost | PickIntent::Breeding
                    ) {
                        Answer::Number(0)
                    } else if pay {
                        Answer::Number(i32::from(pay_opponent))
                    } else {
                        Answer::Bool(false)
                    }
                }
                DecisionKind::ChooseMaterials { options, .. } => {
                    assert!(d.prompt.selection_order.is_empty());
                    Answer::Indices((0..options.len()).rev().collect())
                }
                DecisionKind::ChooseGrouped { combos, .. } => {
                    if placing && placement {
                        Answer::Indices(
                            combos
                                .iter()
                                .find(|indices| {
                                    if let DecisionKind::ChooseGrouped { locations, .. } = kind {
                                        indices.iter().any(|&i| {
                                            locations
                                                .get(i)
                                                .and_then(Option::as_ref)
                                                .is_some_and(|l| l.iid == 4)
                                        })
                                    } else {
                                        false
                                    }
                                })
                                .unwrap_or_else(|| combos.first().unwrap())
                                .clone(),
                        )
                    } else {
                        Answer::Bool(false)
                    }
                }
                DecisionKind::ChooseDigimon { .. } => {
                    if placing {
                        Answer::Bool(false)
                    } else {
                        Answer::Iids(vec![2])
                    }
                }
                DecisionKind::ChooseCards { options, min, .. } => {
                    if *min == 0 && !placement {
                        Answer::Indices(vec![])
                    } else {
                        Answer::Indices((0..options.len().min(1)).collect())
                    }
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    Answer::Bool(if placing { placement } else { pay })
                }
                DecisionKind::OrderCards { .. } => {
                    panic!("Fixed Assembly roles must not ask a separate order")
                }
                other => panic!("Unexpected question: {other:?}"),
            };
            let snapshot =
                serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap();
            let restored = Engine::restore(snapshot, registry);
            assert_eq!(restored.decision(), engine.decision());
            *engine = restored;
            let before = engine.decision().cloned();
            assert!(!matches!(engine.answer_choice(raw), StepResult::Failed(_)));
            assert_ne!(engine.decision(), before.as_ref());
        }
        panic!("did not settle");
    }
    #[test]
    fn printed_metadata_or_evolution_lines_and_shared_boxes() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(CARD.effects[0].shares_box_with(&CARD.effects[1]));
        assert_eq!(CARD.effects[0].active_at, ActiveAt::Security);
        assert_eq!(CARD.effects[1].active_at, ActiveAt::Top);
        assert!(CARD.effects[3].shares_box_with(&CARD.effects[4]));
        assert!(CARD.effects[3].shares_box_with(&CARD.effects[5]));
        for source in ["BT1-057", "BT7-074", "BT25-027"] {
            let (mut game, registry) = setup(3, 3);
            game.players[0].battle[0] = Instance::new(1, vec![source.into()]);
            assert!(
                legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1
                    }),
                "{source}"
            );
        }
    }
    #[test]
    fn on_play_replaces_single_target_only_at_six_or_fewer() {
        for total_low in [true, false] {
            let (mut game, registry) =
                setup(if total_low { 3 } else { 4 }, if total_low { 3 } else { 4 });
            game.players[0].battle.clear();
            let mut engine = Engine::new(game, &registry);
            engine.act(Action::PlayFromHand { player: 0, idx: 0 });
            let (questions, events) = settle(&mut engine, &registry, false, false, false, false);
            assert_eq!(questions, if total_low { 0 } else { 1 });
            assert!(events.iter().any(|e| matches!(e, ClientEvent::DpChanged { card, to: Some(3000) } if card.iid == Some(2))));
            assert_eq!(events.iter().any(|e| matches!(e, ClientEvent::DpChanged { card, to: Some(10000) } if card.iid == Some(3))), total_low);
            // The 12-cost play hands over the turn, ending the printed "for the turn" modifier.
            assert_eq!(engine.game().memory, -2);
            assert_eq!(
                crate::state::effective_dp(engine.game(), &registry, 2),
                10000
            );
            assert_eq!(
                crate::state::effective_dp(engine.game(), &registry, 3),
                17000
            );
        }
    }
    #[test]
    fn most_security_cost_and_live_post_payment_branch() {
        for (own, opponent, pay_opponent) in [
            (4, 3, false),
            (3, 4, true),
            (3, 3, false),
            (3, 3, true),
            (4, 4, false),
        ] {
            let (game, registry) = setup(own, opponent);
            let mut engine = Engine::new(game, &registry);
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let (_, events) = settle(&mut engine, &registry, true, false, false, pay_opponent);
            assert_eq!(
                engine.game().players[0].security.len(),
                own - usize::from(!pay_opponent)
            );
            assert_eq!(
                engine.game().players[1].security.len(),
                opponent - usize::from(pay_opponent)
            );
            assert_eq!(
                crate::state::effective_dp(engine.game(), &registry, 2),
                3000
            );
            assert_eq!(
                crate::state::effective_dp(engine.game(), &registry, 3),
                if own + opponent - 1 <= 6 {
                    10000
                } else {
                    17000
                }
            );
            assert!(
                !events
                    .iter()
                    .any(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
            );
            assert!(events.iter().any(|e|matches!(e,ClientEvent::EffectActivated {timing: Some(EffectTiming::Security),source,..} if source.iid==Some(1) && source.card.as_deref()==Some(CARD.number))));
        }
    }
    #[test]
    fn decline_or_no_security_withholds_only_invocation() {
        for (own, opponent) in [(0, 0), (3, 3), (4, 3), (3, 4)] {
            let (game, registry) = setup(own, opponent);
            let mut engine = Engine::new(game, &registry);
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            settle(&mut engine, &registry, false, false, false, false);
            assert_eq!(engine.game().players[0].security.len(), own);
            assert_eq!(engine.game().players[1].security.len(), opponent);
            assert_eq!(
                crate::state::effective_dp(engine.game(), &registry, 2),
                10000
            );
        }
    }
    #[test]
    fn q7324_singleton_and_q7321_departed_pending_source() {
        for singleton in [false, true] {
            let (mut game, registry) = setup(3, 3);
            if singleton {
                game.players[1].battle.clear();
            }
            let mut engine = Engine::new(game, &registry);
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let (_, events) = settle(&mut engine, &registry, true, true, true, false);
            assert!(engine.game().players[0].battle.is_empty());
            assert_eq!(
                engine.game().players[0]
                    .security
                    .last()
                    .unwrap()
                    .card
                    .as_str(),
                CARD.number
            );
            assert_eq!(engine.game().players[0].security.len(), 4);
            assert_eq!(
                engine.game().players[1].security.len(),
                if singleton { 3 } else { 4 }
            );
            assert!(!events.iter().any(|e| matches!(
                e,
                ClientEvent::EffectActivated {
                    timing: Some(EffectTiming::Security),
                    ..
                }
            )));
        }
    }
    #[test]
    fn q7322_fixed_roles_pay_seven_and_reject_each_wrong_material() {
        for invalid in 0..4 {
            let (mut game, registry) = setup(3, 3);
            game.players[0].battle.clear();
            game.players[0].trash = vec!["BT1-058".into(), "BT1-051".into(), "BT1-050".into()];
            if invalid > 0 {
                game.players[0].trash[invalid - 1] = "BT1-027".into();
            }
            let action = Action::Assembly {
                player: 0,
                hand_idx: 0,
                trash_indices: vec![],
            };
            let legal = legal_actions(&game, &registry)
                .expect("board query settles")
                .contains(&action);
            assert_eq!(legal, invalid == 0);
            if legal {
                let mut engine = Engine::new(game, &registry);
                engine.act(action);
                let (questions, _) = settle(&mut engine, &registry, false, false, false, false);
                assert_eq!(questions, 1);
                assert_eq!(engine.game().memory, 3);
                assert_eq!(
                    engine.game().players[0].battle[0]
                        .stack()
                        .iter()
                        .map(|c| c.as_str())
                        .collect::<Vec<_>>(),
                    ["BT1-050", "BT1-051", "BT1-058", CARD.number]
                );
            }
        }
    }
    fn reject_each_assembly_material(replacements: [&str; 3]) {
        for (slot, replacement) in replacements.into_iter().enumerate() {
            let (mut game, registry) = setup(3, 3);
            game.players[0].battle.clear();
            game.players[0].trash = vec!["BT1-058".into(), "BT1-051".into(), "BT1-050".into()];
            game.players[0].trash[slot] = replacement.into();
            assert!(
                !legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&Action::Assembly {
                        player: 0,
                        hand_idx: 0,
                        trash_indices: vec![],
                    }),
                "slot {slot}: {replacement}"
            );
        }
    }
    #[test]
    fn q7322_each_role_requires_yellow_even_for_holy_beasts() {
        reject_each_assembly_material(["BT7-074", "EX2-015", "BT2-070"]);
    }
    #[test]
    fn q7322_each_role_requires_holy_beast_even_for_yellow() {
        reject_each_assembly_material(["BT1-057", "BT1-053", "BT1-045"]);
    }
    #[test]
    fn q7322_each_role_requires_its_printed_level() {
        reject_each_assembly_material(["BT1-051", "BT1-050", "BT1-058"]);
    }
    #[test]
    fn q7323_natural_security_effect_precedes_battle() {
        let (mut game, registry) = setup(3, 3);
        game.players[0].battle = vec![
            Instance::new(1, vec!["BT1-063".into()]),
            Instance::new(4, vec!["BT12-112".into()]),
        ];
        game.players[0].hand.clear();
        game.players[1].battle.clear();
        game.players[1].security[2] = CARD.number.into();
        let mut engine = Engine::new(game, &registry);
        engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let (_, events) = settle(&mut engine, &registry, false, false, false, false);
        assert!(!engine.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            crate::state::effective_dp(engine.game(), &registry, 4),
            10000
        );
        assert_eq!(engine.game().players[1].security.len(), 2);
        let checked = events
            .iter()
            .position(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
            .unwrap();
        let reduced = events
            .iter()
            .position(|e| matches!(e, ClientEvent::DpChanged { .. }))
            .unwrap();
        let deleted = events
            .iter()
            .position(|e| {
                matches!(
                    e,
                    ClientEvent::Deleted {
                        cause: Cause::Battle,
                        ..
                    }
                )
            })
            .unwrap();
        assert!(checked < reduced && reduced < deleted);
    }
    #[test]
    fn placement_allowance_is_shared_with_later_end_of_attack() {
        let (mut game, registry) = setup(3, 3);
        game.players[0]
            .battle
            .push(Instance::new(4, vec!["BT1-050".into()]));
        let mut engine = Engine::new(game, &registry);
        engine.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        settle(&mut engine, &registry, false, true, false, false);
        assert!(engine.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!engine.game().players[0].battle.iter().any(|i| i.iid == 4));
        engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let (questions, _) = settle(&mut engine, &registry, false, false, false, false);
        assert_eq!(questions, 0);
    }
    #[test]
    fn end_of_attack_can_place_both_players_after_the_security_check() {
        let (mut game, registry) = setup(3, 3);
        game.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        game.players[0].hand.clear();
        let mut engine = Engine::new(game, &registry);
        assert!(!matches!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Failed(_)
        ));
        let (questions, events) = settle(&mut engine, &registry, false, true, false, false);
        assert_eq!(questions, 1);
        assert!(engine.game().players[0].battle.is_empty());
        assert!(!engine.game().players[1].battle.iter().any(|i| i.iid == 2));
        assert_eq!(engine.game().players[0].security.len(), 4);
        assert_eq!(engine.game().players[1].security.len(), 3);
        assert_eq!(
            engine.game().players[0]
                .security
                .last()
                .unwrap()
                .card
                .as_str(),
            CARD.number
        );
        assert_eq!(
            engine.game().players[1]
                .security
                .last()
                .unwrap()
                .card
                .as_str(),
            "BT1-063"
        );
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
                .count(),
            1
        );
        let checked = events
            .iter()
            .position(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
            .unwrap();
        let placed = events
            .iter()
            .position(|e| {
                matches!(
                    e,
                    ClientEvent::LeftField {
                        to: Zone::Security,
                        ..
                    }
                )
            })
            .unwrap();
        assert!(checked < placed);
    }
    #[test]
    fn counter_can_place_both_players_before_any_security_check() {
        let (mut game, registry) = setup(3, 3);
        game.players[0].battle = vec![Instance::new(1, vec!["BT1-063".into()])];
        game.players[0].hand.clear();
        game.players[1].battle = vec![Instance::new(10, vec![CARD.number.into()])];
        let mut engine = Engine::new(game, &registry);
        engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let (_, events) = settle(&mut engine, &registry, false, true, false, false);
        assert!(engine.game().players[0].battle.is_empty());
        assert!(engine.game().players[1].battle.is_empty());
        assert_eq!(engine.game().players[0].security.len(), 4);
        assert_eq!(engine.game().players[1].security.len(), 4);
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
        );
    }
    #[test]
    fn security_invocation_can_be_declined_after_paying_the_cost() {
        for invoke in [false, true] {
            let (mut game, registry) = setup(5, 5);
            game.players[1].battle = vec![Instance::new(2, vec!["BT1-010".into()])];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(legal_actions(&game, &registry).unwrap().contains(&action));
            let mut engine = Engine::new(game, &registry);
            let mut step =
                crate::state_selection_test_support::input(&mut engine, &registry, Ok(action));
            let mut saw_invocation = false;
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = engine.decision().unwrap();
                let main2 = d
                    .prompt
                    .effect_ref
                    .as_ref()
                    .is_some_and(|r| r.id == "main-2");
                let a = if d.prompt.label.as_ref() == Some(INVOKE_SECURITY.text()) {
                    saw_invocation = true;
                    if invoke {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    } else {
                        Answer::Optional(None)
                    }
                } else {
                    match d.kind.selection_kind() {
                        DecisionKind::ChoosePendingEffect { options } => Answer::Number(
                            options
                                .iter()
                                .position(|o| {
                                    o.effect_ref.as_ref().is_some_and(|r| r.id == "main-2")
                                })
                                .unwrap_or(options.len()) as i32,
                        ),
                        DecisionKind::YesNo | DecisionKind::Confirm
                            if main2 && d.prompt.label.as_ref() != Some(PAY.text()) =>
                        {
                            saw_invocation = true;
                            Answer::Bool(invoke)
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(main2),
                        DecisionKind::ChooseMode { .. }
                            if d.prompt.intent == PickIntent::DigivolveCost =>
                        {
                            Answer::Number(0)
                        }
                        DecisionKind::ChooseMode { labels, .. } => Answer::Number(
                            labels
                                .iter()
                                .position(|l| l == OPPONENT_SECURITY.text())
                                .unwrap_or(0) as i32,
                        ),
                        DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true, ..
                        } => Answer::Iids(vec![]),
                        DecisionKind::ChooseGrouped { .. } => Answer::Bool(false),
                        other => crate::card_test_choices::first_complete_selection(other),
                    }
                };
                step = crate::state_selection_test_support::answer(&mut engine, &registry, a);
                assert!(!matches!(step, StepResult::Failed(_)));
            }
            assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
            assert_eq!(engine.committed().players[0].security.len(), 5);
            assert_eq!(engine.committed().players[1].security.len(), 4);
            assert!(
                saw_invocation,
                "the paid optional invocation must be offered separately"
            );
            assert_eq!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2),
                !invoke
            );
        }
    }
}
