//! BT19-087 Nene Amano（天野ネネ） — Black Tamer, play cost 4, [General]/[Twilight].
//! Effect: [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!         [All Turns] When any of your [Composite] or [Twilight] trait Digimon cards with DigiXros
//!           requirements would be played, by suspending this Tamer, 1 card under your Tamers and 1
//!           card in your trash can also be placed for their DigiXros.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//! Q&A: Q3152 — triggers for your [Composite]-trait OR [Twilight]-trait DigiXros cards. Q3153 — in
//!   ADDITION to the normal hand / battle-area materials, 1 card from under your Tamers AND 1 card
//!   from your trash may be placed; either may be used alone. Q3154 — any of your Tamers (not just
//!   this one). Q3156/Q3157 — two copies stack (each grants its own +1 under-Tamer / +1 trash).
//!
//! Whole-card ownership: a `[Start of Your Turn]` box, the `[All Turns]` permission (TWO rule-locks),
//! and a `[Security]` box.
use crate::cards::prelude::*;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

use crate::decision::prompt::catalog::bt19_087::XROS_GATE;

const PERMIT_MATERIALS: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !common::xros_permission_members(
            ctx,
            false,
            &[
                &crate::card_query::catalog::bt19_087::TRAIT_EXACT_1,
                &crate::card_query::catalog::bt19_087::TRAIT_EXACT_2,
            ],
        )
        .is_empty()
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&XROS_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PermitDigiXros {
            members: common::xros_permission_members(
                ctx,
                false,
                &[
                    &crate::card_query::catalog::bt19_087::TRAIT_EXACT_1,
                    &crate::card_query::catalog::bt19_087::TRAIT_EXACT_2,
                ],
            ),
            reduction: 0,
            under_tamer: 1,
            trash: 1,
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-087",
    name: "天野ネネ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::GENERAL, crate::TypeTrait::TWILIGHT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[1],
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
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Composite] or [Twilight] trait Digimon cards with DigiXros requirements would be played, by suspending this Tamer, 1 card under your Tamers and 1 card in your trash can also be placed for their DigiXros.",
                "【お互いのターン】特徴に「合成型」/「トワイライト」を持ち、デジクロス条件を持つ自分のデジモンカードが登場するとき、このテイマーをレストさせることで、そのカードのデジクロスで自分のテイマーの下とトラッシュのカードも1枚ずつ置ける。",
                "【雙方回合】我方擁有「合成型」/「Twilight」特徵、持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，我方馴獸師下面和廢卡區的卡片各1張也可以透過該張卡片的數碼合體放置。",
                "【双方的回合】当我方拥有“合成型”/“黑军”特征且拥有数码合体条件的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并可以通过该卡牌的数码合体放置我方驯兽师下方的1张卡牌和废弃区中的1张卡牌。",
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
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PERMIT_MATERIALS,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 2-slot DigiXros card "MatA × MatB" (play cost 3, −1 per material).
    static XROS: CardDef = CardDef {
        number: "T-XROS",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::COMPOSITE],
        digixros: &[XrosReq {
            materials: &[
                XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["MatA"]),
                    ..XrosMaterialSpec::EMPTY
                },
                XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["MatB"]),
                    ..XrosMaterialSpec::EMPTY
                },
            ],
            cost_reduction: 1,
            distinct_numbers: false,
            distinct_names: false,
        }],
        ..CardDef::EMPTY
    };
    static MAT_A: CardDef = CardDef {
        number: "T-MATA",
        name: "MatA",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MAT_B: CardDef = CardDef {
        number: "T-MATB",
        name: "MatB",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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

    // [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT19-087"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [All Turns]: Nene declares BOTH the under-Tamer AND the trash DigiXros-material permission,
    // active on any turn (`TurnScope::Always`).
    #[test]
    fn declares_both_digixros_permissions() {
        static INCOMING: CardDef = CardDef {
            number: "T-PERMITTED",
            name: "Permitted",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            traits: &[
                crate::TypeTrait::XROS_HEART,
                crate::TypeTrait::BLUE_FLARE,
                crate::TypeTrait::COMPOSITE,
                crate::TypeTrait::TWILIGHT,
                crate::TypeTrait::BAGRA_ARMY,
            ],
            digixros: &[XrosReq {
                materials: &[],
                cost_reduction: 1,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &INCOMING]);
        for turn in [0, 1] {
            for answer in [false, true] {
                let mut game = Game::new();
                game.turn = turn;
                game.players[0]
                    .battle
                    .push(Instance::new(1, vec!["BT19-087".into()]));
                let answers = [Answer::Optional(
                    (answer).then(|| Box::new(Answer::Bool(true))),
                )];
                let ctx = (Ctx::test_new(
                    &game,
                    &reg,
                    Some(1),
                    Some("BT19-087".into()),
                    0,
                    crate::LiveEvent::WouldBePlayed {
                        members: vec![PlayDeclaration {
                            from_zone: Some(PlayedFrom::Hand),
                            player: 0,
                            card: "T-PERMITTED".into(),
                        }],
                    },
                    When::WouldBePlayed,
                    None,
                    None,
                    None,
                    &answers,
                    0,
                ))
                .test_activation();
                let effect = CARD
                    .effects
                    .iter()
                    .find(|effect| effect.when == When::WouldBePlayed)
                    .unwrap();
                let (outcome, paid_game) =
                    crate::sim::Sim::test_cost_body(effect, &ctx, &answers).unwrap();
                if answer {
                    assert!(
                        matches!(outcome, crate::OutcomeData::Prevent(crate::PendingReplacementData { cost_sequence: cost, replace: crate::ReplaceData::PermitDigiXros { under_tamer, trash, .. } })
                        if cost.is_empty() && paid_game.players[0].battle[0].suspended && under_tamer == 1 && trash == 1)
                    );
                } else {
                    assert!(matches!(outcome, crate::OutcomeData::Nothing));
                }
            }
        }
    }

    // N4 end-to-end: Nene lets a DigiXros draw 1 material from UNDER a Tamer AND 1 from the TRASH,
    // suspending Nene as the cost. Revert-proof: drop EITHER rule-lock → that material becomes illegal
    // → the whole DigiXros is a no-op → the asserts fail.
    #[test]
    fn digixros_uses_under_tamer_and_trash_materials_via_nene() {
        let reg = Registry::new(vec![&CARD, &XROS, &MAT_A, &MAT_B, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-XROS".into()]; // the DigiXros card (hand idx 0)
        g.players[0].trash = vec!["T-MATB".into()]; // trash material (idx 0)
        // Nene (iid 1) with MatA stored face-up UNDER her (stack idx 0, below her top).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-MATA", "BT19-087"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::UnderTamer(1, 0),
                crate::XrosMaterialData::Trash(0),
            ],
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the permission has a real optional cost"
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::YesNo | DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        let xros = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-XROS"))
            .expect("the DigiXros card was played");
        assert!(
            xros.stack().iter().any(|x| x == "T-MATA"),
            "under-Tamer material placed"
        );
        assert!(
            xros.stack().iter().any(|x| x == "T-MATB"),
            "trash material placed"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the trash material was consumed"
        );
        let nene = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Nene on field");
        assert_eq!(
            nene.stack(),
            vec!["BT19-087".to_string()],
            "MatA left from under Nene"
        );
        assert!(nene.suspended, "Nene suspended as the cost");
    }

    #[test]
    fn paid_zone_caps_stack_and_expire_with_the_play() {
        let reg = Registry::new(vec![&CARD, &XROS, &MAT_A, &MAT_B]);
        for payers in [1, 2] {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 2;
            game.memory = 5;
            game.next_iid = 50;
            game.players[0].hand = vec!["T-XROS".into(), "T-XROS".into()];
            game.players[0].trash = vec!["T-MATB".into()];
            game.players[0]
                .battle
                .push(stack_of(1, &["T-MATA", "T-MATB", "BT19-087"]));
            if payers == 2 {
                game.players[0].battle.push(stack_of(2, &["BT19-087"]));
            }
            let mut engine = Engine::new(game, &reg);
            assert_eq!(
                engine.act(Action::DigiXros {
                    player: 0,
                    hand_idx: 0,
                    materials: Vec::new()
                }),
                StepResult::AwaitDecision
            );
            for _ in 0..payers {
                let answer = match engine.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseReaction { .. } => Answer::Number(0),
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    ref other => panic!("unexpected play window: {other:?}"),
                };
                assert_eq!(engine.answer_choice(answer), StepResult::AwaitDecision);
            }
            let question = engine.decision().cloned().unwrap();
            let DecisionKind::ChooseMaterials {
                zones, constraints, ..
            } = &question.kind
            else {
                panic!("material pick: {question:?}");
            };
            assert_eq!(
                constraints.limits,
                vec![
                    crate::MaterialLimit {
                        min: 0,
                        indices: vec![0, 1],
                        max: payers
                    },
                    crate::MaterialLimit {
                        min: 0,
                        indices: vec![2],
                        max: payers
                    },
                ]
            );
            assert_eq!(
                zones,
                &[CardZone::UnderTamer, CardZone::UnderTamer, CardZone::Trash]
            );
            if payers == 1 {
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![0, 1])),
                    StepResult::AwaitDecision
                );
                assert_eq!(engine.decision(), Some(&question));
            }
            let snapshot =
                serde_json::from_str(&serde_json::to_string(&engine.snapshot()).unwrap()).unwrap();
            let mut engine = Engine::restore(snapshot, &reg);
            let selected = if payers == 1 { vec![0, 2] } else { vec![0, 1] };
            assert_eq!(
                engine.answer_choice(Answer::Indices(selected)),
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 4);
            assert!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .filter(|instance| instance.iid <= payers as crate::Iid)
                    .all(|instance| instance.suspended)
            );
            let next_material = if payers == 1 {
                crate::XrosMaterialData::UnderTamer(1, 0)
            } else {
                crate::XrosMaterialData::Trash(0)
            };
            assert_eq!(
                engine.act(Action::DigiXros {
                    player: 0,
                    hand_idx: 0,
                    materials: vec![next_material]
                }),
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 4);
            assert_eq!(engine.committed().players[0].hand, ["T-XROS"]);
            assert_eq!(engine.committed().players[0].battle.len(), payers + 1);
        }
    }

    // [Security]: play Nene for free off a security check.
    #[test]
    fn security_plays_nene_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FOE"]));
        g.players[0].security = vec!["BT19-087".into()];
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
        assert!(e.events().iter().any(|event| matches!(
            event,
            ClientEvent::SecurityCardMoved {
                attack_id: Some(1),
                player: 0,
                card,
                to: Zone::BattleArea,
                to_iid: Some(50),
            } if card == "BT19-087"
        )));
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-087")),
            "Nene played from security for free"
        );
    }
}
