//! P-224 天野コトネ — tamer; colors black; play/use cost 3.
//! Level None; DP None; None; None; traits クロスハート/トワイライト.
//! Normal digivolution: [].
//! effect (en): [Start of Your Main Phase] [On Play] By placing 1 [Xros Heart] or [Twilight] trait Digimon card from your hand or trash under this Tamer, if you have 7 or fewer cards in your hand, ＜Draw 1＞.[Main] By suspending this Tamer, you may play 1 level 5 or higher [Xros Heart] trait Digimon card from under any of your Tamers with the play cost reduced by 1.
//! inherited_effect (en): none
//! security_effect (en): [Security] Play this card without paying the cost.
//! effect (ja): 【自分のメインフェイズ開始時】【登場時】自分の手札/トラッシュから、特徴に「クロスハート」/「トワイライト」を持つデジモンカード1枚をこのテイマーの下に置くことで、自分の手札が7枚以下なら、≪1ドロー≫。【メイン】このテイマーをレストさせることで、自分のテイマーの下から、特徴に「クロスハート」を持つLv.5以上のデジモンカード1枚を支払う登場コスト-1で登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードをコストを支払わずに登場させる。
//! effect (zh-Hant): 【我方主要階段開始時】【登場時】從我方手牌/廢卡區中，將1張擁有「Xros Heart」/「Twilight」特徵的數碼寶貝卡放置在此馴獸師下面，若我方手牌在7張卡片以下，《1抽》。【主要】使此馴獸師休息，從我方馴獸師下面，1張擁有「Xros Heart」特徵Lv.5以上的數碼寶貝卡耗費登場消耗值-1即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】不需耗費消耗值即可登場。
//! effect (zh-Hans): 【我方的主要阶段开始时】【登场时】可从我方的手牌/废弃区中，将1张拥有“Xros Heart”/“黑军”特征的数码宝贝卡牌置于此驯兽师的下方，且若我方持有的手牌不多于7张，则《抽1张卡》。
//! effect (zh-Hans): 【主要】可将此驯兽师转换为休息状态，并可以从我方驯兽师的下方，以需支付的登场费用-1登场1张拥有“Xros Heart”特征且Lv.5或更高等级的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】不支付费用登场此卡牌。
//! Q6119: はい、発揮できます。

use crate::card_query::catalog::p_224 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_224::*;

fn play(ctx: &Ctx) -> RunResult {
    let hosts: Vec<_> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                && any_under_card(ctx, i.iid(), |d| {
                    d.is_digimon_card()
                        && d.printed_level().at_least(5)
                        && query::PLAY_XROS.matches(&d)
                })
        })
        .map(|i| i.iid())
        .collect();
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 0, 1, &HOST)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(card) = pick_under_card(
        ctx,
        host,
        |d| d.is_digimon_card() && d.printed_level().at_least(5) && query::PLAY_XROS.matches(&d),
        &PLAY,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
        card,
        payment: Payment::PrintedCost { discount: 1 },
        trigger_on_play: true,
        then_grant: None,
    }]))
}
static STORE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: |d| d.is_digimon_card() && (query::XROS.matches(&d) || query::TWILIGHT.matches(&d)),
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&COST),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(if ctx.game.hand_len(ctx.controller) <= 7 {
            Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }])
        } else {
            Outcome::Nothing
        })
    }),
});
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::SuspendSelf),
    benefit: &EffectStage::Process(|ctx, _| play(ctx)),
});

