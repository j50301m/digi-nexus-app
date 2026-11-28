//! P-221 カオスモン — digimon; colors yellow,purple; play/use cost 15.
//! Level 7; DP 15000; Mega; Vaccine; traits 特異型.
//! Normal digivolution: [{"colors": ["yellow", "purple"], "cost": 5, "level": 6}].
//! effect (en): [Special Digivolution Condition] [DNA Digivolve] Yellow Lv.6 + purple/black Lv.6: Cost 0
//! effect (en): ＜Security A.+1＞ ＜Partition (yellow Lv.6 & purple/black Lv.6)＞ (When this Digimon with each of the specified digivolution cards would leave the battle area other than by your effects or a battle, you may play 1 each of the specified cards without paying the costs.)[When Digivolving] If DNA digivolving, until your opponent's turn ends, their effects don't affect this Digimon.[When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -10000 DP until their turn ends.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔ジョグレス〕黄Lv.6+紫/黒Lv.6:コスト0
//! effect (ja): ≪Sアタック+1≫≪パーティション《黄Lv.6＆紫/黒Lv.6》≫（進化元に指定のカードが1枚ずつあるこのデジモンが自分の効果とバトル以外でバトルエリアを離れるとき、指定のカード1枚ずつをコストを支払わずに登場できる）【進化時】ジョグレス進化していたなら、相手のターン終了まで、このデジモンは相手の効果を受けない。【進化時】【アタック時】相手のターン終了まで、相手のデジモン1体をDP-10000。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔合體進化〕黃Lv.6+紫/黑Lv.6:消耗值0《S攻擊+1》《分裂《黃Lv.6＆紫/黑Lv.6》》（在進化元中各有1張指定卡片的此數碼寶貝因我方效果和對戰以外的原因離開戰鬥區時，各1張指定的卡片不需耗費消耗值即可登場）【進化時】若進行合體進化，在對方回合結束前，此數碼寶貝不受對方的效果影響。【進化時】【攻擊時】在對方回合結束前，對方1隻數碼寶貝的DP值-10000。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔合步〕黄色Lv.6+紫色/黑色Lv.6：费用0
//! effect (zh-Hans): 《安防攻击+1》≪分裂<黄色Lv.6＆紫色/黑色Lv.6>≫（当进化源中存在指定卡牌各1张的此数码宝贝因我方效果和战斗以外的方式将要离开战斗区时，可以不支付费用登场指定的卡牌各1张）
//! effect (zh-Hans): 【进化时】若进行了合步进化，则直到对方的回合结束为止，此数码宝贝不受到对方的效果影响。
//! effect (zh-Hans): 【进化时】【攻击时】直到对方的回合结束为止，对方1只数码宝贝的DP-10000。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q5765: 効果による影響を受けない効果です。 例えば、「相手のデジモン1体をレストさせる。」で選ばれてもレストされず、「相手のデジモン1体をDP-3000。」で選ばれてもDPが-3000されません。
//! Q5766: はい、選ぶことができます。 例えば、「相手のデジモン1体をレストさせる。」で、効果を受けないデジモンを選ぶことができます。
//! Q5767: はい、付与することができます。 効果の影響は受けませんが、効果を付与することはできます。 ただし、効果を受けないデジモンに≪Sアタック≫などを付与しても、その効果を持つようには扱いません。
//! Q5768: 効果を受けなくなった時点から、付与されている効果の影響を受けなくなります。
//! Q5769: 効果を受けるようになった時点から、付与されている効果の影響を受けます。
//! Q5770: 誘発するタイミングでそのデジモンが効果を受けない場合は、その効果は誘発しません。

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_221::*;

fn immune(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event, Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    Ok(ctx.self_iid.clone().map_or(Outcome::Nothing, |iid| {
        Outcome::Sequence(vec![Op::GrantImmunity {
            targets: vec![iid],
            immunity: Immunity::OpponentAllEffects,
            duration: until_their_turn_end(ctx),
        }])
    }))
}
fn reduce(ctx: &Ctx) -> RunResult {
    Ok(ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)?
        .map_or(Outcome::Nothing, |iid| {
            Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -10000,
                duration: until_their_turn_end(ctx),
            }])
        }))
}

