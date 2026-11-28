//! BT19-081 Kiriha Aonuma（蒼沼キリハ） — Tamer / Blue / play cost 3 / [General]/[Blue Flare].
//! [Effect]
//!   [Start of Your Main Phase] By placing 1 Digimon card with the [Blue Flare] or [Xros Heart] trait
//!     from your hand under any of your Tamers, gain 1 memory.
//!   [All Turns] When any of your [Blue Flare] trait Digimon cards with DigiXros requirements would be
//!     played, by suspending this Tamer, cards from under your Tamers can also be placed for their
//!     DigiXros.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3142 — normally DigiXros materials come from hand/battle area; this effect ALSO lets you place
//!   cards from UNDER your Tamers for that DigiXros. Q3143 — including from under a Tamer OTHER than this
//!   one. Q3144 — it triggers for EACH of multiple specified cards played at once.
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_081::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_081::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_081::TAMER_PICK;

/// A Digimon card with the [Blue Flare] or [Xros Heart] trait (the hand-place candidate).
fn blue_flare_or_xros_heart_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt19_081::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_081::TRAIT_EXACT_2.matches(&d))
}

static START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(blue_flare_or_xros_heart_digimon),
        card_prompt: &PLACE_PICK,
        host: CostPlacementHost::OwnTamer(&TAMER_PICK),
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: p,
            delta: 1,
        }]))
    }),
});

use crate::decision::prompt::catalog::bt19_081::XROS_GATE;

const PERMIT_MATERIALS: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !common::xros_permission_members(
            ctx,
            false,
            &[&crate::card_query::catalog::bt19_081::TRAIT_EXACT_1],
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
                &[&crate::card_query::catalog::bt19_081::TRAIT_EXACT_1],
            ),
            reduction: 0,
            under_tamer: usize::MAX,
            trash: 0,
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-081",
    name: "蒼沼キリハ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::GENERAL, crate::TypeTrait::BLUE_FLARE],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 Digimon card with the [Blue Flare] or [Xros Heart] trait from your hand under any of your Tamers, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「ブルーフレア」/「クロスハート」を持つデジモンカード1枚を自分のテイマーの下に置くことで、メモリー＋1。",
                "【我方主要階段開始時】從我方手牌中，將1張擁有「Blue Flare」/「Xros Heart」特徵的數碼寶貝卡放置在我方馴獸師下面，記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“蓝色闪耀”/“Xros Heart”特征的数码宝贝卡牌置于我方驯兽师的最下方，并使内存值+1。",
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
                "[All Turns] When any of your [Blue Flare] trait Digimon cards with DigiXros requirements would be played, by suspending this Tamer, cards from under your Tamers can also be placed for their DigiXros.",
                "【お互いのターン】特徴に「ブルーフレア」を持ち、デジクロス条件を持つ自分のデジモンカードが登場するとき、このテイマーをレストさせることで、そのカードのデジクロスで自分のテイマーの下のカードも置ける。",
                "【雙方回合】我方擁有「Blue Flare」特徵、持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，我方馴獸師下面的卡片也可以透過該張卡片的數碼合體放置。",
                "【双方的回合】当我方拥有“蓝色闪耀”特征且拥有数码合体条件的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并可以通过该卡牌的数码合体放置我方驯兽师下方的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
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

    static BLUE_FLARE_MON: CardDef = CardDef {
        number: "T-BF",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [Start of Your Main Phase]: place a [Blue Flare] Digimon from hand under this Tamer → +1 memory.
    #[test]
    fn start_main_places_under_tamer_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE_MON]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-081")); // the only Tamer (no host pick)
        g.players[0].hand = vec!["T-BF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires [Start of Your Main Phase]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Kiriha");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "the Blue Flare Digimon was placed under the Tamer"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-BF"),
            "the placed card left the hand"
        );
        assert_eq!(c.memory, 6, "+1 memory from the placement");
    }

    // No eligible hand Digimon → the gate is never offered.
    #[test]
    fn start_main_no_offer_without_candidate() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-081"));
        g.players[0].hand = vec!["T-FILL".into()]; // no [Blue Flare]/[Xros Heart] trait
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::AdvancePhase),
            StepResult::Idle,
            "no candidate → no gate"
        );
        assert_eq!(e.committed().memory, 5, "no memory gained");
    }

    // [All Turns] M9a: permission active on BOTH turns (TurnScope::Always).
    #[test]
    fn all_turns_declares_under_tamer_digixros_permission() {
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
                    .push(Instance::new(1, vec!["BT19-081".into()]));
                let answers = [Answer::Optional(
                    (answer).then(|| Box::new(Answer::Bool(true))),
                )];
                let ctx = (Ctx::test_new(
                    &game,
                    &reg,
                    Some(1),
                    Some("BT19-081".into()),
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
                        if cost.is_empty() && paid_game.players[0].battle[0].suspended && under_tamer == usize::MAX && trash == 0)
                    );
                } else {
                    assert!(matches!(outcome, crate::OutcomeData::Nothing));
                }
            }
        }
    }

    #[test]
    fn security_plays_kiriha_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.phase = Phase::Main;
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT19-081".into()];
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
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-081")),
            "Kiriha played from security for free"
        );
    }

    // Paying the Would-play suspend cost permits and consumes the stored material.
    #[test]
    fn under_tamer_digixros_material_is_spent_and_paid_for() {
        static XR_MAT: CardDef = CardDef {
            number: "T-XRMAT",
            name: "XrMat",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static XR_CARD: CardDef = CardDef {
            number: "T-XRCARD",
            name: "XrCardmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            traits: &[crate::TypeTrait::BLUE_FLARE],
            play_cost: CardNumber::new(3),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["XrMat"]),
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 1,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        fn xr_stack(iid: crate::Iid, cards: &[&str]) -> Instance {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        }
        let reg = Registry::new(vec![&CARD, &XR_CARD, &XR_MAT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-XRCARD".into()];
        // This Tamer with the material stored face-up UNDER it — the shape the permission names.
        g.players[0]
            .battle
            .push(xr_stack(1, &["T-XRMAT", "BT19-081"]));
        let mut e = Engine::new(g, &reg);
        // Not `act_scripted`: `legal_actions` surfaces a DigiXros only as an INITIATION template
        // with an empty material list, so a fully specified one is never a member of it.
        let r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![crate::XrosMaterialData::UnderTamer(1, 0)],
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the permission has a real optional cost"
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        let xros = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-XRCARD"))
            .expect("the DigiXros card was played");
        assert!(
            xros.stack().iter().any(|x| x == "T-XRMAT"),
            "the under-Tamer material was placed as a digivolution card"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer is still on the field");
        assert_eq!(
            tamer.stack(),
            vec!["BT19-081".to_string()],
            "the material left from under the Tamer"
        );
        assert!(
            tamer.suspended,
            "the permitting Tamer suspended as the cost"
        );
    }
}
