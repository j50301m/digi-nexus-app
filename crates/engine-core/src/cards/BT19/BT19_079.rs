//! BT19-079 Taiki Kudo（工藤タイキ） — Tamer / Red / play cost 4 / [General]/[Xros Heart].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [All Turns] When any of your [Xros Heart] trait Digimon cards with DigiXros requirements would be
//!     played, by suspending this Tamer, cards from under your Tamers can also be placed for their
//!     DigiXros.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3138 — normally DigiXros materials come from hand/battle area; this effect ALSO lets you place
//!   cards from UNDER your Tamers for that DigiXros. Q3139 — including from under a Tamer OTHER than this
//!   one. Q3140 — one activation grants materials to each qualifying simultaneous play.
//!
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

use crate::decision::prompt::catalog::bt19_079::XROS_GATE;

const PERMIT_MATERIALS: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !common::xros_permission_members(
            ctx,
            false,
            &[&crate::card_query::catalog::bt19_079::TRAIT_EXACT_1],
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
                &[&crate::card_query::catalog::bt19_079::TRAIT_EXACT_1],
            ),
            reduction: 0,
            under_tamer: usize::MAX,
            trash: 0,
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-079",
    name: "工藤タイキ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::GENERAL, crate::TypeTrait::XROS_HEART],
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
                "[All Turns] When any of your [Xros Heart] trait Digimon cards with DigiXros requirements would be played, by suspending this Tamer, cards from under your Tamers can also be placed for their DigiXros.",
                "【お互いのターン】特徴に「クロスハート」を持ち、デジクロス条件を持つ自分のデジモンカードが登場するとき、このテイマーをレストさせることで、そのカードのデジクロスで自分のテイマーの下のカードも置ける。",
                "【雙方回合】我方擁有「Xros Heart」特徵、持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，我方馴獸師下面的卡片也可以透過該張卡片的數碼合體放置。",
                "【双方的回合】当我方拥有“Xros Heart”特征且拥有数码合体条件的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并可以通过该卡牌的数码合体放置我方驯兽师下方的卡牌。",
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

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn start_of_turn_sets_memory_to_3() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.phase = Phase::Unsuspend;
        g.memory = 1;
        g.players[0].battle.push(on_field(1, "BT19-079"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    #[test]
    fn start_of_turn_no_change_above_2() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.phase = Phase::Unsuspend;
        g.memory = 4;
        g.players[0].battle.push(on_field(1, "BT19-079"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "memory unchanged above 2");
    }

    // [All Turns] M9a: Taiki on the field declares the under-Tamer DigiXros-material permission on
    // BOTH turns (TurnScope::Always — the printed `[All Turns]`, wider than BT10-087's `[Your Turn]`).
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
                    .push(Instance::new(1, vec!["BT19-079".into()]));
                let answers = [Answer::Optional(
                    (answer).then(|| Box::new(Answer::Bool(true))),
                )];
                let ctx = (Ctx::test_new(
                    &game,
                    &reg,
                    Some(1),
                    Some("BT19-079".into()),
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
    fn security_plays_taiki_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT19-079".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-079")),
            "Taiki played from security for free"
        );
    }

    // Paying the Would-play suspend cost permits and consumes the stored material.
    #[test]
    fn under_tamer_digixros_material_is_spent_and_paid_for() {
        static XR_MAT: CardDef = CardDef {
            number: "T-XRMAT",
            name: "XrMat",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static XR_CARD: CardDef = CardDef {
            number: "T-XRCARD",
            name: "XrCardmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            traits: &[crate::TypeTrait::XROS_HEART],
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
            .push(xr_stack(1, &["T-XRMAT", "BT19-079"]));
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
            vec!["BT19-079".to_string()],
            "the material left from under the Tamer"
        );
        assert!(
            tamer.suspended,
            "the permitting Tamer suspended as the cost"
        );
    }
}
