//! BT10-087 Taiki Kudo（工藤タイキ） — Red Tamer, play cost 3, [General]/[Xros Heart].
//! Effect:
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Xros Heart] in its traits among
//!     them to your hand, and place 1 Digimon card with [Xros Heart] in its traits among them under
//!     this Tamer. Place the rest at the bottom of your deck in any order.
//!   [Your Turn] When you would play 1 Digimon with DigiXros requirements, by suspending this Tamer,
//!     you may place cards from under your Tamers as digivolution cards for a DigiXros.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.

use crate::card_query::catalog::bt10_087 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_087::GROUP_XROS_HEART_TO_HAND;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt10_087::GROUP_XROS_HEART_UNDER_TAMER;

use crate::decision::prompt::catalog::bt10_087::ADD_PROMPT;
use crate::decision::prompt::catalog::bt10_087::UNDER_PROMPT;

/// "[Xros Heart] in its traits" (any card type) — the add-to-hand predicate.
fn xros_heart(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_XROS_HEART)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the hand add and the place-under are roles over the same reveal —
            // "DISTINCT revealed offsets" is the window's unconditional cross-role exclusion. The
            // place-under role exists only while this Tamer is a field instance (the `[On Play]` carrier).
            let hand_eligible = revealed_offsets_where(&revealed, xros_heart);
            let under_eligible =
                revealed_offsets_where(&revealed, |r| r.is_digimon_card() && xros_heart(r));
            // When the place-under role exists, the hand add must not take the only [Xros Heart]
            // DIGIMON while a non-Digimon [Xros Heart] card could fill the hand instead.
            let hand_cands = if ctx.self_iid.clone().is_none() {
                hand_eligible
            } else {
                joint_first_role_cands(&hand_eligible, &under_eligible)
            };
            let mut roles = vec![RevealRoleSpec {
                label: ADD_PROMPT.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_XROS_HEART_TO_HAND.clone()),
                    eligible: hand_cands,
                    min: 1,
                    max: 1,
                }],
            }];
            if ctx.self_iid.clone().is_some() {
                roles.push(RevealRoleSpec {
                    label: UNDER_PROMPT.clone(),
                    groups: vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_XROS_HEART_UNDER_TAMER.clone()),
                        eligible: under_eligible,
                        min: 1,
                        max: 1,
                    }],
                });
            }
            let sets =
                ctx.pick_roles_from_revealed_prompt(&revealed, roles, &REVEAL_ROLES_WINDOW)?;
            let hand_offset: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            let under_offset: Option<DeckOffset> = sets.get(1).and_then(|s| s.first().copied());
            Ok(Outcome::Sequence(vec![{
                let mut routes = vec![RevealRoute::Hand(hand_offset)];
                if let Some((host, offsets)) = ctx
                    .self_iid
                    .clone()
                    .zip(under_offset)
                    .map(|(tamer, o)| (tamer, vec![o]))
                {
                    routes.push(RevealRoute::Under {
                        host,
                        offsets,
                        face_down: false,
                        tamer_only: true,
                    });
                }
                Op::RouteRevealed {
                    batch,
                    routes,
                    rest: RevealRemainder::DeckBottom,
                }
            }]))
        },
    ))
}

