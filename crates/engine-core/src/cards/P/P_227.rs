//! P-227 ユニークエンブレム：太古の衝撃 — option; colors red; play/use cost 2.
//! Level None; DP None; None; None; traits リベレイター.
//! Normal digivolution: [].
//! effect (en): [Main] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait and 1 [LIBERATOR] trait card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.[Your Turn] When any of your [Ryutaro Williams]es are played, ＜Delay＞.・1 of your Digimon may digivolve into a level 6 or lower [LIBERATOR] trait card in the hand with the digivolution cost reduced by 3.
//! inherited_effect (en): none
//! security_effect (en): [Security] Activate this card's [Main] effects.
//! effect (ja): 【メイン】自分のデッキの上から3枚オープンする。その中の名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つデジモンカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。【自分のターン】自分の「リュウタロー・ウィリアムズ」が登場したとき、≪ディレイ≫。・自分のデジモン1体を手札の特徴に「リベレイター」を持つLv.6以下のカードに支払う進化コスト-3で進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードの【メイン】効果を発揮する。
//! effect (zh-Hant): 【主要】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的數碼寶貝卡和1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。【我方回合】我方的「龍太郎・威廉士」登場時，《延遲》。・我方1隻數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「界放者」特徵Lv.6以下的卡片。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】發揮這張卡片的【主要】效果。
//! effect (zh-Hans): 【主要】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的数码宝贝卡牌和1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。
//! effect (zh-Hans): 【我方的回合】当我方的“龙太郎·威廉姆斯”登场时，《延迟》。
//! effect (zh-Hans): ·可以将我方1只数码宝贝以需支付的进化费用-3进化成手牌中拥有“界放者”特征且等级不高于Lv.6的卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】发动此卡牌的【主要】效果。

use crate::card_query::catalog::p_227 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_227::*;

fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let first = revealed
                .iter()
                .filter(|r| {
                    r.is_digimon_card()
                        && (r.matches_name(&query::TYRANNO)
                            || r.matches_trait(&query::REPTILE)
                            || r.matches_trait(&query::DINO))
                })
                .map(|r| r.offset)
                .collect::<Vec<_>>();
            let second = revealed
                .iter()
                .filter(|r| r.matches_trait(&query::LIBERATOR))
                .map(|r| r.offset)
                .collect::<Vec<_>>();
            let selected = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: REVEAL.clone(),
                        groups: vec![RevealGroup::selection(
                            &DIGIMON_GROUP,
                            joint_first_role_cands(&first, &second),
                            (1, 1),
                        )],
                    },
                    RevealRoleSpec {
                        label: REVEAL.clone(),
                        groups: vec![RevealGroup::selection(&LIBERATOR_GROUP, second, (1, 1))],
                    },
                ],
                &REVEAL,
            )?;
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(selected.into_iter().flatten().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}
fn evolve_cards(ctx: &Ctx, target: &Iid) -> Vec<usize> {
    let payment = Payment::PrintedCost { discount: 3 };
    ctx.effect_digivolve_candidates(
        target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::p_227::RESPECT.mode(),
        LineScope::StandardActionRoutes,
        None,
        &|d| d.is_digimon_card() && d.printed_level().at_most(6) && query::EVOLUTION.matches(&d),
    )
    .into_iter()
    .filter(|i| ctx.printed_hand_digivolution_payment_allows(target, *i, &payment))
    .collect()
}
fn evolve(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| !evolve_cards(ctx, i).is_empty())
        .collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 0, 1, &TARGET)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let indices = evolve_cards(ctx, &target);
    let cards = indices
        .iter()
        .filter_map(|i| ctx.game.own_hand().get(*i).cloned())
        .collect();
    let Some(hand_index) = ctx
        .pick_from_cards_prompt(cards, 1, 1, &EVOLVE)?
        .first()
        .and_then(|i| indices.get(*i))
        .copied()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target,
        hand_index,
        payment: Payment::PrintedCost { discount: 3 },
        requirements: crate::effect_evolution::catalog::p_227::RESPECT.mode(),
        lines: LineScope::StandardActionRoutes,
        line_cost_cap: None,
    }]))
}
fn played(ctx: &Ctx) -> bool {
    ctx.event.plays().iter().any(|p| {
        p.player == ctx.controller
            && p.is_tamer
            && p.facts
                .as_ref()
                .is_some_and(|f| f.matches_name(&query::RYUTARO))
    })
}
static EVOLVE_STAGE: EffectStage = EffectStage::Process(|ctx, _| evolve(ctx));
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EVOLVE_STAGE,
});

