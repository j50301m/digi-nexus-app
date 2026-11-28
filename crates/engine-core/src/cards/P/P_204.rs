//! P-204 封印されし騎士の解放！ — option; colors black; play/use cost 3.
//! Level None; DP None; None; None; traits X抗体/クロニクル.
//! Normal digivolution: [].
//! effect (en): [Main] By trashing 1 card with the [X Antibody] or [Chronicle] trait from your hand, ＜Draw 2＞. Then, place this card in the battle area.[All Turns] When Digimon attack players, ＜Delay＞.・1 of your [Grademon] or Digimon with the [Chronicle] trait may digivolve into [Alphamon] or a level 6 or lower Digimon card with the [Chronicle] trait in the hand without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] Activate this card's [Main] effects.
//! effect (ja): 【メイン】自分の手札から、特徴に「X抗体」/「クロニクル」を持つカード1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。【お互いのターン】デジモンがプレイヤーにアタックしたとき、≪ディレイ≫。・自分の「グレイドモン」1体か特徴に「クロニクル」を持つ自分のデジモン1体を手札の「アルファモン」か特徴に「クロニクル」を持つLv.6以下のデジモンカードにコストを支払わずに進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】このカードの【メイン】効果を発揮する。
//! effect (zh-Hant): 【主要】從我方手牌中，廢除1張擁有「X抗體」/「編年史」特徵的卡片，《2抽》。之後，將這張卡片放置在戰鬥區。【雙方回合】數碼寶貝攻擊玩家時，《延遲》。・我方1隻「等級獸」或我方1隻擁有「編年史」特徵的數碼寶貝不需耗費消耗值即可進化成手牌中的「阿爾法獸」或擁有「編年史」特徵Lv.6以下的數碼寶貝卡。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】【安全區】發揮這張卡片的【主要】效果。
//! effect (zh-Hans): 【主要】可从我方的手牌中，丢弃1张拥有“X抗体”/“Chronicle”特征的卡牌，并《抽2张卡》。此后，将此卡牌置于战斗区。
//! effect (zh-Hans): 【双方的回合】当数码宝贝攻击玩家时，《延迟》。
//! effect (zh-Hans): ·可以不支付费用将我方1只“等级兽”或我方1只拥有“Chronicle”特征的数码宝贝进化成手牌中的“阿尔法兽”或拥有“Chronicle”特征且等级不高于Lv.6的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】发动此卡牌的【主要】效果。
//! Q5199: いいえ、できません。 このカードの【メイン】効果の場合、自分の手札から、特徴に「X抗体」/「クロニクル」を持つカード1枚を破棄しなければ、「その後」以降の効果でこのカードをバトルエリアに置くことはできません。

use crate::card_query::catalog::p_204 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_204::*;

static MAIN: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| query::X.matches(&d) || query::CHRONICLE.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 2,
            },
            Op::PlaceThisOptionInBattle,
        ]))
    }),
});
fn evolve_cards(ctx: &Ctx, target: &Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        target,
        CardZone::Hand,
        &crate::effect_evolution::catalog::p_204::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| {
            d.is_digimon_card()
                && (query::ALPHA.matches(&d)
                    || (query::SOURCE_CHRONICLE.matches(&d) && d.printed_level().at_most(6)))
        },
    )
}
fn evolve(ctx: &Ctx) -> RunResult {
    let targets = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i)
                .is_some_and(|d| query::GRADE.matches(&d) || query::SOURCE_CHRONICLE.matches(&d))
        })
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
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::p_204::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}
static EVOLVE_STAGE: EffectStage = EffectStage::Process(|ctx, _| evolve(ctx));
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &EVOLVE_STAGE,
});

