//! P-213 アイギオテュースモン — digimon; colors red; play/use cost 7.
//! Level 5; DP 7000; Ultimate; Vaccine; traits 神人型/イリアス/TS.
//! Normal digivolution: [{"colors": ["red"], "cost": 3, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Aegiomon]: Cost 3
//! effect (en): ＜Raid＞ ＜Decode《[Aegiomon]》＞[When Digivolving] If you have 3 or fewer security cards, this Digimon gains ＜Rush＞ and +3000 DP until your opponent’s turn ends. Then, this Digimon may attack.[Rule] Trait: Has [Dragonkin] Type.
//! inherited_effect (en): ＜Decode 《[Aegiomon]》＞ (When this Digimon would leave the battle area other than in battle, you may play 1 [Aegiomon] from its digivolution cards without paying the cost.)
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「アイギオモン」:コスト3
//! effect (ja): ≪突進≫≪デコード《「アイギオモン」》≫【進化時】自分のセキュリティが3枚以下なら、相手のターン終了まで、このデジモンは≪速攻≫を得て、DP+3000。その後、このデジモンでアタックできる。〈ルール〉特徴:タイプ「竜人型」を持つ。
//! inherited_effect (ja): ≪デコード《「アイギオモン」》≫（このデジモンがバトル以外でバトルエリアを離れるとき、このデジモンの進化元から、「アイギオモン」1枚をコストを支払わずに登場できる）
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「埃癸奧獸」:消耗值3《突進》《解碼《「埃癸奧獸」》》【進化時】若我方安全區卡片在3張以下，在對方回合結束前，此數碼寶貝獲得《速攻》，DP+3000。之後，可使用此數碼寶貝進行攻擊。〈規則〉特徵:擁有「龍人型」類型。
//! inherited_effect (zh-Hant): 《解碼《「埃癸奧獸」》》（此數碼寶貝因對戰以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張「埃癸奧獸」不需耗費消耗值即可登場）
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“埃癸奥兽”：费用3
//! effect (zh-Hans): 《突进》≪解码《“埃癸奥兽”》≫
//! effect (zh-Hans): 【进化时】若我方持有的安防卡牌不多于3张，则直到对方的回合结束为止，此数码宝贝获得《速攻》效果，且DP+3000。此后，可以用此数码宝贝进行攻击。
//! effect (zh-Hans): <规则>特征：拥有类型“龙人型”。
//! inherited_effect (zh-Hans): ≪解码《“埃癸奥兽”》≫（当此数码宝贝因战斗以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张“埃癸奥兽”。）
//! security_effect (zh-Hans): none
//! Q5763: はい、処理することができます。 このカードの【進化時】効果の場合、自分のセキュリティが3枚以下でなくても、このデジモンでアタックできます。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_213::*;