pub static CARD: CardDef = CardDef {
    number: "P-224",
    name: "天野コトネ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::XROS_HEART, TypeTrait::TWILIGHT],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &STORE,
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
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
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] By placing 1 [Xros Heart] or [Twilight] trait Digimon card from your hand or trash under this Tamer, if you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札/トラッシュから、特徴に「クロスハート」/「トワイライト」を持つデジモンカード1枚をこのテイマーの下に置くことで、自分の手札が7枚以下なら、≪1ドロー≫。",
                "【我方主要階段開始時】【登場時】從我方手牌/廢卡區中，將1張擁有「Xros Heart」/「Twilight」特徵的數碼寶貝卡放置在此馴獸師下面，若我方手牌在7張卡片以下，《1抽》。",
                "【我方的主要阶段开始时】【登场时】可从我方的手牌/废弃区中，将1张拥有“Xros Heart”/“黑军”特征的数码宝贝卡牌置于此驯兽师的下方，且若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By suspending this Tamer, you may play 1 level 5 or higher [Xros Heart] trait Digimon card from under any of your Tamers with the play cost reduced by 1.",
                "【メイン】このテイマーをレストさせることで、自分のテイマーの下から、特徴に「クロスハート」を持つLv.5以上のデジモンカード1枚を支払う登場コスト-1で登場できる。",
                "【主要】使此馴獸師休息，從我方馴獸師下面，1張擁有「Xros Heart」特徵Lv.5以上的數碼寶貝卡耗費登場消耗值-1即可登場。",
                "【主要】可将此驯兽师转换为休息状态，并可以从我方驯兽师的下方，以需支付的登场费用-1登场1张拥有“Xros Heart”特征且Lv.5或更高等级的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-SOURCE",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
            Color::White,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        traits: &[
            TypeTrait::XROS_HEART,
            TypeTrait::CS,
            TypeTrait::CHRONICLE,
            TypeTrait::TS,
            TypeTrait::MINERAL,
            TypeTrait::DM,
            TypeTrait::COMPOSITE,
        ],
        ..CardDef::EMPTY
    };
    static MATCH: CardDef = CardDef {
        number: "T537-MIDDLE-MATCH",
        name: "ティラノモン",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        attribute: Attribute::Social,
        traits: &[
            TypeTrait::TS,
            TypeTrait::TITAN,
            TypeTrait::DARK_MASTERS,
            TypeTrait::X_ANTIBODY,
            TypeTrait::CHRONICLE,
            TypeTrait::DM,
            TypeTrait::CS,
            TypeTrait::MINERAL,
            TypeTrait::THREE_MUSKETEERS,
            TypeTrait::XROS_HEART,
            TypeTrait::COMPOSITE,
            TypeTrait::LIBERATOR,
            TypeTrait::NAVI,
        ],
        ..CardDef::EMPTY
    };
    static ENEMY: CardDef = CardDef {
        number: "T537-MIDDLE-ENEMY",
        name: "Enemy",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T537-MIDDLE-OTHER",
        name: "Other",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T537-MIDDLE-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> (Game, Registry) {
        let mut cards = crate::cards::all_cards();
        cards.extend([&SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER]);
        let r = Registry::new(cards);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.turn = seat;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.ensure_next_iid(100);
        for p in &mut g.players {
            p.deck = vec![MATCH.number.into(); 20];
            p.security = vec![SecCard::down(OTHER.number.into()); 5];
        }
        g.players[seat].battle = vec![
            Instance::new(1, vec![SOURCE.number.into()]),
            Instance::new(2, vec![MATCH.number.into()]),
        ];
        g.players[1 - seat].battle = vec![
            Instance::new(10, vec![ENEMY.number.into()]),
            Instance::new(11, vec![OTHER.number.into()]),
        ];
        g.players[seat].hand = vec![CARD.number.into(), MATCH.number.into()];
        g.players[seat].trash = vec![
            MATCH.number.into(),
            SOURCE.number.into(),
            OTHER.number.into(),
        ];
        (g, r)
    }
    fn pick(kind: &DecisionKind, decline: bool) -> Answer {
        match kind {
            DecisionKind::Optional { selection } => {
                if decline {
                    Answer::Optional(None)
                } else {
                    Answer::Optional(Some(Box::new(pick(selection, false))))
                }
            }
            DecisionKind::YesNo => Answer::Bool(!decline),
            DecisionKind::Confirm => Answer::Bool(true),
            DecisionKind::ChooseRevealedRoles { roles, .. } => common::greedy_role_answer(roles),
            DecisionKind::ChooseDigimon {
                options,
                min,
                allow_none,
                ..
            } => Answer::Iids(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                options
                    .iter()
                    .take(usize::from((*min).max(1)))
                    .copied()
                    .collect()
            }),
            DecisionKind::ChooseMaterials {
                constraints,
                min,
                optional,
                ..
            } => Answer::Indices(if decline && *optional {
                vec![]
            } else {
                constraints
                    .complete_selection(&[], *min)
                    .expect("the actual material window must have a complete selection")
            }),
            DecisionKind::ChooseCards {
                options,
                min,
                allow_none,
                ..
            } => Answer::Indices(if decline && (*min == 0 || *allow_none) {
                vec![]
            } else {
                (0..options.len().min(usize::from((*min).max(1)))).collect()
            }),
            DecisionKind::ChoosePendingEffect { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseReaction { options } => {
                Answer::Number(if decline { options.len() as i32 } else { 0 })
            }
            DecisionKind::ChooseMode { decline: d, .. } => {
                Answer::Number(if decline { d.unwrap_or(0) as i32 } else { 0 })
            }
            DecisionKind::ChooseNumber { min, .. } => Answer::Number(*min),
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChooseGrouped {
                groups,
                combos,
                allow_none,
                ..
            } => Answer::Indices(if decline && *allow_none {
                vec![]
            } else if let Some(c) = combos.first() {
                c.clone()
            } else {
                groups
                    .iter()
                    .flat_map(|g| g.eligible.iter().take(usize::from(g.min)))
                    .copied()
                    .collect()
            }),
            other => panic!("unhandled actual decision {other:?}"),
        }
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        for _ in 0..80 {
            let Some(d) = e.decision().cloned() else {
                return;
            };
            assert!(!matches!(
                answer(e, r, pick(&d.kind, decline)),
                StepResult::Failed(_)
            ));
        }
        panic!("actual choices did not finish")
    }
    fn play<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        let p = e.game().turn;
        let a = if CARD.card_type == CardType::Option {
            Action::UseOption {
                player: p,
                hand_idx: 0,
            }
        } else {
            Action::PlayFromHand { player: p, idx: 0 }
        };
        assert!(!matches!(input(e, r, Ok(a)), StepResult::Failed(_)));
        finish(e, r, decline);
    }
    fn owned<'a>(e: &'a Engine<'_>, seat: Pid) -> &'a crate::Player {
        &e.game().players[seat]
    }
    fn top_count(e: &Engine<'_>, seat: Pid, number: &str) -> usize {
        owned(e, seat)
            .battle
            .iter()
            .filter(|i| i.stack_top().is_some_and(|c| c == number))
            .count()
    }
    #[test]
    fn actual_on_play_or_option_main_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert!(
                owned(&e, seat)
                    .battle
                    .iter()
                    .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                    .unwrap()
                    .stack()
                    .iter()
                    .any(|c| c == MATCH.number)
            );
            assert_eq!(owned(&e, seat).hand.len(), 1);
        }
    }
    #[test]
    fn declining_the_optional_fee_or_play_preserves_cards_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(owned(&e, seat).hand.len(), 1);
        }
    }

    static EVOLUTION: CardDef = CardDef {
        number: "T537-MIDDLE-EVOLUTION",
        name: "Evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(12),
        traits: &[
            TypeTrait::CHRONICLE,
            TypeTrait::LIBERATOR,
            TypeTrait::CS,
            TypeTrait::COMPOSITE,
            TypeTrait::DARK_MASTERS,
            TypeTrait::XROS_HEART,
        ],
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LEVEL4: CardDef = CardDef {
        number: "T537-MIDDLE-LEVEL4",
        name: "アイギオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[
            TypeTrait::BEASTKIN,
            TypeTrait::TS,
            TypeTrait::COMPOSITE,
            TypeTrait::CS,
        ],
        ..CardDef::EMPTY
    };
    static QUALIFYING_OPTION: CardDef = CardDef {
        number: "T537-MIDDLE-OPTION",
        name: "Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        traits: &[TypeTrait::PLUG_IN],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static MATERIAL: CardDef = CardDef {
        number: "T537-MIDDLE-MATERIAL",
        name: "Material",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        traits: &[TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static LINK: CardDef = CardDef {
        number: "T537-MIDDLE-LINK",
        name: "Link",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Social,
        play_cost: CardNumber::new(3),
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        traits: &[TypeTrait::NAVI],
        link: Some(LinkReq {
            cost: 1,
            ..LinkReq::EMPTY
        }),
        ..CardDef::EMPTY
    };
    static RETURN_DRIVER: CardDef = CardDef {
        number: "T537-MIDDLE-RETURN-DRIVER",
        name: "Return Driver",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToDeckBottom {
                            iid: ctx.game.test_reference(1),
                            top: false,
                        },
                        crate::OpData::DeDigivolve {
                            iid: ctx.game.test_reference(1),
                            max: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn extended() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &EVOLUTION,
            &LEVEL4,
            &QUALIFYING_OPTION,
            &MATERIAL,
            &LINK,
            &RETURN_DRIVER,
        ]);
        Registry::new(cards)
    }
    fn attack<'r>(e: &mut Engine<'r>, r: &'r Registry, attacker: u32, decline: bool) {
        input(
            e,
            r,
            Ok(Action::Attack {
                attacker,
                target: crate::AttackTarget::Player,
            }),
        );
        finish(e, r, decline);
    }
    #[test]
    fn actual_security_check_plays_this_tamer_without_cost() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].hand.clear();
        g.players[0].battle.clear();
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 10, true);
        assert_eq!(top_count(&e, 0, CARD.number), 1);
        assert_eq!(e.game().memory, -10);
    }
    #[test]
    fn q6119_payment_is_allowed_with_eight_remaining_hand_cards() {
        let (mut g, r) = setup(0);
        g.players[0].hand = vec![CARD.number.into(); 1];
        g.players[0].hand.extend(vec![MATCH.number.into(); 9]);
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, false);
        assert_eq!(owned(&e, 0).hand.len(), 8);
        let t = owned(&e, 0)
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
            .unwrap();
        assert!(t.stack().iter().any(|c| c == MATCH.number));
        assert_eq!(owned(&e, 0).deck.len(), 20);
    }
    #[test]
    fn main_plays_a_selected_card_under_another_tamer_at_minus_one() {
        let (mut g, _) = setup(0);
        let r = extended();
        g.players[0].hand.clear();
        g.players[0]
            .battle
            .push(Instance::new(4, vec![CARD.number.into()]));
        g.players[0].battle.push(Instance::new(
            5,
            vec![EVOLUTION.number.into(), TAMER.number.into()],
        ));
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
        finish(&mut e, &r, false);
        assert!(
            owned(&e, 0)
                .battle
                .iter()
                .find(|i| i.iid == 4)
                .unwrap()
                .suspended
        );
        assert_eq!(top_count(&e, 0, EVOLUTION.number), 1);
        assert_eq!(e.game().memory, -1);
        assert_eq!(
            owned(&e, 0)
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .unwrap()
                .stack()
                .len(),
            1
        );
    }

    #[test]
    fn actual_turn_handover_reaches_main_and_stores_before_the_seven_card_draw_check() {
        for seat in 0..2 {
            for (resource, zone, accept, initial_hand) in [
                (MATCH.number, CardZone::Hand, true, 7),
                (MATCH.number, CardZone::Hand, true, 8),
                (MATCH.number, CardZone::Trash, true, 6),
                (MATCH.number, CardZone::Hand, false, 1),
                (ENEMY.number, CardZone::Hand, true, 1),
            ] {
                let (mut g, r) = setup(seat);
                g.turn = 1 - seat;
                g.memory = if seat == 0 { -2 } else { 2 };
                g.manual_breeding_skip = true;
                g.players[seat].battle = vec![Instance::new(4, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(5, vec![CARD.number.into()])];
                g.players[1 - seat].hand = vec![ENEMY.number.into()];
                g.players[seat].deck = vec![ENEMY.number.into(); 20];
                g.players[seat].hand = vec![ENEMY.number.into(); initial_hand];
                g.players[seat].trash.clear();
                if zone == CardZone::Hand {
                    g.players[seat].hand[0] = resource.into();
                } else {
                    g.players[seat].trash.push(resource.into());
                }
                let mut e = Engine::new(g, &r);
                assert_eq!(
                    input(
                        &mut e,
                        &r,
                        Ok(Action::PlayFromHand {
                            player: 1 - seat,
                            idx: 0,
                        })
                    ),
                    StepResult::AwaitDecision
                );
                assert_eq!(e.committed().turn, seat);
                assert_eq!(e.committed().phase, Phase::Unsuspend);
                assert_eq!(e.game().phase, Phase::Breeding);
                assert_eq!(owned(&e, seat).deck.len(), 19);
                assert_eq!(owned(&e, seat).hand.len(), initial_hand + 1);
                assert_eq!(owned(&e, seat).battle[0].stack().len(), 1);
                assert!(
                    matches!(e.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseMode { labels, .. }
                    if labels.iter().map(|label| label.en.as_ref()).collect::<Vec<_>>() == vec!["nothing"])
                );
                assert!(!matches!(
                    answer(&mut e, &r, Answer::Number(0)),
                    StepResult::Failed(_)
                ));
                finish(&mut e, &r, !accept);
                assert!(e.decision().is_none());
                let paid = accept && resource == MATCH.number;
                let after_payment = initial_hand + 1 - usize::from(paid && zone == CardZone::Hand);
                let drew = paid && after_payment <= 7;
                assert_eq!(e.game().turn, seat);
                assert_eq!(e.game().turn_count, 4);
                assert_eq!(e.game().phase, Phase::Main);
                assert_eq!(e.game().memory, if seat == 0 { 1 } else { -1 });
                assert_eq!(owned(&e, seat).deck.len(), 19 - usize::from(drew));
                assert_eq!(
                    owned(&e, seat).hand.len(),
                    after_payment + usize::from(drew)
                );
                assert_eq!(
                    owned(&e, seat).battle[0].stack().len(),
                    1 + usize::from(paid)
                );
                if paid {
                    assert_eq!(
                        owned(&e, seat).battle[0]
                            .stack()
                            .first()
                            .map(String::as_str),
                        Some(MATCH.number)
                    );
                    assert!(
                        !owned(&e, seat)
                            .hand
                            .iter()
                            .chain(owned(&e, seat).trash.iter())
                            .any(|c| c == MATCH.number)
                    );
                }
                assert_eq!(
                    owned(&e, 1 - seat)
                        .battle
                        .iter()
                        .find(|i| i.iid == 5)
                        .unwrap()
                        .stack()
                        .len(),
                    1
                );
                assert_eq!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event,
                    ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(crate::EffectTiming::StartOfYourMain), .. }
                    if *owner == seat && effect.card == CARD.number && effect.id == "main-1")), paid);
                assert!(
                    !e.completed_steps()
                        .iter()
                        .flat_map(|s| s.events.iter())
                        .any(|event| matches!(event,
                    ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. }
                    if *owner == 1 - seat && effect.card == CARD.number && effect.id == "main-1"))
                );
            }
        }
    }
}
