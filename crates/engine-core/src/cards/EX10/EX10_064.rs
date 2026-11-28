//! EX10-064 Yuu Amano & Nene Amano（天野ユウ＆天野ネネ） — Tamer / Purple·Black / play cost 4 / [General]/[Bagra Army]/[Twilight].
//! [Effect]
//!   [Start of Your Main Phase] By placing 1 [Bagra Army] or [Twilight] trait Digimon card from your
//!     hand or trash under this Tamer, ＜Draw 1＞.
//!   [All Turns] When any of your [Bagra Army] or [Twilight] trait Digimon cards with DigiXros
//!     requirements would be played, by suspending this Tamer, 1 card from under your Tamers and 1 card
//!     in your trash can also be placed for their DigiXros.
//!   (Rule) Name: Also treated as [Yuu Amano]/[Nene Amano].
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5174 — the [Start Main] placement goes on the BOTTOM of the cards under the Tamer.
//!   Q5175 — the [All Turns] adds 1 under-Tamer card AND 1 trash card to the NORMAL hand/battle
//!   DigiXros materials; either may be used alone. Q5176 — any of your Tamers (not just this one).
//!   Q5177 — triggers per each specified DigiXros card being played. Q5178/Q5179 — two copies stack.
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_064::PLACE_GATE;
use crate::decision::prompt::catalog::ex10_064::PLACE_PICK;

/// A [Bagra Army] OR [Twilight] trait Digimon card (the [Start Main] under-placement candidate).
fn bagra_or_twilight_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex10_064::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex10_064::TRAIT_EXACT_2.matches(&d))
}

/// effect[0] `[Start of Your Main Phase]`: place 1 [Bagra Army]/[Twilight] Digimon from hand or trash
/// under THIS Tamer (the cost), then ＜Draw 1＞.
static PLACE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
            accept: Some(bagra_or_twilight_digimon),
            card_prompt: &PLACE_PICK,
            host: CostPlacementHost::This,
            cards: CostTamerCards::FaceUp(CostCardSources::HandOrTrash),
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

use crate::decision::prompt::catalog::ex10_064::XROS_GATE;

