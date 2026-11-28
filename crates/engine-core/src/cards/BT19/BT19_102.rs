//! BT19-102 Luminamon (Nene Version)（ルミナモン ネネVer.）: optional By playing an under-card, then delete its host.
//! Q3186: the other host may belong to either player. A failed play grants no deletion.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_102::CHOOSE_UNDER;
use crate::decision::prompt::catalog::bt19_102::PLAY_COST_GATE;
use crate::decision::prompt::catalog::bt19_102::PLAY_UNDER_TAMER_GATE;
use crate::decision::prompt::catalog::bt19_102::PLAY_UNDER_TAMER_PICK;

/// `(stack_index, card)` for every ≤Lv.4 Digimon digivolution card (strictly below the top) of `iid`.
fn le4_under_cards(ctx: &Ctx, iid: Iid) -> Vec<(usize, CardId)> {
    let Some(inst) = ctx.game.instance(&iid) else {
        return Vec::new();
    };
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        })
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: choose 1 other Digimon with a ≤Lv.4 under-card, play that card
/// for free, then delete the chosen Digimon.
static PLAY_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_COST_GATE),
    payment: CostPlan::One(CostPart::PlayUnderDigimonFree {
        candidates: |ctx| {
            ctx.all_digimons(Filter::any_digimon().exclude(ctx.self_iid.clone()))
                .into_iter()
                .flat_map(|host| {
                    le4_under_cards(ctx, host.clone())
                        .into_iter()
                        .map(move |(position, _)| (host.clone(), position))
                })
                .collect()
        },
        prompt: &CHOOSE_UNDER,
    }),
    benefit: &EffectStage::Process(|_ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.field_target(0)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: host }]))
    }),
});

