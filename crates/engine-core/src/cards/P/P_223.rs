//! P-223 クズハモン — digimon; colors purple,yellow; play/use cost 11.
//! Level 6; DP 11000; Mega; Data; traits 神人型.
//! Normal digivolution: [{"colors": ["purple", "yellow"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.6 w/[Maid Mode] in name: Cost 1
//! effect (en): When this card would be played, if you have 3 or fewer security cards, reduce the play cost by 4.[On Play] [When Digivolving] You may use 1 [Onmyōjutsu] or [Plug-In] trait Option card from your hand or trash without paying the cost.[All Turns] [Once Per Turn] When you use Option cards, you may play 1 [Pipe Fox] Token. (Digimon/yellow/6000 DP/＜Blocker＞)(Rule) Name: Also treated as [Sakuyamon].
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕名称に「巫女モード」を含むLv.6:コスト1
//! effect (ja): このカードが登場するとき、自分のセキュリティが3枚以下なら、支払う登場コスト-4。【登場時】【進化時】自分の手札/トラッシュから、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用できる。【お互いのターン】[ターンに1回]自分がオプションカードを使用したとき、「管狐」（デジモン・黄・DP6000・≪ブロッカー≫）トークン1体を登場できる。〈ルール〉名称:「サクヤモン」としても扱う。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕名稱包含「巫女型態」Lv.6:消耗值1這張卡片登場時，若我方安全區卡片在3張以下，耗費登場消耗值-4。【登場時】【進化時】從我方手牌/廢卡區中，1張擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值即可使用。【雙方回合】［每回合1次］我方使用行動卡時，1隻「管狐」（數碼寶貝・黃・DP6000・《格擋》）的指示物可以登場。〈規則〉名稱:也可視為「沙古牙獸」。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕名称中包含“巫女形态”的Lv.6：费用1
//! effect (zh-Hans): 当此卡牌将要登场时，若我方持有的安防卡牌不多于3张，则需支付的登场费用-4。
//! effect (zh-Hans): 【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用使用1张拥有“阴阳术”/“插件”特征的选项卡牌。
//! effect (zh-Hans): 【双方的回合】[每回合1次]当我方使用选项卡牌时，可以登场1只“管狐”（数码宝贝·黄色·DP6000·《阻挡者》）的替代卡。
//! effect (zh-Hans): <规则>名称：也视为“咲耶兽”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q5772: 使用したオプションカードの【メイン】効果を発揮したあとに発揮できます。
//! Q5773: いいえ、誘発しません。 【セキュリティ】効果や≪ディレイ≫などで、使用せずにオプションカードの効果を発揮した場合は、「オプションカードを使用したとき」効果は誘発しません。

use crate::card_query::catalog::p_223 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_223::*;

