//! EX13-066 Sistermon Noir (Awakened) / シスタモン ノワール（覚醒） — digimon; white / black; Lv.4; DP 6000; play cost None.
//! Form: Champion; Attribute: Virus; Traits: パペット型.
//! Digivolve: [].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Sistermon Noir]/[Sistermon Ciel]: Cost 1[Digivolve] Lv.3 w/[Huckmon] in text: Cost 3
//! ＜Decode ([Sistermon Noir]/[Sistermon Ciel])＞ [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 4 or less.(Rule) Also treated as Name: [Sistermon Ciel (Awakened)] and Trait: [Data] Attribute.
//! [DUAL Effect] [Main] You may play 1 play cost 4 or lower card with [Sistermon] in its name from your hand or trash without paying the cost. Then, to 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for each of your Digimon.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「シスタモン ノワール」/「シスタモン シエル」:コスト1〔進化〕「ハックモン」の記述があるLv.3:コスト3
//! ≪デコード《「シスタモン ノワール」/「シスタモン シエル」》≫【進化時】登場コスト4以下の相手のデジモン1体を消滅させる。〈ルール〉名称:「シスタモン シエル（覚醒）」としても扱い、特徴:属性「データ種」を持つ。
//! [デュアル効果] 【メイン】自分の手札/トラッシュから、名称に「シスタモン」を含む登場コスト4以下のカード1枚をコストを支払わず登場できる。その後、相手のデジモン1体を自分のデジモン1体ごとに、≪退化1≫。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「修女獸漆黑」/「修女獸天藍」:消耗值1〔進化〕有記載「哈克獸」Lv.3:消耗值3《解碼《「修女獸漆黑」/「修女獸天藍」》》【進化時】消滅對方1隻登場消耗值4以下的數碼寶貝。〈規則〉名稱:也可視為「修女獸天藍（覺醒）」、特徵:擁有「數據種」屬性。
//! [DUAL顔色]白[DUAL消耗値]5【主要】從我方手牌/廢卡區中，1張名稱包含「修女獸」登場消耗值4以下的卡片不需耗費消耗值即可登場。之後，我方每有1隻數碼寶貝，將對方1隻數碼寶貝《退化1》。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“修女兽黑”/“修女兽天蓝”：费用1
//! 〔进化〕记述有“哈克兽”的Lv.3：费用3
//! 《解码《“修女兽黑”/“修女兽天蓝”》》
//! 【进化时】消灭对方1只登场费用不高于4的数码宝贝。
//! <规则>名称：也视为“修女兽天蓝 (觉醒)”，特征：拥有属性“数据种”。
//! 选项：米奇弹丸(觉醒)
//! 【主要】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“修女兽”且登场费用不高于4的卡牌。此后，选择对方的1只数码宝贝，我方的场上每存在1只数码宝贝，将被选中的数码宝贝《退化1》。
//! 【技艺进化】（使用后，可以将我方的卡牌不支付费用进化成此卡牌以代替丢弃）
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7431, Q7432, Q7433, Q7434.
use crate::card_query::catalog::ex13_066 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_066::*;