pub static CARD: CardDef = CardDef {
    number: "P-204",
    name: "封印されし騎士の解放！",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::X_ANTIBODY, TypeTrait::CHRONICLE],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN,
        }),
        Effect::staged(
            When::WhenAnyDigimonAttacks,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    matches!(
                        ctx.event,
                        Event::Attacking {
                            target: AttackTarget::Player,
                            ..
                        }
                    )
                })),
                stages: &DELAY_STAGE,
            },
        ),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN,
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
                "[Main] By trashing 1 card with the [X Antibody] or [Chronicle] trait from your hand, ＜Draw 2＞. Then, place this card in the battle area.",
                "【メイン】自分の手札から、特徴に「X抗体」/「クロニクル」を持つカード1枚を破棄することで、≪2ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌中，廢除1張擁有「X抗體」/「編年史」特徵的卡片，《2抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】可从我方的手牌中，丢弃1张拥有“X抗体”/“Chronicle”特征的卡牌，并《抽2张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When Digimon attack players, ＜Delay＞.・1 of your [Grademon] or Digimon with the [Chronicle] trait may digivolve into [Alphamon] or a level 6 or lower Digimon card with the [Chronicle] trait in the hand without paying the cost.",
                "【お互いのターン】デジモンがプレイヤーにアタックしたとき、≪ディレイ≫。・自分の「グレイドモン」1体か特徴に「クロニクル」を持つ自分のデジモン1体を手札の「アルファモン」か特徴に「クロニクル」を持つLv.6以下のデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】數碼寶貝攻擊玩家時，《延遲》。・我方1隻「等級獸」或我方1隻擁有「編年史」特徵的數碼寶貝不需耗費消耗值即可進化成手牌中的「阿爾法獸」或擁有「編年史」特徵Lv.6以下的數碼寶貝卡。",
                "【双方的回合】当数码宝贝攻击玩家时，《延迟》。\n·可以不支付费用将我方1只“等级兽”或我方1只拥有“Chronicle”特征的数码宝贝进化成手牌中的“阿尔法兽”或拥有“Chronicle”特征且等级不高于Lv.6的数码宝贝卡牌。",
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
                "【安全區】【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】【安全區】發揮這張卡片的【主要】效果。",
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
            assert_eq!(owned(&e, seat).hand.len(), 2);
            assert!(owned(&e, seat).trash.iter().any(|c| c == MATCH.number));
        }
    }
    #[test]
    fn declining_the_optional_fee_or_play_preserves_cards_at_both_seats() {
        for seat in 0..2 {
            let (g, r) = setup(seat);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 0);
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
    fn either_players_attack_can_pay_delay_and_respect_evolution_requirements() {
        for attacker_owner in 0..2 {
            let (mut g, _) = setup(0);
            let r = extended();
            g.turn = attacker_owner;
            g.memory = if attacker_owner == 0 { 10 } else { -10 };
            g.players[0].hand = vec![EVOLUTION.number.into()];
            g.players[0]
                .battle
                .push(Instance::new(4, vec![CARD.number.into()]).with_effect_placement());
            g.players[attacker_owner]
                .battle
                .iter_mut()
                .for_each(|i| i.played_this_turn = false);
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, if attacker_owner == 0 { 2 } else { 10 }, false);
            assert_eq!(top_count(&e, 0, EVOLUTION.number), 1);
            assert_eq!(top_count(&e, 0, CARD.number), 0);
        }
    }
    #[test]
    fn q5199_security_unpayable_hand_fee_does_not_place_option() {
        let (mut g, r) = setup(0);
        g.turn = 1;
        g.memory = -10;
        g.players[0].hand.clear();
        g.players[0].battle.clear();
        g.players[0].security = vec![SecCard::down(CARD.number.into())];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 10, false);
        assert_eq!(top_count(&e, 0, CARD.number), 0);
        assert!(owned(&e, 0).hand.is_empty());
    }

    #[test]
    fn security_pays_a_qualifying_hand_card_before_draw_two_and_placement() {
        for seat in 0..2 {
            let (mut g, r) = setup(seat);
            g.turn = 1 - seat;
            g.memory = if seat == 0 { -10 } else { 10 };
            g.players[seat].battle.clear();
            g.players[seat].hand = vec![MATCH.number.into(), TAMER.number.into()];
            g.players[seat].trash.clear();
            g.players[seat].security = vec![SecCard::down(CARD.number.into())];
            let memory = g.memory;
            let mut e = Engine::new(g, &r);
            let action = crate::legal_actions(e.game(), &r)
                .unwrap()
                .into_iter()
                .find(|a| {
                    matches!(
                        a,
                        Action::Attack {
                            attacker: 10,
                            target: crate::AttackTarget::Player
                        }
                    )
                })
                .unwrap();
            input(&mut e, &r, Ok(action));
            finish(&mut e, &r, false);
            assert_eq!(owned(&e, seat).deck.len(), 18);
            assert_eq!(owned(&e, seat).hand.len(), 3);
            assert_eq!(owned(&e, seat).trash.len(), 1);
            assert_eq!(owned(&e, seat).trash[0], MATCH.number);
            assert!(owned(&e, seat).security.is_empty());
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert_eq!(e.game().memory, memory);
            assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(EffectTiming::Security), .. } if *owner == seat && effect.card == CARD.number && effect.id == "security-1")));
        }
    }
}
