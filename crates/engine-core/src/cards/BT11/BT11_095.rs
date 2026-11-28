//! BT11-095 Taiki, Kiriha, & Nene（タイキ＆キリハ＆ネネ） — White Tamer, play cost 4, [Xros Heart]/[Blue Flare]/[General].
//! Effect:
//!   [Start of Your Main Phase] By placing 1 Digimon card with [Xros Heart] or [Blue Flare] in its
//!     traits from your hand under this Tamer, ＜Draw 1＞ and gain 1 memory.
//!   [Your Turn] When you would play a Digimon card with a DigiXros requirement, by suspending this
//!     Tamer, you may place cards from under your Tamers as digivolution cards for a DigiXros.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//! Text override (Rule Changes ②, `docs/official-card-text-overrides.md`): the PRINT reads "gain 1
//! memory and ＜Draw 1＞"; official reordered the clause to fix the processing order (§15-1-2: a
//! single effect resolves in the ORDER WRITTEN, so the printed order IS the resolution order, not
//! typography), so the Effect above quotes the CURRENT text — `storage/cards.jsonl` still holds
//! the old print.
//!
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_095::STORE_GATE;
use crate::decision::prompt::catalog::bt11_095::STORE_PICK;

/// "Digimon card with [Xros Heart] or [Blue Flare] in its traits".
fn xros_heart_or_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt11_095::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt11_095::TRAIT_EXACT_2.matches(&d))
}

static START_MAIN_STORE_DRAW_GAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&STORE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(xros_heart_or_blue_flare),
        card_prompt: &STORE_PICK,
        host: CostPlacementHost::This,
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::then_sequence(
            vec![Op::Draw { player: p, n: 1 }],
            move |_, _| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: p,
                    delta: 1,
                }]))
            },
        ))
    }),
});

use crate::decision::prompt::catalog::bt11_095::XROS_GATE;

const PERMIT_MATERIALS: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.turn() == ctx.controller
            && !common::xros_permission_members(ctx, true, &[]).is_empty()
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&XROS_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Replace(|ctx, _| Replace::PermitDigiXros {
            members: common::xros_permission_members(ctx, true, &[]),
            reduction: 0,
            under_tamer: usize::MAX,
            trash: 0,
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-095",
    name: "タイキ＆キリハ＆ネネ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    traits: &[
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
        crate::TypeTrait::GENERAL,
    ],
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
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By placing 1 Digimon card with [Xros Heart] or [Blue Flare] in its traits from your hand under this Tamer, gain 1 memory and ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「クロスハート」か「ブルーフレア」を持つデジモンカード1枚をこのテイマーの下に置くことで、メモリー+1し、≪1ドロー≫。",
                "【我方主要階段開始時】從我方手牌中，將1張擁有「Xros Heart」或「Blue Flare」特徵的數碼寶貝卡放置在此馴獸師下面，記憶體+1，並《1抽》。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张拥有“Xros Heart”或“蓝色闪耀”特征的数码宝贝卡牌置于此驯兽师的下方，并使内存值+1，且《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you would play a Digimon card with a DigiXros requirement, by suspending this Tamer, you may place cards from under your Tamers as digivolution cards for a DigiXros.",
                "【自分のターン】デジクロス条件を持つ自分のデジモンカード1枚を登場させるとき、このテイマーをレストさせることで、自分のテイマーの下のカードもデジクロスで進化元に置ける。",
                "【我方回合】使我方1張持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，我方馴獸師下面的卡片也可以透過數碼合體放置在進化元。",
                "【我方的回合】当我方1张拥有数码合体条件的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并也可以将我方驯兽师下方的卡牌通过数码合体置于进化源中。",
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
                stages: &START_MAIN_STORE_DRAW_GAIN_STAGES,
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
                turn: TurnScope::YourTurn,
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

    static XH_DIGIMON: CardDef = CardDef {
        number: "T-XH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static BF_DIGIMON: CardDef = CardDef {
        number: "T-BF",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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

    // [Start of Your Main Phase]: place a [Xros Heart] hand Digimon under this Tamer → gain 1 + draw 1.
    #[test]
    fn start_main_places_under_self_gains_and_draws() {
        let reg = Registry::new(vec![&CARD, &XH_DIGIMON, &PLAIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, "BT11-095")); // the Tamer
        g.players[0].hand = vec!["T-XH".into(), "T-PLN".into()]; // a Xros Heart Digimon + a non-qualifier
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // draw source
        let before_mem = crate::memory_from(&g, 0);
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let i = options
                        .iter()
                        .position(|c| c == "T-XH")
                        .expect("XH present");
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH"),
            "Xros Heart Digimon placed under the Tamer"
        );
        assert_eq!(crate::memory_from(c, 0) - before_mem, 1, "gained 1 memory");
        // placed 1 (-1) + drew 1 (+1) → hand size unchanged.
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "placed 1 then drew 1 (net 0)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-XH"),
            "the placed card left the hand"
        );
        // Rule Changes ② reordered the printed clause to "＜Draw 1＞ and gain N memory"
        // to fix the processing order. §15-1-2 ("a single effect resolves in the ORDER WRITTEN")
        // is why that is a rules change and not typography; the event stream is the one surface
        // that shows the order today, so that is where it is asserted.
        assert_eq!(
            common::draw_memory_order(&e),
            ["draw", "memory"],
            "＜Draw 1＞ resolves before the memory gain"
        );
    }

    // [Start of Your Main Phase] also accepts a [Blue Flare] Digimon.
    #[test]
    fn start_main_accepts_blue_flare() {
        let reg = Registry::new(vec![&CARD, &BF_DIGIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, "BT11-095"));
        g.players[0].hand = vec!["T-BF".into()];
        g.players[0].deck = vec!["T-BF".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the Tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "Blue Flare Digimon placed under the Tamer"
        );
    }

    // rule[0]: the M9 under-Tamer DigiXros-material permission is active on YOUR turn, off the opponent's.
    #[test]
    fn under_tamer_digixros_permission_your_turn_only() {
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
                    .push(Instance::new(1, vec!["BT11-095".into()]));
                let answers = [Answer::Optional(
                    (answer).then(|| Box::new(Answer::Bool(true))),
                )];
                let ctx = (Ctx::test_new(
                    &game,
                    &reg,
                    Some(1),
                    Some("BT11-095".into()),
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
                if answer && turn == 0 {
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
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT11-095".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-095")),
            "the Tamer played from security for free"
        );
    }

    // Paying the Would-play suspend cost permits and consumes the stored material.
    #[test]
    fn under_tamer_digixros_material_is_spent_and_paid_for() {
        static XR_MAT: CardDef = CardDef {
            number: "T-XRMAT",
            name: "XrMat",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static XR_CARD: CardDef = CardDef {
            number: "T-XRCARD",
            name: "XrCardmon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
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
            .push(xr_stack(1, &["T-XRMAT", "BT11-095"]));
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
            vec!["BT11-095".to_string()],
            "the material left from under the Tamer"
        );
        assert!(
            tamer.suspended,
            "the permitting Tamer suspended as the cost"
        );
    }
}