pub static CARD: CardDef = CardDef {
    number: "P-221",
    name: "カオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(15),
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::UNIQUE],
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::SecurityAttack(1),
        Property::Partition {
            specs: &[
                PartitionSpec {
                    colors: &[Color::Yellow],
                    level: Some(6),
                    name: None,
                },
                PartitionSpec {
                    colors: &[Color::Purple, Color::Black],
                    level: Some(6),
                    name: None,
                },
            ],
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| immune(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reduce(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reduce(ctx),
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
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If DNA digivolving, until your opponent's turn ends, their effects don't affect this Digimon.",
                "【進化時】ジョグレス進化していたなら、相手のターン終了まで、このデジモンは相手の効果を受けない。",
                "【進化時】若進行合體進化，在對方回合結束前，此數碼寶貝不受對方的效果影響。",
                "【进化时】若进行了合步进化，则直到对方的回合结束为止，此数码宝贝不受到对方的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] 1 of your opponent's Digimon gets -10000 DP until their turn ends.",
                "【進化時】【アタック時】相手のターン終了まで、相手のデジモン1体をDP-10000。",
                "【進化時】【攻擊時】在對方回合結束前，對方1隻數碼寶貝的DP值-10000。",
                "【进化时】【攻击时】直到对方的回合结束为止，对方1只数码宝贝的DP-10000。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Security A.+1＞ ＜Partition (yellow Lv.6 & purple/black Lv.6)＞ (When this Digimon with each of the specified digivolution cards would leave the battle area other than by your effects or a battle, you may play 1 each of the specified cards without paying the costs.)",
                "≪Sアタック+1≫≪パーティション《黄Lv.6＆紫/黒Lv.6》≫（進化元に指定のカードが1枚ずつあるこのデジモンが自分の効果とバトル以外でバトルエリアを離れるとき、指定のカード1枚ずつをコストを支払わずに登場できる）",
                "《S攻擊+1》《分裂《黃Lv.6＆紫/黑Lv.6》》（在進化元中各有1張指定卡片的此數碼寶貝因我方效果和對戰以外的原因離開戰鬥區時，各1張指定的卡片不需耗費消耗值即可登場）",
                "《安防攻击+1》≪分裂<黄色Lv.6＆紫色/黑色Lv.6>≫（当进化源中存在指定卡牌各1张的此数码宝贝因我方效果和战斗以外的方式将要离开战斗区时，可以不支付费用登场指定的卡牌各1张）\n",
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
    fn dna_yellow_and_black_level_sixes_grant_opponent_immunity() {
        let (mut g, _) = setup(0);
        let r = extended();
        g.players[0].battle = vec![
            Instance::new(1, vec!["BT1-063".into()]),
            Instance::new(2, vec!["BT2-065".into()]),
        ];
        g.players[0].hand = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        input(
            &mut e,
            &r,
            Ok(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            }),
        );
        finish(&mut e, &r, false);
        let host = owned(&e, 0)
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
            .unwrap()
            .iid;
        assert!(
            crate::collect_modifiers(e.game(), &r, host)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::OpponentAllEffects)))
        );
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
        level: CardNumber::new(6),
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
        level: CardNumber::new(7),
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
    fn digivolving_and_attacking_reduce_only_the_selected_opponent_until_their_turn_ends() {
        static PARTITION: [PartitionSpec; 2] = [
            PartitionSpec {
                colors: &[Color::Yellow],
                level: Some(6),
                name: None,
            },
            PartitionSpec {
                colors: &[Color::Purple, Color::Black],
                level: Some(6),
                name: None,
            },
        ];
        for seat in 0..2 {
            for attacking in [false, true] {
                for reaches_zero in [false, true] {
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
                    ]);
                    let r = Registry::new(cards);
                    g.players[seat].battle = vec![Instance::new(
                        1,
                        vec![
                            if attacking {
                                CARD.number
                            } else {
                                NORMAL_SOURCE.number
                            }
                            .into(),
                        ],
                    )];
                    g.players[seat].hand = if attacking {
                        vec![]
                    } else {
                        vec![CARD.number.into()]
                    };
                    g.players[1 - seat].battle = vec![
                        Instance::new(
                            10,
                            vec![
                                if reaches_zero {
                                    MATCH.number
                                } else {
                                    ENEMY.number
                                }
                                .into(),
                            ],
                        ),
                        Instance::new(11, vec![OTHER.number.into()]),
                    ];
                    g.players[1 - seat].security = vec![SecCard::down(MATCH.number.into()); 5];
                    let mut e = Engine::new(g, &r);
                    let action = crate::legal_actions(e.game(), &r)
                        .unwrap()
                        .into_iter()
                        .find(|a| {
                            if attacking {
                                matches!(a, Action::Attack { attacker: 1, target: crate::AttackTarget::Player })
                            } else {
                                matches!(a, Action::Digivolve { player, hand_idx: 0, target: 1 } if *player == seat)
                            }
                        })
                        .unwrap();
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, false);
                    assert_eq!(crate::effective_dp(e.game(), &r, 11), 20000);
                    assert!(crate::has_keyword(
                        e.game(),
                        &r,
                        1,
                        Property::SecurityAttack(1)
                    ));
                    assert!(!crate::has_keyword(
                        e.game(),
                        &r,
                        11,
                        Property::SecurityAttack(1)
                    ));
                    assert!(crate::has_keyword(
                        e.game(),
                        &r,
                        1,
                        Property::Partition { specs: &PARTITION }
                    ));
                    assert!(!crate::has_keyword(
                        e.game(),
                        &r,
                        11,
                        Property::Partition { specs: &PARTITION }
                    ));
                    if attacking {
                        assert_eq!(e.game().players[1 - seat].security.len(), 3);
                    }
                    let timing = if attacking {
                        EffectTiming::WhenAttacking
                    } else {
                        EffectTiming::OnDigivolve
                    };
                    assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::EffectActivated { owner, effect_ref: Some(effect), timing: Some(actual), .. } if *owner == seat && effect.card == CARD.number && effect.id == "main-2" && *actual == timing)));
                    if reaches_zero {
                        assert!(
                            !e.game().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 10)
                        );
                        assert!(e.completed_steps().iter().flat_map(|s| s.events.iter()).any(|event| matches!(event, crate::ClientEvent::Deleted { card, by_cards, .. } if card.iid == Some(10) && by_cards.iter().any(|c| c == CARD.number))));
                    } else {
                        assert_eq!(crate::effective_dp(e.game(), &r, 10), 2000);
                        let target = e.game().players[1 - seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap();
                        assert!(target.buffs().iter().any(|b| matches!(
                            b.kind,
                            BuffKind::Dp(-10000)
                        ) && b.duration
                            == crate::Duration::UntilNextTurn));
                        input(&mut e, &r, Ok(Action::Pass));
                        finish(&mut e, &r, false);
                        assert_eq!(e.game().turn, 1 - seat);
                        assert_eq!(crate::effective_dp(e.game(), &r, 10), 2000);
                        input(&mut e, &r, Ok(Action::Pass));
                        finish(&mut e, &r, false);
                        assert_eq!(e.game().turn, seat);
                        assert_eq!(crate::effective_dp(e.game(), &r, 10), 12000);
                    }
                }
            }
        }
    }

    #[test]
    fn yellow_and_purple_dna_is_free_but_wrong_color_or_level_has_no_route() {
        for seat in 0..2 {
            for right in ["BT2-080", "BT1-044", "BT2-078"] {
                let (mut g, r) = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec!["BT1-063".into()]),
                    Instance::new(2, vec![right.into()]),
                ];
                g.players[seat].hand = vec![CARD.number.into()];
                let action = crate::legal_actions(&g, &r).unwrap().into_iter()
                    .find(|a| matches!(a, Action::DnaDigivolve { player, hand_idx: 0, sources: [1, 2] } if *player == seat));
                assert_eq!(action.is_some(), right == "BT2-080");
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, false);
                    assert_eq!(top_count(&e, seat, CARD.number), 1);
                    assert_eq!(e.game().memory, if seat == 0 { 10 } else { -10 });
                    let host = owned(&e, seat)
                        .battle
                        .iter()
                        .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                        .unwrap()
                        .iid;
                    assert!(
                        crate::collect_modifiers(e.game(), &r, host)
                            .contains(&Modifier::Immune(Immunity::OpponentAllEffects))
                    );
                }
            }
        }
    }
}