const PERMIT_MATERIALS: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        !common::xros_permission_members(
            ctx,
            false,
            &[
                &crate::card_query::catalog::ex10_064::TRAIT_EXACT_1,
                &crate::card_query::catalog::ex10_064::TRAIT_EXACT_2,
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
                    &crate::card_query::catalog::ex10_064::TRAIT_EXACT_1,
                    &crate::card_query::catalog::ex10_064::TRAIT_EXACT_2,
                ],
            ),
            reduction: 0,
            under_tamer: 1,
            trash: 1,
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-064",
    name: "天野ユウ＆天野ネネ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[
        crate::TypeTrait::GENERAL,
        crate::TypeTrait::BAGRA_ARMY,
        crate::TypeTrait::TWILIGHT,
    ],
    also_named: &["天野ユウ", "天野ネネ"],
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
                "[Start of Your Main Phase] By placing 1 [Bagra Army] or [Twilight] trait Digimon card from your hand or trash under this Tamer, ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】自分の手札/トラッシュから、特徴に「バグラ軍」/「トワイライト」を持つデジモンカード1枚をこのテイマーの下に置くことで、≪1ドロー≫。",
                "【我方主要階段開始時】從我方手牌/廢卡區中，將1張擁有「巴古拉軍」/「Twilight」特徵的數碼寶貝卡放置在此馴獸師下面，《1抽》。",
                "【我方的主要阶段开始时】可从我方的手牌/废弃区中，将1张拥有“巴格拉军”/“黑军”特征的数码宝贝卡牌置于此驯兽师的下方，并《抽1张卡》。",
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
                "[All Turns] When any of your [Bagra Army] or [Twilight] trait Digimon cards with DigiXros requirements would be played, by suspending this Tamer, 1 card from under your Tamers and 1 card in your trash can also be placed for their DigiXros.",
                "【お互いのターン】特徴に「バグラ軍」/「トワイライト」を持ち、デジクロス条件を持つ自分のデジモンカードが登場するとき、このテイマーをレストさせることで、そのカードのデジクロスで自分のテイマーの下とトラッシュのカードも1枚ずつ置ける。",
                "【雙方回合】我方擁有「巴古拉軍」/「Twilight」特徵、持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，我方馴獸師下面和廢卡區的卡片各1張也可以透過該張卡片的數碼合體放置。",
                "【双方的回合】当我方拥有“巴格拉军”/“黑军”特征且拥有数码合体条件的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并可以通过该卡牌的数码合体放置我方驯兽师下方的1张卡牌和废弃区中的1张卡牌。",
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
                stages: &PLACE_STAGES,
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

    // A 2-slot DigiXros card "MatA × MatB" (play cost 3, −1 per material), [Bagra Army].
    static XROS: CardDef = CardDef {
        number: "T-XROS",
        name: "Xrosmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BAGRA_ARMY],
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
        traits: &[crate::TypeTrait::BAGRA_ARMY],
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
        traits: &[crate::TypeTrait::TWILIGHT],
        ..CardDef::EMPTY
    };
    // A non-[Bagra Army]/[Twilight] Digimon (never a [Start Main] under candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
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

    #[test]
    fn data_lines() {
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.play_cost, 4);
        assert_eq!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>(),
            &["ジェネラル", "バグラ軍", "トワイライト"]
        );
        assert_eq!(CARD.also_named, &["天野ユウ", "天野ネネ"]);
        assert!(CARD.rules.is_empty());
        assert!(
            CARD.effects
                .iter()
                .any(|effect| effect.when == When::WouldBePlayed)
        );
    }

    // [Start of Your Main Phase]: place a [Bagra Army] hand card under this Tamer (Q5174 — the
    // BOTTOM of the under-Tamer pile), then ＜Draw 1＞. Driven by the Breeding → Main advance.
    #[test]
    fn start_of_main_places_hand_card_and_draws() {
        let reg = Registry::new(vec![&CARD, &MAT_A, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing out of Breeding is what opens Main
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-064"]));
        g.players[0].hand = vec!["T-MATA".into()]; // a [Bagra Army] Digimon in hand
        g.players[0].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer is still on the field");
        assert_eq!(
            tamer.stack(),
            vec!["T-MATA".to_string(), "EX10-064".to_string()],
            "Q5174: the placed card sits UNDER the Tamer (bottom of the pile)"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-FOE".to_string()],
            "the [Bagra Army] card left the hand and ＜Draw 1＞ replaced it"
        );
        assert_eq!(c.players[0].deck.len(), 2, "one card drawn");
    }

    // [Start of Your Main Phase]: no [Bagra Army]/[Twilight] candidate → the clause never even
    // opens its gate, and nothing is drawn.
    #[test]
    fn start_of_main_no_candidate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-064"]));
        g.players[0].hand = vec!["T-PLN".into()]; // no valid trait
        g.players[0].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-PLN".to_string()], "no draw");
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["EX10-064".to_string()],
            "nothing placed under the Tamer"
        );
    }

    // Declining the gate places nothing and draws nothing.
    #[test]
    fn start_of_main_declined_places_nothing() {
        let reg = Registry::new(vec![&CARD, &MAT_A, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["EX10-064"]));
        g.players[0].hand = vec!["T-MATA".into()];
        g.players[0].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Bool(false)]);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-MATA".to_string()]);
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(c.players[0].battle[0].stack(), vec!["EX10-064".to_string()]);
    }

    // [All Turns]: both DigiXros permissions are declared, active on any turn (`TurnScope::Always`).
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
                    .push(Instance::new(1, vec!["EX10-064".into()]));
                let answers = [Answer::Optional(
                    (answer).then(|| Box::new(Answer::Bool(true))),
                )];
                let ctx = (Ctx::test_new(
                    &game,
                    &reg,
                    Some(1),
                    Some("EX10-064".into()),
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

    // [All Turns] end-to-end: this Tamer lets a DigiXros draw 1 material from UNDER a Tamer AND 1 from
    // the TRASH, suspending it as the cost (mirrors the BT19-087 Nene reuse; Q5175). Revert-proof:
    // dropping EITHER rule-lock makes that material illegal → the whole DigiXros is a no-op.
    #[test]
    fn digixros_uses_under_tamer_and_trash_materials() {
        let reg = Registry::new(vec![&CARD, &XROS, &MAT_A, &MAT_B, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["T-XROS".into()]; // the DigiXros card (hand idx 0)
        g.players[0].trash = vec!["T-MATB".into()]; // trash material (idx 0)
        // This Tamer (iid 1) with MatA stored face-up UNDER it (stack idx 0, below its top).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-MATA", "EX10-064"]));
        let mut e = Engine::new(g, &reg);
        // Not `act_scripted`: `legal_actions` surfaces a DigiXros only as an INITIATION template
        // with an empty material list (the client fills the materials, `Sim::digixros` re-validates),
        // so a fully-specified material set is never a member of that projection.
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
            DecisionKind::Optional { .. }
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
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Tamer on field");
        assert_eq!(
            tamer.stack(),
            vec!["EX10-064".to_string()],
            "MatA left from under the Tamer"
        );
        assert!(tamer.suspended, "the Tamer suspended as the cost");
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-FOE"]));
        g.players[0].security = vec!["EX10-064".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-064")),
            "the Tamer played from security for free"
        );
    }
}
