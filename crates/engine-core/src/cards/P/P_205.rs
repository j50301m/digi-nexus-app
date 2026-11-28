//! P-205 狂気の合成魔獣 — option; colors purple; play/use cost 3.
//! Level None; DP None; None; None; traits DM.
//! Normal digivolution: [].
//! effect (en): While you have a Digimon or Tamer with the [DM] trait on the field, you can ignore this card's color requirements.[Main] ＜Draw 2＞ and trash 2 cards in your hand. Then, place this card in the battle area.[Main] ＜Delay＞・By deleting 1 of your play cost 7 or lower Digimon, you may play 1 Digimon card with [Kimeramon] or [Millenniummon] in its name from your trash with the play cost reduced by 3.
//! inherited_effect (en): none
//! security_effect (en): [Security] ＜Draw 2＞ and trash 2 cards in your hand. Then, place this card in the battle area.
//! effect (ja): エリアに特徴に「DM」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。【メイン】≪2ドロー≫し、自分の手札2枚を破棄する。その後、このカードをバトルエリアに置く。【メイン】≪ディレイ≫・登場コスト7以下の自分のデジモン1体を消滅させることで、自分のトラッシュから、名称に「キメラモン」/「ミレニアモン」を含むデジモンカード1枚を支払う登場コスト-3で登場できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】≪2ドロー≫し、自分の手札2枚を破棄する。その後、このカードをバトルエリアに置く。
//! effect (zh-Hant): 在區域存在我方擁有「DM」特徵的數碼寶貝/馴獸師時，這張卡片可無視顏色條件。【主要】《2抽》、廢除我方手牌2張。之後，將這張卡片放置在戰鬥區。【主要】《延遲》・消滅我方1隻登場消耗值7以下的數碼寶貝，從我方廢卡區中，1張名稱包含「基米拉獸」/「千年獸」的數碼寶貝卡耗費登場消耗值-3即可登場。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】《2抽》、廢除我方手牌2張。之後，將這張卡片放置在戰鬥區。
//! effect (zh-Hans): 我方区域中存在拥有“DM”特征的数码宝贝/驯兽师期间，此卡牌可以无视颜色条件。
//! effect (zh-Hans): 【主要】《抽2张卡》，并丢弃我方的2张手牌。此后，将此卡牌置于战斗区。
//! effect (zh-Hans): 【主要】《延迟》
//! effect (zh-Hans): ·可消灭我方1只登场费用不高于7的数码宝贝，并可以从我方的废弃区中，以需支付的登场费用-3登场1张名称中包含“奇美拉兽”/“千年兽”的数码宝贝卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】《抽2张卡》，并丢弃我方的2张手牌。此后，将此卡牌置于战斗区。
//! Q5200: いいえ、できません。 発揮待ちの効果を持つカードが、発揮させるより前にその場所から離れた場合、発揮させることはできません。
//! Q5397: はい、可能です。

use crate::card_query::catalog::p_205 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_205::*;

fn waiver(ctx: &PersistentCtx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        (d.is_digimon() || d.is_tamer()) && d.matches_trait(&query::DM)
    })
}
fn main(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _| {
            let count = ctx.game.hand_len(ctx.controller).min(2) as u8;
            let indices =
                ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), count, count, &COST)?;
            Ok(Outcome::Sequence(vec![
                Op::TrashFromHand {
                    player: ctx.controller,
                    indices,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}
fn play(ctx: &Ctx) -> RunResult {
    let cards: Vec<_> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.is_digimon_card() && (query::KIMERA.matches(&d) || query::MILLENNIUM.matches(&d))
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let Some(index) = ctx
        .pick_from_cards_prompt(cards.iter().map(|(_, c)| c.clone()).collect(), 0, 1, &PLAY)?
        .first()
        .and_then(|i| cards.get(*i))
        .map(|(i, _)| *i)
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: ctx.controller,
        zone: Zone::Trash,
        index,
        payment: Payment::PrintedCost { discount: 3 },
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon().max_play_cost(7)),
        read: None,
        prompt: &TARGET,
    }),
    benefit: &EffectStage::Process(|ctx, _| play(ctx)),
});
static DELAY_STAGE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::Delay,
    offer: CostOffer::Optional(&DELAY),
    payment: CostPlan::One(CostPart::TrashSelfOption),
    benefit: &PAY,
});

