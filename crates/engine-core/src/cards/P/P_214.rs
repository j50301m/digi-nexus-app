//! P-214 ベタモンX抗体 — digimon; colors blue; play/use cost 4.
//! Level 3; DP 3000; Rookie; Virus; traits 水棲型/X抗体.
//! Normal digivolution: [{"colors": ["blue"], "cost": 0, "level": 2}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Betamon]/[ModokiBetamon]: Cost 0
//! effect (en): ＜Decode ([Betamon]/[ModokiBetamon])＞[On Play] [When Digivolving] By placing this Digimon as the bottom digivolution card of any of your other Digimon with [Seadramon] in their texts, return 1 of your opponent's Digimon with as high or lower a level as 1 of your Digimon with [Seadramon] in its text to the bottom of the deck.
//! inherited_effect (en): [All Turns] When this Digimon with [Seadramon] in its text would leave the battle area by your opponent's effects, by trashing 2 same-level cards in its digivolution cards, it doesn't leave.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ベタモン」/「モドキベタモン」:コスト0
//! effect (ja): ≪デコード《「ベタモン」/「モドキベタモン」》≫【登場時】【進化時】このデジモンを「シードラモン」の記述がある他の自分のデジモンの進化元の下に置くことで、「シードラモン」の記述がある自分のデジモン1体のLv.以下の相手のデジモン1体をデッキの下に戻す。
//! inherited_effect (ja): 【お互いのターン】「シードラモン」の記述があるこのデジモンが相手の効果でバトルエリアを離れるとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、離れない。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「比特獸」/「擬比特獸」:消耗值0《解碼《「比特獸」/「擬比特獸」》》【登場時】【進化時】將此數碼寶貝放置在我方其他有記載「海龍獸」的數碼寶貝的進化元下面，將對方1隻Lv.低於等於我方1隻有記載「海龍獸」數碼寶貝的數碼寶貝放回卡組下面。
//! inherited_effect (zh-Hant): 【雙方回合】有記載「海龍獸」的此數碼寶貝因對方的效果即將離開戰鬥區時，從此數碼寶貝的進化元中，廢除相同Lv.的卡片2張，即不會離開。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“贝塔兽”/“拟贝塔兽”：费用0
//! effect (zh-Hans): ≪解码《“贝塔兽”/“拟贝塔兽”》≫
//! effect (zh-Hans): 【登场时】【进化时】可将此数码宝贝置于我方其它记述有“海龙兽”的数码宝贝进化源最下方，并将对方1只Lv.数值不高于我方1只记述有“海龙兽”的数码宝贝Lv.数值的数码宝贝放回到其卡组最下方。
//! inherited_effect (zh-Hans): 【双方的回合】当记述有“海龙兽”的此数码宝贝因对方效果将要离开战斗区时，可从此数码宝贝的进化源中，丢弃2张Lv.数值相同的卡牌，并使此数码宝贝不会离开。
//! security_effect (zh-Hans): none
//! Q5960: 指定の単語かアイコンが「名称・特徴・効果・進化元効果・〈ルール〉・進化条件・ジョグレス・デジクロス条件・バースト進化・アプ合体・リンク・アセンブリ条件」に含まれているカードを指します。 例えば、「ナイトモン」の記述があるカードの場合、名称が「ダークナイトモン」のカードや、効果に「ナイトモン」と書かれているカードを指します。
//! Q5961: はい、可能です。

use crate::card_query::catalog::p_214 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_214::*;