static DEC: DecodeSpec = DecodeSpec {
    name: Some("アイギオモン"),
    ..DecodeSpec::EMPTY
};
fn attack(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.can_effect_attack(&iid, OptionalAttackScope::Any) || !ctx.pick_yesno_prompt(&ATTACK)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker: iid,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}
fn evolve(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.security_len(ctx.controller) > 3 {
        return attack(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![
            Op::GrantKeyword {
                targets: vec![iid.clone()],
                keyword: Kw::Rush,
                duration: until_their_turn_end(ctx),
            },
            Op::ModifyDp {
                iid,
                delta: 3000,
                duration: until_their_turn_end(ctx),
            },
        ],
        |ctx, _| attack(ctx),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-213",
    name: "アイギオテュースモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    play_cost: CardNumber::new(7),
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::SHAMAN, TypeTrait::ILIAD, TypeTrait::TS],
    rule_traits: &["竜人型"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("アイギオモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Raid, Property::Decode { spec: &DEC }],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Decode { spec: &DEC })],
        },
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| evolve(ctx),
        },
    )],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 3 or fewer security cards, this Digimon gains ＜Rush＞ and +3000 DP until your opponent’s turn ends. Then, this Digimon may attack.",
                "【進化時】自分のセキュリティが3枚以下なら、相手のターン終了まで、このデジモンは≪速攻≫を得て、DP+3000。その後、このデジモンでアタックできる。",
                "【進化時】若我方安全區卡片在3張以下，在對方回合結束前，此數碼寶貝獲得《速攻》，DP+3000。之後，可使用此數碼寶貝進行攻擊。",
                "【进化时】若我方持有的安防卡牌不多于3张，则直到对方的回合结束为止，此数码宝贝获得《速攻》效果，且DP+3000。此后，可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ ＜Decode《[Aegiomon]》＞",
                "≪突進≫≪デコード《「アイギオモン」》≫",
                "《突進》《解碼《「埃癸奧獸」》》",
                "《突进》≪解码《“埃癸奥兽”》≫\n",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Decode 《[Aegiomon]》＞ (When this Digimon would leave the battle area other than in battle, you may play 1 [Aegiomon] from its digivolution cards without paying the cost.)",
                "≪デコード《「アイギオモン」》≫（このデジモンがバトル以外でバトルエリアを離れるとき、このデジモンの進化元から、「アイギオモン」1枚をコストを支払わずに登場できる）",
                "《解碼《「埃癸奧獸」》》（此數碼寶貝因對戰以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，1張「埃癸奧獸」不需耗費消耗值即可登場）",
                "≪解码《“埃癸奥兽”》≫（当此数码宝贝因战斗以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，不支付费用登场1张“埃癸奥兽”。）",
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
    fn q5763_then_attack_is_independent_of_security_threshold() {
        for security in [3, 4] {
            let (mut g, _) = setup(0);
            let r = extended();
            g.players[0].battle = vec![Instance::new(1, vec![LEVEL4.number.into()])];
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].security = vec![SecCard::down(OTHER.number.into()); security];
            g.players[1].battle.clear();
            g.players[1].security = vec![SecCard::down(MATCH.number.into()); 5];
            let mut e = Engine::new(g, &r);
            input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut e, &r, false);
            assert_eq!(e.game().players[1].security.len(), 4);
            assert_eq!(
                crate::effective_dp(e.game(), &r, 1),
                if security <= 3 { 10000 } else { 7000 }
            );
            assert_eq!(
                crate::has_keyword(e.game(), &r, 1, Property::Rush),
                security <= 3
            );
        }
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
        level: CardNumber::new(4),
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
        level: CardNumber::new(5),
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
    fn top_and_inherited_decode_play_only_the_named_under_card_on_actual_departure() {
        for seat in 0..2 {
            for inherited in [false, true] {
                let (mut g, _) = setup(seat);
                let r = extended();
                g.turn = 1 - seat;
                g.memory = if seat == 0 { -10 } else { 10 };
                let mut stack = vec![
                    MATCH.number.into(),
                    LEVEL4.number.into(),
                    CARD.number.into(),
                ];
                if inherited {
                    stack.push(EVOLUTION.number.into());
                }
                g.players[seat].battle = vec![Instance::new(1, stack)];
                g.players[seat].hand.clear();
                g.players[seat].trash.clear();
                g.players[1 - seat].battle =
                    vec![Instance::new(10, vec![RETURN_DRIVER.number.into()])];
                let memory = g.memory;
                let mut e = Engine::new(g, &r);
                let action = crate::legal_actions(e.game(), &r)
                    .unwrap()
                    .into_iter()
                    .find(|a| matches!(a, Action::ActivateMain { iid: 10 }))
                    .unwrap();
                input(&mut e, &r, Ok(action));
                finish(&mut e, &r, false);
                assert!(!owned(&e, seat).battle.iter().any(|i| i.iid == 1));
                assert_eq!(top_count(&e, seat, LEVEL4.number), 1);
                assert_eq!(top_count(&e, seat, MATCH.number), 0);
                assert_eq!(owned(&e, seat).deck.len(), 21);
                assert_eq!(
                    owned(&e, seat).deck.first().map(|card| card.as_str()),
                    Some(if inherited {
                        EVOLUTION.number
                    } else {
                        CARD.number
                    })
                );
                assert!(
                    owned(&e, seat)
                        .trash
                        .iter()
                        .any(|card| card == MATCH.number)
                );
                assert_eq!(
                    owned(&e, seat).trash.iter().any(|card| card == CARD.number),
                    inherited
                );
                assert!(!owned(&e, seat).deck.iter().any(|c| c == LEVEL4.number));
                assert_eq!(e.game().memory, memory);
                assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::KeywordActivated { card, keyword: Kw::Decode, inherited_from, .. } if card.iid == Some(1) && inherited_from.as_ref().map(|c| c.card.as_deref()) == if inherited { Some(Some(CARD.number)) } else { None })));
            }
        }
    }

    #[test]
    fn the_named_aegiomon_route_accepts_yellow_and_rejects_a_same_level_wrong_name() {
        for seat in 0..2 {
            for (source, accepted) in [("BT24-034", true), ("BT24-035", false)] {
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
                    assert_eq!(e.game().memory, if seat == 0 { 7 } else { -7 });
                    assert!(crate::has_keyword(e.game(), &r, 1, Property::Raid));
                    assert!(!crate::has_keyword(e.game(), &r, 10, Property::Raid));
                    let trait_ = crate::TraitRef::test_exact("竜人型");
                    assert!(
                        crate::FieldCard::at(e.game(), &r, 1)
                            .unwrap()
                            .matches_trait(&trait_)
                    );
                    assert!(
                        !crate::FieldCard::at(e.game(), &r, 10)
                            .unwrap()
                            .matches_trait(&trait_)
                    );
                }
            }
        }
    }
}