/// `[On Deletion]`: you may play 1 ≤cost-5 card from under your Tamers for free.
fn on_deletion_play_under_tamer(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // A playable card with play cost at most 5, under a current Tamer.
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(p) {
        let is_tamer =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !is_tamer {
            continue;
        }
        for (stack_idx, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let card = &source_id.to_string();
            let ok = ctx.registry.get(card).is_some_and(|d| {
                matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
                    && d.is_play_cost_at_most(5)
            });
            if ok {
                cands.push((inst.iid(), stack_idx, card.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_TAMER_GATE, |ctx| {
        let Some(card) = ctx
            .for_play(
                ctx.controller,
                CardZone::UnderTamer,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_UNDER_TAMER_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderTamerCardAsDigimon {
            card,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-102",
    name: "ルミナモン ネネVer.",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed colourless Lv.4 cost 4 (any colour source).
        DigivolveReq {
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special] [Digivolve] [Luminamon]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ルミナモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special] [Digivolve] [Nene Amano] with [Shademon] under: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("天野ネネ"),
            under_name: Some("シェイドモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
    // DigiXros -1: [Nene Amano] × [Shademon]/[Luminamon].
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["天野ネネ"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シェイドモン", "ルミナモン"]),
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
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Choose 1 other Digimon. By playing 1 level 4 or lower Digimon card from the chosen Digimon's digivolution cards without paying the cost, delete the chosen Digimon.",
                "【登場時】【進化時】他のデジモン1体を選ぶ。選んだデジモンの進化元から、Lv.4以下のデジモンカード1枚をコストを支払わずに登場させることで、選んだデジモンを消滅させる。",
                "【登場時】【進化時】選擇1隻其他的數碼寶貝。從選擇的數碼寶貝進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場，並消滅選擇的數碼寶貝。",
                "【登场时】【进化时】选择另1只数码宝贝。可从被选中的数码宝贝进化源中，不支付费用登场1张等级不高于Lv.4的数码宝贝卡牌，并消灭被选中的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 card with a play cost of 5 or less from under your Tamers without paying the cost.",
                "【消滅時】自分のテイマーの下から、登場コスト5以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方馴獸師下面，1張登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方驯兽师的下方，不支付费用登场1张登场费用不高于5的卡牌。",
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
                stages: &PLAY_DELETE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_under_tamer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LUMI: CardDef = CardDef {
        number: "T-LUMI",
        name: "ルミナモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::COMPOSITE, crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // A host Digimon (Lv.5 top, a Lv.3 under-card to play).
    static HOST5: CardDef = CardDef {
        number: "T-H5",
        name: "Host5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER3: CardDef = CardDef {
        number: "T-U3",
        name: "Under3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NENE: CardDef = CardDef {
        number: "T-NENE",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER_TAMER: CardDef = CardDef {
        number: "T-UT",
        name: "UnderTamermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_and_digixros() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors.is_empty() && r.level == Some(4) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ルミナモン") && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("天野ネネ")
                    && r.under_name == Some("シェイドモン")
                    && r.cost == 3)
        );
        let xr = &CARD.digixros[0];
        assert_eq!(xr.cost_reduction, 1);
        assert!(matches!(
            xr.materials[0].name,
            NameRequirement::Exact(["天野ネネ"])
        ));
        assert!(matches!(
            xr.materials[1].name,
            NameRequirement::Exact(["シェイドモン", "ルミナモン"])
        ));
    }

    #[test]
    fn when_digivolving_plays_under_card_then_deletes_host() {
        let reg = Registry::new(vec![&CARD, &LUMI, &HOST5, &UNDER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Source = a "Luminamon" (iid 1) → digivolve into Luminamon (Nene Version) via the special line.
        g.players[0].battle.push(stack_of(1, &["T-LUMI"]));
        g.players[0].hand = vec!["BT19-102".into()];
        g.players[0].deck = vec!["T-LUMI".into()]; // §8-1-3 draw
        // A separate opponent host with a Lv.3 under-card (the chosen Digimon to delete).
        g.players[1].battle.push(stack_of(20, &["T-U3", "T-H5"])); // under = T-U3 (Lv.3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The "Luminamon" Lv.4 source matches BOTH the printed Lv.4 line and the special
                // name_exact line, so §8-1-2-1 asks which to use — take the first.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])), // the host
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // its Lv.3 under
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // The chosen host was deleted; its Lv.3 under-card was played as a fresh Digimon for p1.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the chosen Digimon was deleted"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-U3".to_string()]),
            "its ≤Lv.4 under-card was played as a fresh Digimon"
        );
    }

    // effect[0] [On Play]: same choose-play-under-then-delete body, driven by a direct hand play.
    #[test]
    fn on_play_plays_under_card_then_deletes_host() {
        let reg = Registry::new(vec![&CARD, &HOST5, &UNDER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-102".into()];
        // An opponent host with a Lv.3 under-card (the chosen Digimon to delete).
        g.players[1].battle.push(stack_of(20, &["T-U3", "T-H5"])); // under = T-U3 (Lv.3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])), // the host
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // its Lv.3 under
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the chosen Digimon was deleted by [On Play]"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-U3".to_string()]),
            "its ≤Lv.4 under-card was played as a fresh Digimon"
        );
    }

    #[test]
    fn declined_or_unpayable_play_cost_does_not_delete_the_host() {
        for blocked in [false, true] {
            let reg = Registry::new(vec![&CARD, &HOST5, &UNDER3]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 6;
            g.next_iid = 50;
            g.cant_play_digimon_by_effect = blocked.then_some(1);
            g.players[0].hand = vec!["BT19-102".into()];
            g.players[1].battle.push(stack_of(20, &["T-U3", "T-H5"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            if !blocked {
                assert_eq!(r, StepResult::AwaitDecision);
                assert!(matches!(
                    e.decision().expect("cost gate").kind,
                    DecisionKind::Optional { .. }
                ));
                r = e.answer_choice(Answer::Bool(false));
            }
            assert!(
                !e.events()
                    .iter()
                    .any(|e| matches!(e, ClientEvent::ProcessingConditionUnmet { .. }))
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(e.game().memory, 0);
            assert_eq!(e.game().players[1].battle.len(), 1);
            assert_eq!(
                e.game().players[1].battle[0].stack(),
                &["T-U3".to_string(), "T-H5".to_string()]
            );
            assert!(e.game().players[1].trash.is_empty());
        }
    }

    #[test]
    fn on_deletion_plays_under_tamer_card() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Luminamon (Nene Version) on the field; a Nene Amano with a cost-5 Digimon stored under it.
        g.players[0].battle.push(stack_of(1, &["BT19-102"]));
        g.players[0].battle.push(stack_of(2, &["T-UT", "T-NENE"])); // under = T-UT (cost 5)
        // An opponent Digimon big enough to win the battle → deletes Luminamon (Nene Version).
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(17000),
            play_cost: CardNumber::new(17),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NENE, &UNDER_TAMER, &BIG]);
        // §11-2-7-1: a Digimon attack target must be one of the opponent's SUSPENDED Digimon.
        let mut big = stack_of(20, &["T-BIG"]);
        big.suspended = true;
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut opted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Luminamon (Nene Version) lost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-UT")),
            "the under-Tamer cost-5 Digimon was played for free on deletion"
        );
    }
    #[test]
    fn source_selection_lists_both_players_hosts_and_deletes_only_the_selected_host() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-102".into()];
        g.players[0].battle.push(stack_of(1, &["ST2-03", "ST2-07"]));
        g.players[1].battle.push(stack_of(2, &["ST2-03", "ST2-07"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut chosen = false;
        for _ in 0..12 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards {
                    options, locations, ..
                } => {
                    assert!(!chosen, "one source-card window");
                    assert_eq!(options, &["ST2-03", "ST2-03"]);
                    assert_eq!(
                        locations,
                        &[
                            Some(crate::PickLocationData {
                                iid: 1,
                                position: Some(0)
                            }),
                            Some(crate::PickLocationData {
                                iid: 2,
                                position: Some(0)
                            }),
                        ]
                    );
                    chosen = true;
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(chosen);
        assert_eq!(r, StepResult::Idle);
        let game = e.committed();
        assert_eq!(
            game.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec!["ST2-03", "ST2-07"]
        );
        assert!(!game.players[1].battle.iter().any(|i| i.iid == 2));
        assert!(game.players[1].trash.iter().any(|card| card == "ST2-07"));
        // §3-1-3-8: the played card enters its owner's battle area.
        assert_eq!(game.players[1].battle.len(), 1);
        assert_eq!(game.players[1].battle[0].stack(), vec!["ST2-03"]);
    }

    #[test]
    fn source_selection_can_play_a_tamer_but_not_an_option_from_under_a_tamer() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT19-102".into()]));
        g.players[0].battle.push(Instance::new(
            2,
            vec!["BT10-087".into(), "BT2-108".into(), "BT1-086".into()],
        ));
        let mut opponent = Instance::new(3, vec!["ST1-11".into()]);
        opponent.suspended = true;
        g.players[1].battle.push(opponent);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(3),
        });
        let mut chosen = false;
        for _ in 0..12 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards {
                    options, locations, ..
                } => {
                    assert_eq!(options, &["BT10-087"]);
                    assert_eq!(
                        locations[0],
                        Some(crate::PickLocationData {
                            iid: 2,
                            position: Some(0)
                        })
                    );
                    chosen = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(chosen);
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.iid != 2 && i.stack() == vec!["BT10-087"])
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            vec!["BT2-108", "BT1-086"]
        );
    }
}