static DEC: DecodeSpec = DecodeSpec {
    is: Some(|d| query::BETAMON.matches(&d) || query::MODOKI.matches(&d)),
    ..DecodeSpec::EMPTY
};
fn sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| query::SEADRAMON.matches(&d))
        })
        .collect()
}
static PLACE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
        accept: |d| query::SEADRAMON.matches(d),
        prompt: &HOST,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(host) = ctx
            .pick_from_iids_prompt(sources(ctx), 1, 1, &LEVEL_HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let cap = ctx.level(&host);
        let targets = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|i| ctx.level(i).at_most(cap))
            .collect();
        Ok(ctx
            .pick_from_iids_prompt(targets, 1, 1, &TARGET)?
            .first()
            .cloned()
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }])
            }))
    }),
});
static KEEP: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        matches!(&ctx.event,Event::WouldLeave{iid,by_player:Some(p),..}if Some(iid)==ctx.self_iid.as_ref()&&*p!=ctx.controller)
            && ctx
                .self_iid
                .as_ref()
                .and_then(|i| top_card_def(ctx.game, ctx.registry, i))
                .is_some_and(|d| query::INHERITED_SEADRAMON.matches(&d))
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP_GATE),
        payment: CostPlan::One(CostPart::TrashSameLevelPair {
            host: CostPlacementHost::This,
            level_prompt: &LEVEL,
            pair_prompt: &COST,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "P-214",
    name: "ベタモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    form: Form::Rookie,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::AQUATIC, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ベタモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("モドキベタモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Decode { spec: &DEC }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &KEEP,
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
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing this Digimon as the bottom digivolution card of any of your other Digimon with [Seadramon] in their texts, return 1 of your opponent's Digimon with as high or lower a level as 1 of your Digimon with [Seadramon] in its text to the bottom of the deck.",
                "【登場時】【進化時】このデジモンを「シードラモン」の記述がある他の自分のデジモンの進化元の下に置くことで、「シードラモン」の記述がある自分のデジモン1体のLv.以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】將此數碼寶貝放置在我方其他有記載「海龍獸」的數碼寶貝的進化元下面，將對方1隻Lv.低於等於我方1隻有記載「海龍獸」數碼寶貝的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】可将此数码宝贝置于我方其它记述有“海龙兽”的数码宝贝进化源最下方，并将对方1只Lv.数值不高于我方1只记述有“海龙兽”的数码宝贝Lv.数值的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Decode ([Betamon]/[ModokiBetamon])＞",
                "≪デコード《「ベタモン」/「モドキベタモン」》≫",
                "《解碼《「比特獸」/「擬比特獸」》》",
                "≪解码《“贝塔兽”/“拟贝塔兽”》≫\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon with [Seadramon] in its text would leave the battle area by your opponent's effects, by trashing 2 same-level cards in its digivolution cards, it doesn't leave.",
                "【お互いのターン】「シードラモン」の記述があるこのデジモンが相手の効果でバトルエリアを離れるとき、このデジモンの進化元から、Lv.の同じカード2枚を破棄することで、離れない。",
                "【雙方回合】有記載「海龍獸」的此數碼寶貝因對方的效果即將離開戰鬥區時，從此數碼寶貝的進化元中，廢除相同Lv.的卡片2張，即不會離開。",
                "【双方的回合】当记述有“海龙兽”的此数码宝贝因对方效果将要离开战斗区时，可从此数码宝贝的进化源中，丢弃2张Lv.数值相同的卡牌，并使此数码宝贝不会离开。",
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
            assert_eq!(top_count(&e, seat, CARD.number), 0);
            assert!(
                owned(&e, seat).battle[0]
                    .stack()
                    .iter()
                    .any(|c| c == CARD.number)
            );
            assert!(
                !e.game().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10)
            );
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
    fn delete_self<'r>(e: &mut Engine<'r>, r: &'r Registry, decline: bool) {
        input(e, r, Ok(Action::ActivateMain { iid: 10 }));
        finish(e, r, decline);
    }
    #[test]
    fn inherited_same_level_pair_is_exact_and_prevents_opponent_leave() {
        for decline in [false, true] {
            let (mut g, _) = setup(0);
            let r = extended();
            g.turn = 1;
            g.memory = -10;
            g.players[0].battle = vec![Instance::new(
                1,
                vec![
                    CARD.number.into(),
                    LEVEL4.number.into(),
                    LEVEL4.number.into(),
                    SOURCE.number.into(),
                ],
            )];
            g.players[1].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
            let mut e = Engine::new(g, &r);
            delete_self(&mut e, &r, decline);
            assert_eq!(owned(&e, 0).battle.len(), usize::from(!decline));
            if !decline {
                assert_eq!(
                    owned(&e, 0).battle[0].stack(),
                    vec![CARD.number.to_owned(), SOURCE.number.to_owned()]
                );
                assert_eq!(
                    owned(&e, 0)
                        .trash
                        .iter()
                        .filter(|c| *c == LEVEL4.number)
                        .count(),
                    2
                );
            }
        }
    }
    #[test]
    fn a_single_matching_level_card_cannot_pay_the_pair() {
        let (mut g, _) = setup(0);
        let r = extended();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![Instance::new(
            1,
            vec![
                CARD.number.into(),
                LEVEL4.number.into(),
                SOURCE.number.into(),
            ],
        )];
        g.players[1].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
        let mut e = Engine::new(g, &r);
        delete_self(&mut e, &r, false);
        assert!(owned(&e, 0).battle.is_empty());
    }

    static NORMAL_SOURCE: CardDef = CardDef {
        number: "T537-MIDDLE-NORMAL-SOURCE",
        name: "Normal Source",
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
        level: CardNumber::new(2),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T537-MIDDLE-WRONG-LEVEL",
        name: "Wrong Level",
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
        level: CardNumber::new(3),
        dp: CardNumber::new(18000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    #[test]
    fn printed_normal_evolution_uses_the_actual_player_action_at_both_seats() {
        for seat in 0..2 {
            let (mut g, _) = setup(seat);
            let mut cards = crate::cards::all_cards();
            cards.extend([
                &SOURCE,
                &MATCH,
                &ENEMY,
                &OTHER,
                &TAMER,
                &DRIVER,
                &NORMAL_SOURCE,
                &WRONG_LEVEL,
            ]);
            let r = Registry::new(cards);
            g.players[seat].battle = vec![Instance::new(1, vec![NORMAL_SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            let a = Action::Digivolve {
                player: seat,
                hand_idx: 0,
                target: 1,
            };
            assert!(crate::legal_actions(&g, &r).unwrap().contains(&a));
            let mut e = Engine::new(g, &r);
            input(&mut e, &r, Ok(a));
            finish(&mut e, &r, true);
            assert_eq!(top_count(&e, seat, CARD.number), 1);
        }
    }
    #[test]
    fn a_wrong_level_without_special_requirements_has_no_evolution_action() {
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &NORMAL_SOURCE,
            &WRONG_LEVEL,
        ]);
        let r = Registry::new(cards);
        g.players[0].battle = vec![Instance::new(1, vec![WRONG_LEVEL.number.into()])];
        g.players[0].hand = vec![CARD.number.into()];
        assert!(
            !crate::legal_actions(&g, &r)
                .unwrap()
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }

    #[test]
    fn both_named_zero_cost_routes_preserve_decode_and_exclude_a_wrong_name() {
        for seat in 0..2 {
            for (source, accepted) in [("BT2-022", true), ("BT11-048", true), ("BT1-029", false)] {
                let (mut g, r) = setup(seat);
                g.players[seat].battle =
                    vec![Instance::new(1, vec![MATCH.number.into(), source.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash.clear();
                g.players[1 - seat].battle = vec![Instance::new(10, vec![DRIVER.number.into()])];
                let action = crate::legal_actions(&g, &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat));
                assert_eq!(action.is_some(), accepted);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, true);
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 10 } else { -10 });
                    input(&mut e, &r, Ok(Action::Pass));
                    finish(&mut e, &r, true);
                    let memory = e.game().memory;
                    input(&mut e, &r, Ok(Action::ActivateMain { iid: 10 }));
                    finish(&mut e, &r, false);
                    assert_eq!(top_count(&e, seat, CARD.number), 0);
                    assert_eq!(top_count(&e, seat, source), 1);
                    assert_eq!(top_count(&e, seat, MATCH.number), 0);
                    assert!(owned(&e, seat).trash.iter().any(|c| c == MATCH.number));
                    assert_eq!(e.game().memory, memory);
                    assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::KeywordActivated { card, keyword: Kw::Decode, inherited_from: None, .. } if card.card.as_deref() == Some(CARD.number))));
                }
            }
        }
    }

    #[test]
    fn digivolving_places_under_another_seadramon_and_returns_only_within_its_level() {
        for seat in 0..2 {
            for has_host in [false, true] {
                let (mut game, _) = setup(seat);
                let mut cards = crate::cards::all_cards();
                cards.extend([
                    &SOURCE,
                    &MATCH,
                    &ENEMY,
                    &OTHER,
                    &TAMER,
                    &DRIVER,
                    &NORMAL_SOURCE,
                ]);
                let registry = Registry::new(cards);
                let host = if has_host {
                    SOURCE.number
                } else {
                    MATCH.number
                };
                game.players[seat].battle = vec![
                    Instance::new(1, vec![NORMAL_SOURCE.number.into()]),
                    Instance::new(2, vec![host.into()]),
                ];
                game.players[seat].hand = vec![CARD.number.into()];
                game.players[seat].deck = vec![OTHER.number.into(); 20];
                game.players[seat].trash.clear();
                let mut engine = Engine::new(game, &registry);
                assert!(!matches!(
                    input(
                        &mut engine,
                        &registry,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        })
                    ),
                    StepResult::Failed(_)
                ));
                finish(&mut engine, &registry, false);
                assert!(engine.decision().is_none());
                assert_eq!(
                    top_count(&engine, seat, CARD.number),
                    usize::from(!has_host)
                );
                assert_eq!(
                    owned(&engine, seat).battle.iter().any(|i| i.iid == 1),
                    !has_host
                );
                let destination = owned(&engine, seat)
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap();
                assert_eq!(
                    destination.stack(),
                    if has_host {
                        vec![CARD.number.to_string(), SOURCE.number.to_string()]
                    } else {
                        vec![MATCH.number.to_string()]
                    }
                );
                assert_eq!(
                    owned(&engine, seat).trash,
                    if has_host {
                        vec![NORMAL_SOURCE.number.to_string()]
                    } else {
                        vec![]
                    }
                );
                assert_eq!(
                    owned(&engine, 1 - seat).battle.iter().any(|i| i.iid == 10),
                    !has_host
                );
                assert!(owned(&engine, 1 - seat).battle.iter().any(|i| i.iid == 11));
                assert_eq!(
                    owned(&engine, 1 - seat)
                        .deck
                        .first()
                        .is_some_and(|c| c == ENEMY.number),
                    has_host
                );
                assert_eq!(
                    owned(&engine, 1 - seat).deck.len(),
                    if has_host { 21 } else { 20 }
                );
                assert_eq!(owned(&engine, seat).hand, vec![OTHER.number.to_string()]);
                assert_eq!(engine.game().memory, if seat == 0 { 10 } else { -10 });
                if has_host {
                    assert!(
                        engine
                            .completed_steps()
                            .iter()
                            .flat_map(|step| step.events.iter())
                            .any(
                                |event| matches!(event, crate::ClientEvent::EffectActivated {
                        owner, effect_ref: Some(effect), timing: Some(EffectTiming::OnDigivolve), ..
                    } if *owner == seat && effect.card == CARD.number && effect.id == "main-1")
                            )
                    );
                }
            }
        }
    }
}