fn sister(c: LiveCard<'_>) -> bool {
    c.is_play_cost_at_most(4)
        && c.matches_name(&query::SISTER)
        && common::PlayUsePermission::PlayOnly.action_for(c) == Some(common::PlayUseAction::Play)
}
fn dual_main(ctx: &Ctx) -> RunResult {
    let op =
        common::pick_free_play_from_zones_offered(ctx, &[Zone::Hand, Zone::Trash], sister, &PLAY)?;
    if let Some(op) = op {
        Ok(Outcome::then_sequence(vec![op], |ctx, _| finish(ctx)))
    } else {
        finish(ctx)
    }
}
static DECODE: DecodeSpec = DecodeSpec {
    is: Some(|c| c.matches_name(&query::NOIR) || c.matches_name(&query::CIEL)),
    ..DecodeSpec::EMPTY
};
fn finish(ctx: &Ctx) -> RunResult {
    let n = ctx.all_digimons(Filter::your_digimon()).len();
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)? else {
        return Ok(Outcome::Nothing);
    };
    // Q5628: each one-card peel checks the same target's new top again.
    Ok(Outcome::Sequence(
        (0..n)
            .map(|_| Op::DeDigivolve {
                iid: iid.clone(),
                max: 1,
            })
            .collect(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-066",
    name: "シスタモン ノワール（覚醒）",
    card_type: CardType::Digimon,
    colors: &[Color::White, Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::PUPPET],
    digivolve: &[
        DigivolveReq {
            name_exact: Some("シスタモン ノワール"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("シスタモン シエル"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            in_text: Some(TextToken::Huckmon),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Decode ([Sistermon Noir]/[Sistermon Ciel])＞",
                "≪デコード《「シスタモン ノワール」/「シスタモン シエル」》≫",
                "《解碼《「修女獸漆黑」/「修女獸天藍」》》",
                "《解码《“修女兽黑”/“修女兽天蓝”》》",
            ),
        },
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
                "[When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【進化時】登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【進化時】消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【进化时】消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "dual-main",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 play cost 4 or lower card with [Sistermon] in its name from your hand or trash without paying the cost. Then, to 1 of your opponent's Digimon, ＜De-Digivolve 1＞ for each of your Digimon.",
                "【メイン】自分の手札/トラッシュから、名称に「シスタモン」を含む登場コスト4以下のカード1枚をコストを支払わず登場できる。その後、相手のデジモン1体を自分のデジモン1体ごとに、≪退化1≫。",
                "【主要】從我方手牌/廢卡區中，1張名稱包含「修女獸」登場消耗值4以下的卡片不需耗費消耗值即可登場。之後，我方每有1隻數碼寶貝，將對方1隻數碼寶貝《退化1》。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张名称中包含“修女兽”且登场费用不高于4的卡牌。此后，选择对方的1只数码宝贝，我方的场上每存在1只数码宝贝，将被选中的数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(1)],
            id: "arts",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new("", "", "", "【技艺进化】")),
            text: PromptText::new(
                "＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)",
                "≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）",
                "《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）",
                "【技艺进化】（使用后，可以将我方的卡牌不支付费用进化成此卡牌以代替丢弃）",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().max_play_cost(4),
                        false,
                        &DELETE,
                    )?
                    .into_iter()
                    .map(|iid| Op::Delete { iid })
                    .collect(),
                ))
            },
        },
    )],
    also_named: &["シスタモン シエル（覚醒）"],
    rule_traits: &["データ種"],
    properties: &[Property::Decode { spec: &DECODE }, Property::ArtsDigivolve],
    dual: Some(DualSide {
        name: "ミッキーバレット（覚醒）",
        colors: &[Color::White],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual_main(ctx),
        })],
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }
    const IS_BLANC: bool = false;

    fn settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        arts: bool,
        trash: bool,
    ) {
        for _ in 0..96 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let k = d.kind.selection_kind();
            let choice = if (d.prompt.intent == PickIntent::ArtsDigivolve && !arts)
                || d.prompt.intent == PickIntent::Block
            {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = k {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChooseReaction { options } = k {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::ChooseCards {
                options,
                zones,
                min,
                allow_none,
                ..
            } = k
            {
                if !accept && (*min == 0 || *allow_none) {
                    Answer::Indices(vec![])
                } else {
                    let at = if trash {
                        zones
                            .iter()
                            .position(|z| *z == CardZone::Trash)
                            .unwrap_or(0)
                    } else {
                        0
                    };
                    Answer::Indices(if options.is_empty() { vec![] } else { vec![at] })
                }
            } else if !accept && matches!(k, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = k
            {
                Answer::Number(if !accept && decline.is_some() {
                    decline.unwrap()
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            let choice = if matches!(d.kind, DecisionKind::Optional { .. })
                && !matches!(choice, Answer::Optional(_))
            {
                Answer::Optional(Some(Box::new(choice)))
            } else {
                choice
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }
    const BASE: CardDef = CardDef {
        colors: &[Color::White],
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    }]))
                },
            },
        )],
        ..body(
            "T541-SISTER-BASE",
            if IS_BLANC {
                "シスタモン ブラン"
            } else {
                "シスタモン ノワール"
            },
            3,
        )
    };
    static HIGH: CardDef = CardDef {
        number: "T541-SISTER-HIGH",
        play_cost: CardNumber::new(5),
        ..BASE
    };
    static WRONG: CardDef = CardDef {
        number: "T541-SISTER-WRONG",
        name: "Other",
        ..BASE
    };
    static COSTLESS: CardDef = CardDef {
        number: "T541-SISTER-COSTLESS",
        play_cost: CardNumber::ABSENT,
        ..BASE
    };
    static TAMER: CardDef = CardDef {
        number: "T541-SISTER-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..BASE
    };
    static OPTION: CardDef = CardDef {
        number: "T541-SISTER-OPTION",
        card_type: CardType::Option,
        ..BASE
    };
    static SUPPORT: CardDef = CardDef {
        colors: &[Color::White],
        dp: CardNumber::new(10000),
        ..body("T541-SISTER-SUPPORT", "Support", 4)
    };
    static COLOR_TAMER: CardDef = CardDef {
        number: "T541-SISTER-COLOR-TAMER",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        ..CardDef::EMPTY
    };
    const ENEMY: CardDef = CardDef {
        dp: CardNumber::new(25000),
        play_cost: CardNumber::new(7),
        ..body("T541-SISTER-ENEMY", "Enemy", 7)
    };
    static U3: CardDef = CardDef {
        number: "T541-SISTER-U3",
        level: CardNumber::new(3),
        ..ENEMY
    };
    static U4: CardDef = CardDef {
        number: "T541-SISTER-U4",
        level: CardNumber::new(4),
        ..ENEMY
    };
    static U5: CardDef = CardDef {
        number: "T541-SISTER-U5",
        level: CardNumber::new(5),
        ..ENEMY
    };
    static U6: CardDef = CardDef {
        number: "T541-SISTER-U6",
        level: CardNumber::new(6),
        ..ENEMY
    };
    fn enemy_stack() -> Vec<String> {
        vec![
            U3.number.into(),
            U4.number.into(),
            U5.number.into(),
            U6.number.into(),
            ENEMY.number.into(),
        ]
    }
    #[test]
    fn actual_dual_use_plays_only_eligible_costed_sister_cards_from_either_zone_then_counts_the_post_play_digimon()
     {
        let sibling = if IS_BLANC {
            &crate::cards::card_ex13_066::CARD
        } else {
            &crate::cards::card_ex13_065::CARD
        };
        for (candidate, eligible, digimon) in [
            (&BASE, true, true),
            (&HIGH, false, true),
            (&WRONG, false, true),
            (&COSTLESS, false, true),
            (&TAMER, true, false),
            (&OPTION, false, false),
            (sibling, false, true),
        ] {
            let registry = Registry::new(vec![
                &CARD,
                sibling,
                candidate,
                &SUPPORT,
                &COLOR_TAMER,
                &ENEMY,
                &U3,
                &U4,
                &U5,
                &U6,
                &FILL,
                &SEC,
            ]);
            for seat in 0..2 {
                for support in [false, true] {
                    for zone in 0..3 {
                        for accept in [false, true] {
                            let mut g = setup(seat);
                            g.players[seat].battle = vec![Instance::new(
                                1,
                                vec![
                                    if support {
                                        SUPPORT.number
                                    } else {
                                        COLOR_TAMER.number
                                    }
                                    .into(),
                                ],
                            )];
                            g.players[seat].hand = vec![CARD.number.into()];
                            if zone != 1 {
                                g.players[seat].hand.push(candidate.number.into())
                            }
                            if zone != 0 {
                                g.players[seat].trash.push(candidate.number.into())
                            }
                            g.players[1 - seat].battle = vec![Instance::new(20, enemy_stack())];
                            let mut e = Engine::new(g, &registry);
                            let step = input(
                                &mut e,
                                &registry,
                                Ok(Action::UseOption {
                                    player: seat,
                                    hand_idx: 0,
                                }),
                            );
                            settle(&mut e, &registry, step, accept, false, zone != 0);
                            let played = eligible && accept;
                            let count = usize::from(support) + usize::from(played && digimon);
                            assert_eq!(
                                e.committed().players[seat].battle.len(),
                                1 + usize::from(played)
                            );
                            assert_eq!(
                                crate::memory_from(e.committed(), seat),
                                5 + if played { 2 } else { 0 }
                            );
                            if IS_BLANC {
                                assert_eq!(
                                    crate::effective_dp(e.committed(), &registry, 20),
                                    25000 - 3000 * count as i32
                                )
                            } else {
                                assert_eq!(
                                    e.committed().players[1 - seat].battle[0].stack().len(),
                                    5 - count
                                )
                            }
                            assert!(
                                e.committed().players[seat]
                                    .trash
                                    .iter()
                                    .any(|c| c.as_str() == CARD.number)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn arts_evolution_removes_the_freshly_played_base_on_play_effect_before_it_can_activate() {
        let registry = Registry::new(vec![
            &CARD, &BASE, &SUPPORT, &ENEMY, &U3, &U4, &U5, &U6, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for arts in [false, true] {
                for trash in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![SUPPORT.number.into()])];
                    g.players[seat].hand = vec![CARD.number.into()];
                    if trash {
                        g.players[seat].trash = vec![BASE.number.into()]
                    } else {
                        g.players[seat].hand.push(BASE.number.into())
                    }
                    g.players[1 - seat].battle = vec![Instance::new(20, enemy_stack())];
                    let mut e = Engine::new(g, &registry);
                    let step = input(
                        &mut e,
                        &registry,
                        Ok(Action::UseOption {
                            player: seat,
                            hand_idx: 0,
                        }),
                    );
                    settle(&mut e, &registry, step, true, arts, trash);
                    let child = e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid != 1)
                        .unwrap();
                    assert_eq!(
                        child.stack_top().map(String::as_str),
                        Some(if arts { CARD.number } else { BASE.number })
                    );
                    assert_eq!(child.stack().len(), if arts { 2 } else { 1 });
                    assert_eq!(
                        crate::memory_from(e.committed(), seat),
                        if arts { 5 } else { 7 }
                    );
                    assert_eq!(
                        e.committed().players[seat].deck.len(),
                        if arts { 23 } else { 24 }
                    );
                }
            }
        }
    }
    static SUPPRESS: CardDef = CardDef {
        number: "T541-SISTER-SUPPRESS",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(|_, _| true),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(-5000)],
            },
        }],
        ..ENEMY
    };
    #[test]
    fn q7429_or_q7433_the_new_dp_zero_digimon_still_counts_before_the_whole_dual_effect_finishes() {
        let registry = Registry::new(vec![
            &CARD, &BASE, &SUPPORT, &SUPPRESS, &ENEMY, &U3, &U4, &U5, &U6, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![SUPPORT.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), BASE.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, enemy_stack()),
                Instance::new(21, vec![SUPPRESS.number.into()]),
            ];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            settle(&mut e, &registry, step, true, false, false);
            assert_eq!(e.committed().players[seat].battle.len(), 1);
            assert!(
                e.committed().players[seat]
                    .trash
                    .iter()
                    .any(|c| c.as_str() == BASE.number)
            );
            if IS_BLANC {
                assert_eq!(crate::effective_dp(e.committed(), &registry, 20), 19000)
            } else {
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 20)
                        .unwrap()
                        .stack()
                        .len(),
                    3
                )
            }
        }
    }
    const NAMED: CardDef = CardDef {
        effects: &[],
        ..BASE
    };
    static IMPOSTER: CardDef = CardDef {
        number: "T541-SISTER-IMPOSTER",
        name: if IS_BLANC {
            "シスタモン ブラン（覚醒）"
        } else {
            "シスタモン ノワール（覚醒）"
        },
        ..NAMED
    };
    static HUCK: CardDef = CardDef {
        number: "T541-SISTER-HUCK",
        name: "ハックモンの記述",
        level: CardNumber::new(if IS_BLANC { 2 } else { 3 }),
        ..NAMED
    };
    static CIEL: CardDef = CardDef {
        number: "T541-SISTER-CIEL",
        name: "シスタモン シエル",
        ..NAMED
    };
    #[test]
    fn actual_named_or_huckmon_text_evolution_uses_only_the_printed_routes_and_costs() {
        for source in [&NAMED, &IMPOSTER, &HUCK, &CIEL] {
            let registry = Registry::new(vec![&CARD, source, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].battle = vec![Instance::new(1, vec![source.number.into()])];
                let action = Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                };
                let can = source.number == NAMED.number
                    || source.number == HUCK.number
                    || (!IS_BLANC && source.number == CIEL.number);
                assert_eq!(
                    crate::legal_actions(&g, &registry)
                        .unwrap()
                        .contains(&action),
                    can
                );
                if can {
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(action));
                    settle(&mut e, &registry, step, false, false, false);
                    let cost = if source.number == HUCK.number {
                        if IS_BLANC { 1 } else { 3 }
                    } else if IS_BLANC {
                        0
                    } else {
                        1
                    };
                    assert_eq!(crate::memory_from(e.committed(), seat), 10 - cost);
                    assert_eq!(e.committed().players[seat].deck.len(), 23);
                }
            }
        }
    }
    static RETURN: CardDef = CardDef {
        number: "T541-SISTER-RETURN",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::opponent_digimon().max_level(4))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::ReturnToHand { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn real_non_battle_leave_decodes_only_the_named_base_and_can_be_declined() {
        for under in [&BASE, &IMPOSTER, &CIEL] {
            let registry = Registry::new(vec![&CARD, under, &RETURN, &FILL, &SEC]);
            for seat in 0..2 {
                for accept in [false, true] {
                    let mut g = setup(1 - seat);
                    g.memory = if seat == 0 { -5 } else { 5 };
                    g.players[seat].battle = vec![Instance::new(
                        1,
                        vec![under.number.into(), CARD.number.into()],
                    )];
                    g.players[1 - seat].battle = vec![Instance::new(9, vec![RETURN.number.into()])];
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    settle(&mut e, &registry, step, accept, false, false);
                    let played = accept
                        && (under.number == BASE.number
                            || (!IS_BLANC && under.number == CIEL.number));
                    assert_eq!(
                        e.committed().players[seat].battle.len(),
                        usize::from(played),
                        "under{} seat{seat} accept{accept} top {:?}",
                        under.number,
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .map(|i| i.stack_top())
                            .collect::<Vec<_>>()
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .hand
                            .iter()
                            .filter(|c| c.as_str() == CARD.number)
                            .count(),
                        1
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .filter(|c| c.as_str() == under.number)
                            .count(),
                        usize::from(!played)
                    );
                }
            }
        }
    }
    const LOW: CardDef = CardDef {
        play_cost: CardNumber::new(4),
        ..body("T541-066-LOW", "Low", 4)
    };
    static HIGH_COST: CardDef = CardDef {
        number: "T541-066-HIGH",
        play_cost: CardNumber::new(5),
        ..LOW
    };
    static NO_COST: CardDef = CardDef {
        number: "T541-066-NOCOST",
        play_cost: CardNumber::ABSENT,
        ..LOW
    };
    static LOW_TAMER: CardDef = CardDef {
        number: "T541-066-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..LOW
    };
    #[test]
    fn actual_evolution_deletes_only_an_opponent_digimon_with_an_existing_cost_of_four_or_lower() {
        for candidate in [&LOW, &HIGH_COST, &NO_COST, &LOW_TAMER] {
            let registry = Registry::new(vec![&CARD, &NAMED, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![NAMED.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![candidate.number.into()])];
                let mut e = Engine::new(g, &registry);
                let step = input(
                    &mut e,
                    &registry,
                    Ok(Action::Digivolve {
                        player: seat,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                settle(&mut e, &registry, step, true, false, false);
                assert_eq!(
                    e.committed().players[1 - seat].battle.is_empty(),
                    candidate.number == LOW.number
                );
                assert_eq!(crate::memory_from(e.committed(), seat), 9);
            }
        }
        assert_eq!(CARD.also_named, ["シスタモン シエル（覚醒）"]);
        assert_eq!(CARD.rule_traits, ["データ種"]);
    }
    static IMMUNE_MID: CardDef = CardDef {
        number: "T541-066-IMMUNE-MID",
        level: CardNumber::new(6),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentOptionEffects)],
            },
        }],
        ..ENEMY
    };
    #[test]
    fn q5628_the_second_fixed_target_peel_stops_when_the_first_reveals_option_immunity() {
        let registry = Registry::new(vec![
            &CARD,
            &SUPPORT,
            &ENEMY,
            &U3,
            &U4,
            &U5,
            &IMMUNE_MID,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![SUPPORT.number.into()]),
                Instance::new(2, vec![SUPPORT.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(
                20,
                vec![
                    U3.number.into(),
                    U4.number.into(),
                    U5.number.into(),
                    IMMUNE_MID.number.into(),
                    ENEMY.number.into(),
                ],
            )];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            settle(&mut e, &registry, step, true, false, false);
            assert_eq!(e.committed().players[1 - seat].battle[0].stack().len(), 4);
            assert_eq!(
                e.committed().players[1 - seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(IMMUNE_MID.number)
            );
        }
    }
}