use crate::decision::prompt::catalog::bt10_087::XROS_GATE;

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
    number: "BT10-087",
    name: "工藤タイキ",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Security] Play this card without paying its memory cost.",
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Xros Heart] in its traits among them to your hand, and place 1 Digimon card with [Xros Heart] in its traits among them under this Tamer. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「クロスハート」を持つカード1枚を手札に加え、特徴に「クロスハート」を持つデジモンカード1枚をこのテイマーの下に置く。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「Xros Heart」特徵的卡片加入手牌、1張擁有「Xros Heart」特徵的數碼寶貝卡放置在此馴獸師下面。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“Xros Heart”特征的卡牌加入手牌，1张拥有“Xros Heart”特征的数码宝贝卡牌置于此驯兽师的下方。剩余的卡牌可自选顺序放回卡组最下方。",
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
                "[Your Turn] When you would play 1 Digimon with DigiXros requirements, by suspending this Tamer, you may place cards from under your Tamers as digivolution cards for a DigiXros.",
                "【自分のターン】デジクロス条件を持つ自分のデジモンカード1枚を登場させるとき、このテイマーをレストさせることで、自分のテイマーの下のカードもデジクロスで進化元に置ける。",
                "【我方回合】使我方1張持有數碼合體條件的數碼寶貝卡登場時，使此馴獸師休息，我方馴獸師下面的卡片也可以透過數碼合體放置在進化元。",
                "【我方的回合】当我方1张拥有数码合体条件的数码宝贝卡牌将要登场时，可将此驯兽师转换为休息状态，并也可以将我方驯兽师下方的卡牌通过数码合体置于进化源中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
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

    static XH_CARD: CardDef = CardDef {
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
    // A SECOND distinct [Xros Heart] Digimon (so the hand-add and place-under picks differ).
    static XH_CARD2: CardDef = CardDef {
        number: "T-XH2",
        name: "バリスタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // A [Xros Heart] NON-Digimon (a Tamer) — eligible to ADD to hand, NOT to place under (Digimon only).
    static XH_TAMER: CardDef = CardDef {
        number: "T-XHT",
        name: "天野ネネ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::XROS_HEART],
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
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [On Play]: reveal 4, ADD 1 [Xros Heart] card to hand AND place 1 [Xros Heart] DIGIMON FACE-UP
    // under this Tamer (B1), rest → deck bottom. Drives BOTH picks via the real `Action` path and
    // asserts each landing (D — load-bearing, not just a helper call).
    #[test]
    fn on_play_adds_to_hand_and_places_digimon_under_tamer() {
        let reg = Registry::new(vec![&CARD, &XH_CARD, &XH_CARD2, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-087".into()];
        // tail = top: revealed 4 = XH(o0), XH2(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-XH2".into(),
            "T-XH".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window: add-to-hand takes XH (option 0), place-under takes XH2 (option 1).
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Clause 1: XH added to hand.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XH".to_string()),
            "a [Xros Heart] card was added to hand"
        );
        // Clause 2: XH2 placed FACE UP (a face-up slot, not a face-down one) under the Tamer.
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-087"))
            .expect("Taiki on the field");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH2"),
            "a [Xros Heart] Digimon was placed FACE UP under this Tamer (a public DigiXros material)"
        );
        assert!(
            tamer.stored_facedown().is_empty(),
            "the placement is FACE UP (public), not face down"
        );
        // The non-chosen filler went to the deck bottom; XH2 left the deck.
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-XH2"),
            "the placed card left the deck"
        );
    }

    // The place-under-Tamer clause needs a [Xros Heart] DIGIMON: a [Xros Heart] non-Digimon (Tamer)
    // is eligible to ADD to hand but NOT to place under (Digimon-only). With only an XH Tamer + filler,
    // the under-Tamer clause is skipped (nothing placed) — proving the Digimon-type gate.
    #[test]
    fn on_play_place_under_requires_a_digimon() {
        let reg = Registry::new(vec![&CARD, &XH_TAMER, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-087".into()];
        // revealed: XHT(o0), FILL, FILL, FILL — only the Tamer carries [Xros Heart].
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-XHT".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XHT".to_string()),
            "the XH Tamer was added to hand"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-087"))
            .expect("Taiki on the field");
        assert_eq!(
            tamer.stack(),
            vec!["BT10-087".to_string()],
            "no Digimon among the reveal → nothing placed under the Tamer"
        );
    }

    // The Would-play permission is available only on the controller's turn.
    #[test]
    fn your_turn_declares_under_tamer_digixros_permission() {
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
                    .push(Instance::new(1, vec!["BT10-087".into()]));
                let answers = [Answer::Optional(
                    (answer).then(|| Box::new(Answer::Bool(true))),
                )];
                let ctx = (Ctx::test_new(
                    &game,
                    &reg,
                    Some(1),
                    Some("BT10-087".into()),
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
    fn security_plays_taiki_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT10-087".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT10-087")),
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
            .push(xr_stack(1, &["T-XRMAT", "BT10-087"]));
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
            vec!["BT10-087".to_string()],
            "the material left from under the Tamer"
        );
        assert!(
            tamer.suspended,
            "the permitting Tamer suspended as the cost"
        );
    }

    // Joint satisfiability (§1-3-2): the reveal holds ONE [Xros Heart] Digimon (in BOTH roles'
    // sets) and a [Xros Heart] Tamer (hand-only). LOAD-BEARING ordering: the Digimon is ON TOP,
    // so the greedy answer would add it to hand and starve the place-under role — the pre-filter
    // reserves it for the place, so the Tamer goes to hand AND the Digimon goes under.
    #[test]
    fn overlap_prefilter_keeps_place_under_fillable() {
        let reg = Registry::new(vec![&CARD, &XH_CARD, &XH_TAMER, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT10-087".into()];
        // tail = top: revealed 4 = XH(o0, Digimon overlap), XH_TAMER(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-XHT".into(),
            "T-XH".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-XHT".to_string()),
            "the hand-only [Xros Heart] Tamer fills the hand add"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT10-087"))
            .expect("Taiki on the field");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH"),
            "the overlap Digimon is kept for (and placed by) the place-under role"
        );
    }
}