fn discount(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) <= 3 {
        Outcome::replace(Replace::ReducePlayCost(4))
    } else {
        Outcome::Nothing
    })
}
fn use_option(ctx: &ActivationCtx) -> RunResult {
    let mut cards = vec![];
    for zone in [CardZone::Hand, CardZone::Trash] {
        let source = if zone == CardZone::Hand {
            ctx.game.own_hand()
        } else {
            ctx.game.trash(ctx.controller)
        };
        for (i, c) in source.iter().enumerate() {
            if ctx.registry.get(c).is_some_and(|d| {
                d.is_option_card() && (query::ONMYO.matches(&d) || query::PLUGIN.matches(&d))
            }) && ctx.option_usable_free(ctx.controller, c)
            {
                cards.push((zone, i, c.clone()));
            }
        }
    }
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let Some((zone, index, _)) = ctx
            .pick_from_cards_zoned_prompt(
                cards.iter().map(|(_, _, c)| c.clone()).collect(),
                cards.iter().map(|(zone, _, _)| *zone).collect(),
                1,
                1,
                &USE,
            )?
            .first()
            .and_then(|i| cards.get(*i))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: ctx.controller,
            source: if *zone == CardZone::Hand {
                OptionUseSource::Hand(*index)
            } else {
                OptionUseSource::Trash(*index)
            },
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn token(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TOKEN)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT19-PipeFox".into(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-223",
    name: "クズハモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(11),
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::SHAMAN],
    also_named: &["サクヤモン"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(6),
            name: Some("巫女モード"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| discount(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| use_option(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| use_option(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(ctx.event,Event::OptionUsed{player,..}if player==ctx.controller),
                )),
                run: |ctx| token(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-discount",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Special Digivolution Condition] [Digivolve]",
                "[特殊進化]",
                "",
                "",
            )),
            text: PromptText::new(
                "[Special Digivolution Condition] [Digivolve] Lv.6 w/[Maid Mode] in name: Cost 1\nWhen this card would be played, if you have 3 or fewer security cards, reduce the play cost by 4.",
                "[特殊進化] 〔進化〕名称に「巫女モード」を含むLv.6:コスト1\nこのカードが登場するとき、自分のセキュリティが3枚以下なら、支払う登場コスト-4。",
                "〔進化〕名稱包含「巫女型態」Lv.6:消耗值1這張卡片登場時，若我方安全區卡片在3張以下，耗費登場消耗值-4。",
                "〔进化〕名称中包含“巫女形态”的Lv.6：费用1\n当此卡牌将要登场时，若我方持有的安防卡牌不多于3张，则需支付的登场费用-4。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may use 1 [Onmyōjutsu] or [Plug-In] trait Option card from your hand or trash without paying the cost.",
                "【登場時】【進化時】自分の手札/トラッシュから、特徴に「陰陽術」/「プラグイン」を持つオプションカード1枚をコストを支払わずに使用できる。",
                "【登場時】【進化時】從我方手牌/廢卡區中，1張擁有「陰陽術」/「外掛程式」特徵的行動卡不需耗費消耗值即可使用。",
                "【登场时】【进化时】可以从我方的手牌/废弃区中，不支付费用使用1张拥有“阴阳术”/“插件”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When you use Option cards, you may play 1 [Pipe Fox] Token. (Digimon/yellow/6000 DP/＜Blocker＞)",
                "【お互いのターン】[ターンに1回]自分がオプションカードを使用したとき、「管狐」（デジモン・黄・DP6000・≪ブロッカー≫）トークン1体を登場できる。",
                "【雙方回合】［每回合1次］我方使用行動卡時，1隻「管狐」（數碼寶貝・黃・DP6000・《格擋》）的指示物可以登場。",
                "【双方的回合】[每回合1次]当我方使用选项卡牌时，可以登场1只“管狐”（数码宝贝·黄色·DP6000·《阻挡者》）的替代卡。",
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
    fn hand_and_trash_option_use_finish_main_before_formal_pipe_fox_creation() {
        for trash in [false, true] {
            let (mut g, _) = setup(0);
            let r = extended();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash.clear();
            if trash {
                g.players[0].trash.push(QUALIFYING_OPTION.number.into())
            } else {
                g.players[0].hand.push(QUALIFYING_OPTION.number.into())
            }
            g.players[0].security.truncate(3);
            let mut e = Engine::new(g, &r);
            play(&mut e, &r, false);
            assert_eq!(top_count(&e, 0, "BT19-PipeFox"), 1);
            assert_eq!(owned(&e, 0).hand.len(), 1);
            assert!(
                owned(&e, 0)
                    .trash
                    .iter()
                    .any(|c| c == QUALIFYING_OPTION.number)
            );
            let token = owned(&e, 0)
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|c| c == "BT19-PipeFox"))
                .unwrap()
                .iid;
            assert_eq!(crate::effective_dp(e.game(), &r, token), 6000);
            assert!(crate::has_keyword(e.game(), &r, token, Property::Blocker));
            assert!(!r.get("BT19-PipeFox").unwrap().level.exists());
            assert!(!r.get("BT19-PipeFox").unwrap().play_cost.exists());
        }
    }
    #[test]
    fn declining_option_use_does_not_create_a_token() {
        let (mut g, _) = setup(0);
        let r = extended();
        g.players[0].hand = vec![CARD.number.into(), QUALIFYING_OPTION.number.into()];
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, true);
        assert_eq!(top_count(&e, 0, "BT19-PipeFox"), 0);
        assert!(
            owned(&e, 0)
                .hand
                .iter()
                .any(|c| c == QUALIFYING_OPTION.number)
        );
    }

    #[test]
    fn formal_pipe_fox_leaves_the_game_when_deleted() {
        static KILL_TOKEN: CardDef = CardDef {
            number: "T537-MIDDLE-KILL-TOKEN",
            name: "Kill Token",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let targets = ctx
                            .game
                            .battle(ctx.controller)
                            .filter(|i| {
                                top_card_def(ctx.game, ctx.registry, i.iid())
                                    .is_some_and(|d| d.is_token())
                            })
                            .map(|i| i.iid())
                            .collect::<Vec<_>>();
                        Ok(ops_or_nothing(Simultaneous::Delete { targets }.into_ops()))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let (mut g, _) = setup(0);
        let mut cards = crate::cards::all_cards();
        cards.extend([
            &SOURCE,
            &MATCH,
            &ENEMY,
            &OTHER,
            &TAMER,
            &DRIVER,
            &QUALIFYING_OPTION,
            &KILL_TOKEN,
        ]);
        let r = Registry::new(cards);
        g.players[0].hand = vec![CARD.number.into(), QUALIFYING_OPTION.number.into()];
        g.players[0].security.truncate(3);
        g.players[0]
            .battle
            .push(Instance::new(4, vec![KILL_TOKEN.number.into()]));
        let mut e = Engine::new(g, &r);
        play(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, "BT19-PipeFox"), 1);
        input(&mut e, &r, Ok(Action::ActivateMain { iid: 4 }));
        finish(&mut e, &r, false);
        assert_eq!(top_count(&e, 0, "BT19-PipeFox"), 0);
        assert!(!owned(&e, 0).trash.iter().any(|c| c == "BT19-PipeFox"));
        assert!(!owned(&e, 0).hand.iter().any(|c| c == "BT19-PipeFox"));
        assert!(!owned(&e, 0).deck.iter().any(|c| c == "BT19-PipeFox"));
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
        level: CardNumber::new(5),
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
        level: CardNumber::new(6),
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
    fn same_number_option_copies_show_both_zones_and_use_the_selected_physical_copy() {
        for seat in 0..2 {
            for selected in [0usize, 1] {
                let (mut g, _) = setup(seat);
                let r = extended();
                g.players[seat].hand = vec![CARD.number.into(), QUALIFYING_OPTION.number.into()];
                g.players[seat].trash = vec![QUALIFYING_OPTION.number.into()];
                g.players[seat].security.truncate(3);
                let mut e = Engine::new(g, &r);
                let before = serde_json::to_value(e.game()).unwrap();
                let hand_cid = before["players"][seat]["hand"][1]["identity"]["cid"].clone();
                let trash_cid = before["players"][seat]["trash"][0]["identity"]["cid"].clone();
                assert_ne!(hand_cid, trash_cid);
                input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                let mut saw = false;
                for _ in 0..20 {
                    let Some(d) = e.decision().cloned() else {
                        break;
                    };
                    if let DecisionKind::ChooseCards { options, zones, .. } =
                        d.kind.selection_kind()
                        && options.len() == 2
                        && options.iter().all(|c| c == QUALIFYING_OPTION.number)
                    {
                        assert_eq!(zones, &vec![CardZone::Hand, CardZone::Trash]);
                        let pick = Answer::Indices(vec![selected]);
                        let a = if matches!(d.kind, DecisionKind::Optional { .. }) {
                            Answer::Optional(Some(Box::new(pick)))
                        } else {
                            pick
                        };
                        answer(&mut e, &r, a);
                        saw = true;
                        break;
                    }
                    answer(&mut e, &r, pick(&d.kind, false));
                }
                assert!(saw, "the actual mixed-source choice must be reached");
                finish(&mut e, &r, false);
                let after = serde_json::to_value(e.game()).unwrap();
                let hand_has = after["players"][seat]["hand"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|c| c["identity"]["cid"] == hand_cid);
                assert_eq!(hand_has, selected == 1);
                let trash = after["players"][seat]["trash"].as_array().unwrap();
                assert!(trash.iter().any(|c| c["identity"]["cid"] == trash_cid));
                assert_eq!(
                    trash.iter().any(|c| c["identity"]["cid"] == hand_cid),
                    selected == 0
                );
                assert_eq!(top_count(&e, seat, "BT19-PipeFox"), 1);
                assert_eq!(
                    owned(&e, seat).hand.len(),
                    if selected == 1 { 2 } else { 1 }
                );
            }
        }
    }

    #[test]
    fn three_security_discount_changes_the_paid_fee_even_when_option_use_is_declined() {
        for seat in 0..2 {
            for security_count in [3, 4] {
                for accept in [false, true] {
                    let (mut g, _) = setup(seat);
                    let r = extended();
                    g.players[seat].hand =
                        vec![CARD.number.into(), QUALIFYING_OPTION.number.into()];
                    g.players[seat].trash.clear();
                    g.players[seat].security.truncate(security_count);
                    let mut e = Engine::new(g, &r);
                    let action = crate::legal_actions(e.game(), &r)
                        .unwrap()
                        .into_iter()
                        .find(|a| matches!(a, Action::PlayFromHand { player, idx: 0 } if *player == seat))
                        .unwrap();
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, !accept);
                    let remaining = if security_count == 3 { 3 } else { -1 };
                    assert_eq!(
                        e.game().memory,
                        if seat == 0 { remaining } else { -remaining }
                    );
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(owned(&e, seat).deck.len(), if accept { 19 } else { 20 });
                    assert_eq!(
                        owned(&e, seat)
                            .hand
                            .iter()
                            .any(|c| c == QUALIFYING_OPTION.number),
                        !accept
                    );
                    assert_eq!(
                        owned(&e, seat)
                            .trash
                            .iter()
                            .any(|c| c == QUALIFYING_OPTION.number),
                        accept
                    );
                    assert_eq!(top_count(&e, seat, "BT19-PipeFox"), usize::from(accept));
                    assert_eq!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. } if *owner == seat && effect.card == CARD.number && effect.id == "main-discount")), security_count == 3);
                    assert_eq!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, source, .. } if *owner == seat && source.card.as_deref() == Some(QUALIFYING_OPTION.number))), accept);
                    assert_eq!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. } if *owner == seat && effect.card == CARD.number && effect.id == "main-1")), accept);
                }
            }
        }
    }

    #[test]
    fn the_sakuyamon_alias_opens_a_real_named_evolution_route_only_for_this_card() {
        for seat in 0..2 {
            for source in [CARD.number, ENEMY.number] {
                let (mut g, r) = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![source.into()])];
                g.players[seat].hand = vec!["LM-023".into()];
                let action = crate::legal_actions(&g, &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat));
                assert_eq!(action.is_some(), source == CARD.number);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, true);
                    assert_eq!(top_count(&e, seat, "LM-023"), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 9 } else { -9 });
                }
            }
        }
    }

    #[test]
    fn the_maid_mode_route_pays_one_and_rejects_an_unrelated_yellow_level_six() {
        for seat in 0..2 {
            for (source, accepted) in [("BT10-041", true), ("LM-023", true), ("BT5-044", false)] {
                let (mut g, r) = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![source.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash.clear();
                let action = crate::legal_actions(&g, &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat));
                assert_eq!(action.is_some(), accepted, "source {source}, seat {seat}");
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, true);
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 9 } else { -9 });
                }
            }
        }
    }

    static NONQUALIFYING_OPTION: CardDef = CardDef {
        number: "T537-P223-NONQUALIFYING-OPTION",
        name: "Unqualified Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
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

    #[test]
    fn accepted_when_digivolving_uses_a_qualified_option_for_free_before_creating_pipe_fox() {
        for seat in 0..2 {
            for (resource, zone, accept) in [
                (QUALIFYING_OPTION.number, CardZone::Hand, true),
                (QUALIFYING_OPTION.number, CardZone::Trash, true),
                (QUALIFYING_OPTION.number, CardZone::Hand, false),
                (NONQUALIFYING_OPTION.number, CardZone::Hand, true),
                (NONQUALIFYING_OPTION.number, CardZone::Trash, true),
            ] {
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
                    &QUALIFYING_OPTION,
                    &NONQUALIFYING_OPTION,
                ]);
                let r = Registry::new(cards);
                g.players[seat].battle = vec![Instance::new(1, vec![NORMAL_SOURCE.number.into()])];
                g.players[seat].deck = vec![ENEMY.number.into(); 20];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash.clear();
                if zone == CardZone::Hand {
                    g.players[seat].hand.push(resource.into());
                } else {
                    g.players[seat].trash.push(resource.into());
                }
                let mut e = Engine::new(g, &r);
                assert!(!matches!(
                    input(
                        &mut e,
                        &r,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        })
                    ),
                    StepResult::Failed(_)
                ));
                let mut chose_option = false;
                for _ in 0..40 {
                    let Some(d) = e.decision().cloned() else {
                        break;
                    };
                    let choice = if accept
                        && matches!(d.kind.selection_kind(), DecisionKind::ChooseCards { options, .. } if options.iter().any(|c| c == QUALIFYING_OPTION.number))
                    {
                        if let DecisionKind::ChooseCards { options, zones, .. } =
                            d.kind.selection_kind()
                        {
                            assert_eq!(options, &vec![QUALIFYING_OPTION.number.to_owned()]);
                            assert_eq!(zones, &vec![zone]);
                        }
                        chose_option = true;
                        Answer::Indices(vec![0])
                    } else {
                        pick(&d.kind, !accept)
                    };
                    assert!(!matches!(answer(&mut e, &r, choice), StepResult::Failed(_)));
                }
                assert!(e.decision().is_none());
                let used = accept && resource == QUALIFYING_OPTION.number;
                assert_eq!(chose_option, used);
                assert_eq!(top_count(&e, seat, CARD.number), 1);
                assert_eq!(e.game().memory, if seat == 0 { 7 } else { -7 });
                assert_eq!(owned(&e, seat).deck.len(), if used { 18 } else { 19 });
                assert_eq!(
                    owned(&e, seat).hand.iter().any(|c| c == resource),
                    zone == CardZone::Hand && !used
                );
                assert_eq!(
                    owned(&e, seat).trash.iter().any(|c| c == resource),
                    zone == CardZone::Trash || used
                );
                assert_eq!(top_count(&e, seat, "BT19-PipeFox"), usize::from(used));
                let events = e
                    .completed_steps()
                    .iter()
                    .flat_map(|s| s.events.iter())
                    .collect::<Vec<_>>();
                let activation = events.iter().position(|event| matches!(event,
                    ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(crate::EffectTiming::OnDigivolve), .. }
                    if *owner == seat && effect.card == CARD.number && effect.id == "main-1"));
                assert_eq!(activation.is_some(), used);
                let option = events.iter().position(|event| {
                    matches!(event,
                    ClientEvent::EffectActivated { owner, source, .. }
                    if *owner == seat && source.card.as_deref() == Some(QUALIFYING_OPTION.number))
                });
                assert_eq!(option.is_some(), used);
                if used {
                    let token = events
                        .iter()
                        .position(|event| {
                            matches!(event,
                        ClientEvent::EffectActivated { owner, effect_ref: Some(effect), .. }
                        if *owner == seat && effect.card == CARD.number && effect.id == "main-2")
                        })
                        .unwrap();
                    assert!(activation.unwrap() < option.unwrap() && option.unwrap() < token);
                    let fox = owned(&e, seat)
                        .battle
                        .iter()
                        .find(|i| i.stack_top().is_some_and(|c| c == "BT19-PipeFox"))
                        .unwrap()
                        .iid;
                    assert_eq!(crate::effective_dp(e.game(), &r, fox), 6000);
                    assert!(crate::has_keyword(e.game(), &r, fox, Property::Blocker));
                }
            }
        }
    }
}