pub static CARD: CardDef = CardDef {
    number: "P-227",
    name: "ユニークエンブレム：太古の衝撃",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    traits: &[TypeTrait::LIBERATOR],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::staged(
            When::WhenTamerPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(played)),
                stages: &DELAY_STAGE,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Tyrannomon] in its name or the [Reptile] or [Dinosaur] trait and 1 [LIBERATOR] trait card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から3枚オープンする。その中の名称に「ティラノモン」を含むか特徴に「爬虫類型」/「恐竜型」を持つデジモンカード1枚と特徴に「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「巨龍獸」或擁有「爬蟲類型」/「恐龍型」特徵的數碼寶貝卡和1張擁有「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。之後，將這張卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“巨龙兽”或拥有“爬虫类型”/“恐龙型”特征的数码宝贝卡牌和1张拥有“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your [Ryutaro Williams]es are played, ＜Delay＞.・1 of your Digimon may digivolve into a level 6 or lower [LIBERATOR] trait card in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】自分の「リュウタロー・ウィリアムズ」が登場したとき、≪ディレイ≫。・自分のデジモン1体を手札の特徴に「リベレイター」を持つLv.6以下のカードに支払う進化コスト-3で進化できる。",
                "【我方回合】我方的「龍太郎・威廉士」登場時，《延遲》。・我方1隻數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「界放者」特徵Lv.6以下的卡片。",
                "【我方的回合】当我方的“龙太郎·威廉姆斯”登场时，《延迟》。\n·可以将我方1只数码宝贝以需支付的进化费用-3进化成手牌中拥有“界放者”特征且等级不高于Lv.6的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(owned(&e, seat).hand.len(), 3);
        }
    }

    #[test]
    fn overlapping_real_reveal_cards_fill_both_roles_when_possible_at_both_seats() {
        for seat in [0, 1] {
            for only_shared in [false, true] {
                let (mut g, r) = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].deck = vec![OTHER.number.into(); 18];
                if !only_shared {
                    g.players[seat].deck.push("P-202".into());
                }
                g.players[seat].deck.push("P-189".into());
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::UseOption {
                        player: seat,
                        hand_idx: 0,
                    }),
                );
                assert_eq!(step, StepResult::AwaitDecision);
                let decision = e.decision().expect("real combined reveal");
                assert_eq!(decision.chooser, seat);
                let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind else {
                    panic!("real combined reveal roles");
                };
                assert_eq!(roles.len(), 2);
                assert_eq!(roles[0].groups[0].eligible, vec![usize::from(!only_shared)]);
                assert_eq!(roles[1].groups[0].eligible, vec![0]);
                let selected = if only_shared {
                    vec![vec![0], vec![]]
                } else {
                    vec![vec![1], vec![0]]
                };
                answer(&mut e, &r, Answer::RoleIndices(selected));
                finish(&mut e, &r, false);
                let hand = &e.committed().players[seat].hand;
                assert_eq!(hand.len(), if only_shared { 1 } else { 2 });
                assert_eq!(
                    hand.iter().filter(|card| card.as_str() == "P-189").count(),
                    1
                );
                assert_eq!(
                    hand.iter().filter(|card| card.as_str() == "P-202").count(),
                    usize::from(!only_shared)
                );
                assert_eq!(top_count(&e, seat, CARD.number), 1);
            }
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
    fn unrelated_tamer_play_does_not_trigger_delay() {
        let (mut g, r) = setup(0);
        g.players[0].hand = vec![TAMER.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(4, vec![CARD.number.into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        finish(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, CARD.number), 1);
        assert!(!owned(&e, 0).trash.iter().any(|c| c == CARD.number));
    }

    #[test]
    fn ryutaro_play_pays_delay_then_evolves_at_minus_three() {
        static RYUTARO: CardDef = CardDef {
            number: "T537-MIDDLE-RYUTARO",
            name: "リュウタロー・ウィリアムズ",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE, &MATCH, &ENEMY, &OTHER, &TAMER, &DRIVER, &EVOLUTION, &RYUTARO,
        ]);
        let r = Registry::new(cards);
        g.players[0].hand = vec![RYUTARO.number.into(), EVOLUTION.number.into()];
        g.players[0]
            .battle
            .push(Instance::new(4, vec![CARD.number.into()]).with_effect_placement());
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        finish(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, EVOLUTION.number), 1);
        assert_eq!(top_count(&e, 0, CARD.number), 0);
        assert_eq!(e.game().memory, 6);
    }
    #[test]
    fn security_runs_reveal_and_places_this_option() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.clear();
        g.players[0].hand.clear();
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 10, false);
        assert_eq!(top_count(&e, 0, CARD.number), 1);
        assert_eq!(owned(&e, 0).hand.len(), 2);
    }
}