pub static CARD: CardDef = CardDef {
    number: "P-205",
    name: "狂気の合成魔獣",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::DM],
    color_waiver: Some(waiver),
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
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
            heading: None,
            text: PromptText::new(
                "While you have a Digimon or Tamer with the [DM] trait on the field, you can ignore this card's color requirements.[Main] ＜Draw 2＞ and trash 2 cards in your hand. Then, place this card in the battle area.",
                "エリアに特徴に「DM」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。【メイン】≪2ドロー≫し、自分の手札2枚を破棄する。その後、このカードをバトルエリアに置く。",
                "在區域存在我方擁有「DM」特徵的數碼寶貝/馴獸師時，這張卡片可無視顏色條件。【主要】《2抽》、廢除我方手牌2張。之後，將這張卡片放置在戰鬥區。",
                "我方区域中存在拥有“DM”特征的数码宝贝/驯兽师期间，此卡牌可以无视颜色条件。\n【主要】《抽2张卡》，并丢弃我方的2张手牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・By deleting 1 of your play cost 7 or lower Digimon, you may play 1 Digimon card with [Kimeramon] or [Millenniummon] in its name from your trash with the play cost reduced by 3.",
                "【メイン】≪ディレイ≫・登場コスト7以下の自分のデジモン1体を消滅させることで、自分のトラッシュから、名称に「キメラモン」/「ミレニアモン」を含むデジモンカード1枚を支払う登場コスト-3で登場できる。",
                "【主要】《延遲》・消滅我方1隻登場消耗值7以下的數碼寶貝，從我方廢卡區中，1張名稱包含「基米拉獸」/「千年獸」的數碼寶貝卡耗費登場消耗值-3即可登場。",
                "【主要】《延迟》\n·可消灭我方1只登场费用不高于7的数码宝贝，并可以从我方的废弃区中，以需支付的登场费用-3登场1张名称中包含“奇美拉兽”/“千年兽”的数码宝贝卡牌。",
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
                "[Security] ＜Draw 2＞ and trash 2 cards in your hand. Then, place this card in the battle area.",
                "【セキュリティ】≪2ドロー≫し、自分の手札2枚を破棄する。その後、このカードをバトルエリアに置く。",
                "【安全區】《2抽》、廢除我方手牌2張。之後，將這張卡片放置在戰鬥區。",
                "【安防】《抽2张卡》，并丢弃我方的2张手牌。此后，将此卡牌置于战斗区。",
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
    #[test]
    fn delay_deletes_actual_fee_before_playing_from_the_new_trash() {
        let (mut g, _) = setup(0);
        let r = extended();
        g.players[0].hand.clear();
        g.players[0]
            .battle
            .push(Instance::new(4, vec![CARD.number.into()]).with_effect_placement());
        g.players[0].trash = vec!["BT18-015".into()];
        let mut e = Engine::new(g, &r);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
        finish(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, CARD.number), 0);
        assert!(!owned(&e, 0).battle.iter().any(|i| i.iid == 1));
        assert_eq!(top_count(&e, 0, "BT18-015"), 1);
        assert_eq!(e.game().memory, 5);
    }
    #[test]
    fn dm_color_waiver_admits_breeding_but_not_an_unrelated_card() {
        for dm in [false, true] {
            let (mut g, r) = setup(0);
            g.players[0].battle.clear();
            g.players[0].breeding = vec![Instance::new(
                1,
                vec![if dm { SOURCE.number } else { ENEMY.number }.into()],
            )];
            let offered = crate::legal_actions(&g, &r).unwrap();
            assert_eq!(
                offered.contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                dm
            );
        }
    }

    #[test]
    fn security_check_draws_and_trashes_two_before_placing_the_checked_option() {
        for seat in 0..2 {
            let (mut g, r) = setup(seat);
            g.turn = 1 - seat;
            g.memory = if seat == 0 { -10 } else { 10 };
            g.players[seat].battle.clear();
            g.players[seat].hand = vec![TAMER.number.into()];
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
            assert_eq!(owned(&e, seat).hand.len(), 1);
            assert_eq!(owned(&e, seat).trash.len(), 2);
            assert!(owned(&e, seat).security.is_empty());
            assert_eq!(top_count(&e, seat, CARD.number), 1);
            assert!(!owned(&e, seat).trash.iter().any(|c| c == CARD.number));
            assert_eq!(e.game().memory, memory);
            let events: Vec<_> = e
                .completed_steps()
                .iter()
                .flat_map(|s| s.events.iter())
                .collect();
            assert!(events.iter().any(|event| matches!(event, crate::ClientEvent::SecurityChecked { player, revealed, .. } if *player == seat && revealed.card.as_deref() == Some(CARD.number))));
            assert!(events.iter().any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(EffectTiming::Security), .. } if *owner == seat && effect.card == CARD.number && effect.id == "security-1")));
        }
    }
}
