//! EX13-061 Gankoomon / ガンクゥモン — digimon; black / white; Lv.6; DP 13000; play cost 13.
//! Form: Mega; Attribute: Data; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["black"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Huckmon] in text: Cost 4
//! ＜Reboot＞ ＜Blocker＞[On Play] [When Digivolving] You may play 1 [Hinukamuy] Token. (Digimon/White/6000 DP/＜Alliance＞ ＜Reboot＞ ＜Blocker＞) Then, until your opponent's turn ends, their Digimon effects don't affect 1 of your white Digimon.[All Turns] [Once Per Turn] When any of your white Digimon suspend, you may use 1 use cost 5 or lower Option card with [Huckmon] in its text from your hand or this Digimon's digivolution cards without paying the cost.
//! [Special Play Condition] Assembly -5: 3 [Huckmon] text Digimon cards w/different names
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ハックモン」の記述があるLv.5:コスト4
//! ≪再起動≫≪ブロッカー≫【登場時】【進化時】「ヒヌカムイ」（デジモン・白・DP6000・≪連携≫≪再起動≫≪ブロッカー≫）トークン1体を登場できる。その後、相手のターン終了まで、白の自分のデジモン1体は相手のデジモンの効果を受けない。【お互いのターン】[ターン1回]白の自分のデジモンがレストしたとき、自分の手札かこのデジモンの進化元から、「ハックモン」の記述がある使用コスト5以下のオプションカード1枚をコストを支払わず使用できる。
//! [特殊登場] アセンブリ-5:「ハックモン」の記述がある名称の異なるデジモンカード3枚
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「哈克獸」Lv.5:消耗值4《再起動》《格擋》【登場時】【進化時】1隻「火神威」（數碼寶貝・白・DP6000・《聯手》《再起動》《格擋》）的指示物可以登場。之後，在對方回合結束前，我方1隻白色數碼寶貝不受對方數碼寶貝的效果影響。【雙方回合】［每回合1次］我方白色數碼寶貝休息時，從我方手牌中或從此數碼寶貝的進化元中，1張有記載「哈克獸」使用消耗值5以下的行動卡不需耗費消耗值即可使用。集結-5:有記載「哈克獸」名稱不同的數碼寶貝卡3張
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“哈克兽”的Lv.5：费用4
//! 《重启》《阻挡者》
//! 【登场时】【进化时】可以登场1只“火神威”（数码宝贝·白色·DP6000·《联协》《重启》《阻挡者》）的替代卡。此后，直到对方的回合结束为止，我方1只白色数码宝贝不受到对方数码宝贝的效果影响。
//! 【双方的回合】[每回合1次]当我方的白色数码宝贝转换为休息状态时，可以从我方手牌中或此数码宝贝的进化源中，不支付费用使用1张记述有“哈克兽”且费用不高于5的选项卡牌。
//! 【组装-5：3张记述有“哈克兽”且名称不同的数码宝贝卡牌】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7397, Q7398, Q7399, Q7400, Q7401, Q7402, Q7403, Q7404, Q7405.
use crate::card_query::catalog::ex13_061 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_061::*;

fn option_matches(c: LiveCard<'_>) -> bool {
    c.is_option_card() && c.printed_use_cost().matches(|n| n <= 5) && query::OPTION.matches(&c)
}
fn use_option(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    common::gated_free_option_use(
        ctx,
        common::FreeOptionSources::HandOrUnderSelf,
        &mut ops,
        option_matches,
        &USE,
        &OPTION,
    )?;
    Ok(ops_or_nothing(ops))
}
fn protect(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::your_digimon().color(Color::White), false, &PROTECT)?
            .into_iter()
            .map(|iid| Op::GrantImmunity {
                targets: vec![iid],
                immunity: Immunity::OpponentDigimonEffects,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn play(ctx: &Ctx) -> RunResult {
    if ctx.pick_yesno_prompt(&TOKEN)? {
        Ok(Outcome::then_sequence(
            vec![Op::CreateToken {
                player: ctx.controller,
                token: "BT23-Hinukamuy".into(),
                count: 1,
            }],
            |ctx, _| protect(ctx),
        ))
    } else {
        protect(ctx)
    }
}
static PLAY: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| play(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "EX13-061",
    name: "ガンクゥモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::Huckmon),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0), PassiveEffectRef::Property(1)],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Reboot＞ ＜Blocker＞",
                "≪再起動≫≪ブロッカー≫",
                "《再起動》《格擋》",
                "《重启》《阻挡者》",
            ),
        },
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
                "[On Play] [When Digivolving] You may play 1 [Hinukamuy] Token. (Digimon/White/6000 DP/＜Alliance＞ ＜Reboot＞ ＜Blocker＞) Then, until your opponent's turn ends, their Digimon effects don't affect 1 of your white Digimon.",
                "【登場時】【進化時】「ヒヌカムイ」（デジモン・白・DP6000・≪連携≫≪再起動≫≪ブロッカー≫）トークン1体を登場できる。その後、相手のターン終了まで、白の自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【登場時】【進化時】1隻「火神威」（數碼寶貝・白・DP6000・《聯手》《再起動》《格擋》）的指示物可以登場。之後，在對方回合結束前，我方1隻白色數碼寶貝不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】可以登场1只“火神威”（数码宝贝·白色·DP6000·《联协》《重启》《阻挡者》）的替代卡。此后，直到对方的回合结束为止，我方1只白色数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your white Digimon suspend, you may use 1 use cost 5 or lower Option card with [Huckmon] in its text from your hand or this Digimon's digivolution cards without paying the cost.",
                "【お互いのターン】[ターン1回]白の自分のデジモンがレストしたとき、自分の手札かこのデジモンの進化元から、「ハックモン」の記述がある使用コスト5以下のオプションカード1枚をコストを支払わず使用できる。",
                "【雙方回合】［每回合1次］我方白色數碼寶貝休息時，從我方手牌中或從此數碼寶貝的進化元中，1張有記載「哈克獸」使用消耗值5以下的行動卡不需耗費消耗值即可使用。",
                "【双方的回合】[每回合1次]当我方的白色数码宝贝转换为休息状态时，可以从我方手牌中或此数码宝贝的进化源中，不支付费用使用1张记述有“哈克兽”且费用不高于5的选项卡牌。",
            ),
        },
    ],
    effects: &[
        PLAY.at(When::OnPlay),
        PLAY.at(When::WhenDigivolving),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|m.facts.owner==ctx.controller&&m.facts.is_digimon&&m.facts.colors.contains(&Color::White))),
                )),
                run: use_option,
            },
        ),
    ],
    properties: &[Property::Reboot, Property::Blocker],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: true,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            count: 3,
            is: |c| c.is_digimon_card() && query::MATERIAL.matches(&c),
        }]),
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
    fn finish<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        mut step: StepResult,
        accept: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let decision = engine.decision().unwrap();
            let selection = if decision
                .prompt
                .effect_ref
                .as_ref()
                .is_some_and(|f| f.card == CARD.number && f.id == "main-1")
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseDigimon { .. }
                ) {
                let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind()
                else {
                    unreachable!()
                };
                Answer::Iids(options.iter().max().copied().into_iter().collect())
            } else if decision.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = &decision.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChooseReaction { options } = decision.kind.selection_kind()
            {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(decision.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(decision.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if !accept
                && matches!(
                    decision.kind,
                    DecisionKind::ChooseDigimon { min: 0, .. }
                        | DecisionKind::ChooseDigimon {
                            allow_none: true,
                            ..
                        }
                )
            {
                Answer::Iids(vec![])
            } else if !accept
                && matches!(
                    decision.kind.selection_kind(),
                    DecisionKind::ChooseCards { min: 0, .. }
                )
            {
                Answer::Indices(vec![])
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = decision.kind.selection_kind()
            {
                Answer::Number(if !accept {
                    decline.unwrap_or(0)
                } else {
                    (0..labels.len()).find(|i| Some(*i) != *decline).unwrap()
                } as i32)
            } else if let DecisionKind::ChooseRevealedRoles { roles, .. } = &decision.kind {
                greedy_role_answer(roles)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &decision.kind
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(
                    constraints
                        .complete_order(&order, &order)
                        .expect("complete return order"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&decision.kind)
            };
            step = answer(engine, registry, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", engine.decision());
    }

    const SOURCE: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T541-061-SOURCE", "Source", 5)
    };
    static SPECIAL: CardDef = CardDef {
        number: "T541-061-SPECIAL",
        name: "セイバーハックモン",
        colors: &[Color::Blue],
        ..SOURCE
    };
    static DAMAGE: CardDef = CardDef {
        number: "T541-061-DAMAGE",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::opponent_digimon().color(Color::White))
                            .into_iter()
                            .map(|iid| Op::ModifyDp {
                                iid,
                                delta: -6000,
                                duration: Duration::Permanent,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..body("T541-061-DAMAGE", "Damage", 3)
    };
    static TAMER_DAMAGE: CardDef = CardDef {
        number: "T541-061-TAMER-DAMAGE",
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
                        ctx.all_digimons(Filter::opponent_digimon().color(Color::White))
                            .into_iter()
                            .map(|iid| Op::ModifyDp {
                                iid,
                                delta: -1000,
                                duration: Duration::Permanent,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_play_or_evolution_may_create_the_existing_token_then_protects_a_white_digimon_even_if_token_is_declined()
     {
        let token = &crate::cards::card_bt23_hinukamuy::CARD;
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &SPECIAL,
            token,
            &DAMAGE,
            &TAMER_DAMAGE,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for entry in 0..3 {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[1 - seat].battle = vec![
                        Instance::new(8, vec![DAMAGE.number.into()]),
                        Instance::new(9, vec![TAMER_DAMAGE.number.into()]),
                    ];
                    let action = if entry == 0 {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    } else {
                        g.players[seat].battle = vec![Instance::new(
                            1,
                            vec![
                                if entry == 1 {
                                    SOURCE.number
                                } else {
                                    SPECIAL.number
                                }
                                .into(),
                            ],
                        )];
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    };
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(action));
                    finish(&mut e, &registry, step, accept);
                    let tokens = e.committed().players[seat]
                        .battle
                        .iter()
                        .filter(|i| i.stack_top().map(String::as_str) == Some(token.number))
                        .collect::<Vec<_>>();
                    assert_eq!(tokens.len(), usize::from(accept));
                    let protected = if accept {
                        tokens[0].iid
                    } else {
                        e.committed().players[seat].battle[0].iid
                    };
                    let dp = if accept { 6000 } else { 13000 };
                    if e.committed().turn == seat {
                        let step = input(&mut e, &registry, Ok(Action::Pass));
                        finish(&mut e, &registry, step, false);
                    }
                    let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
                    finish(&mut e, &registry, step, false);
                    assert_eq!(crate::effective_dp(e.committed(), &registry, protected), dp);
                    let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
                    finish(&mut e, &registry, step, false);
                    assert_eq!(
                        crate::effective_dp(e.committed(), &registry, protected),
                        dp - 1000
                    );
                    for _ in 0..2 {
                        let step = input(&mut e, &registry, Ok(Action::Pass));
                        finish(&mut e, &registry, step, false);
                    }
                    if !accept {
                        assert_eq!(
                            crate::effective_dp(e.committed(), &registry, protected),
                            6000,
                            "Q7402: the previously ignored persistent DP reduction is active again"
                        );
                    }
                    let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
                    finish(&mut e, &registry, step, false);
                    let alive = e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == protected);
                    assert!(!alive);
                }
            }
        }
    }
    const OPTION5: CardDef = CardDef {
        number: "T541-061-OPTION5",
        name: "ハックモンの試験",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(5),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static HIGH_OPTION: CardDef = CardDef {
        number: "T541-061-OPTION6",
        play_cost: CardNumber::new(6),
        ..OPTION5
    };
    static RED_OPTION: CardDef = CardDef {
        number: "T541-061-REDOPTION",
        colors: &[Color::Red],
        ..OPTION5
    };
    static WRONG_OPTION: CardDef = CardDef {
        number: "T541-061-WRONGOPTION",
        name: "Wrong",
        ..OPTION5
    };
    static COSTLESS_OPTION: CardDef = CardDef {
        number: "T541-061-COSTLESSOPTION",
        play_cost: CardNumber::ABSENT,
        ..OPTION5
    };
    static TAMER_OPTION: CardDef = CardDef {
        number: "T541-061-TAMEROPTION",
        card_type: CardType::Tamer,
        ..OPTION5
    };
    const WHITE: CardDef = CardDef {
        colors: &[Color::White],
        ..body("T541-061-WHITE", "White", 3)
    };
    static BLACK: CardDef = CardDef {
        number: "T541-061-BLACK",
        colors: &[Color::Black],
        ..WHITE
    };
    static HOST: CardDef = CardDef {
        ..body("T541-061-HOST", "Host", 4)
    };
    static SUSPEND: CardDef = CardDef {
        number: "T541-061-SUSPEND",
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
                        ctx.all_digimons(Filter::any_digimon().max_level(3).suspended(false))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::Suspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RESET: CardDef = CardDef {
        number: "T541-061-RESET",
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
                        ctx.all_digimons(Filter::any_digimon().max_level(3).suspended(true))
                            .first()
                            .cloned()
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn q7404_both_turns_use_only_a_costed_color_legal_huckmon_option_in_hand_or_this_holders_sources()
     {
        for (candidate, eligible) in [
            (&OPTION5, true),
            (&HIGH_OPTION, false),
            (&RED_OPTION, false),
            (&WRONG_OPTION, false),
            (&COSTLESS_OPTION, false),
            (&TAMER_OPTION, false),
        ] {
            let registry = Registry::new(vec![
                &CARD, candidate, &WHITE, &BLACK, &HOST, &SUSPEND, &FILL, &SEC,
            ]);
            for seat in 0..2 {
                for opponent_turn in [false, true] {
                    for zone in 0..4 {
                        for event in 0..3 {
                            for accept in [false, true] {
                                let actor = if opponent_turn { 1 - seat } else { seat };
                                let mut g = setup(actor);
                                g.memory = if actor == 0 { 5 } else { -5 };
                                g.players[seat].battle =
                                    vec![Instance::new(1, vec![CARD.number.into()])];
                                g.players[actor]
                                    .battle
                                    .push(Instance::new(9, vec![SUSPEND.number.into()]));
                                let owner = if event == 2 { 1 - seat } else { seat };
                                g.players[owner].battle.push(Instance::new(
                                    3,
                                    vec![
                                        if event == 1 {
                                            BLACK.number
                                        } else {
                                            WHITE.number
                                        }
                                        .into(),
                                    ],
                                ));
                                match zone {
                                    0 => g.players[seat].hand = vec![candidate.number.into()],
                                    1 => {
                                        g.players[seat].battle[0] = Instance::new(
                                            1,
                                            vec![candidate.number.into(), CARD.number.into()],
                                        )
                                    }
                                    _ => g.players[if zone == 2 { seat } else { 1 - seat }]
                                        .battle
                                        .push(Instance::new(
                                            4,
                                            vec![candidate.number.into(), HOST.number.into()],
                                        )),
                                }
                                let mut e = Engine::new(g, &registry);
                                let step =
                                    input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
                                finish(&mut e, &registry, step, accept);
                                let used = eligible && zone < 2 && event == 0 && accept;
                                assert_eq!(
                                    e.committed().players[seat]
                                        .trash
                                        .iter()
                                        .filter(|c| c.as_str() == candidate.number)
                                        .count(),
                                    usize::from(used),
                                    "seat{seat} opp{opponent_turn} zone{zone} event{event} accept{accept} {}",
                                    candidate.number
                                );
                                assert_eq!(
                                    crate::memory_from(e.committed(), seat),
                                    (if opponent_turn { -5 } else { 5 }) + if used { 2 } else { 0 }
                                );
                                if zone == 1 {
                                    assert_eq!(
                                        e.committed().players[seat]
                                            .battle
                                            .iter()
                                            .find(|i| i.iid == 1)
                                            .unwrap()
                                            .stack()
                                            .len(),
                                        if used { 1 } else { 2 }
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn a_declined_option_does_not_spend_the_once_per_turn_use_but_a_used_option_does() {
        let registry = Registry::new(vec![&CARD, &OPTION5, &WHITE, &SUSPEND, &RESET, &FILL, &SEC]);
        for seat in 0..2 {
            for first_accept in [false, true] {
                let mut g = setup(seat);
                g.memory = if seat == 0 { 5 } else { -5 };
                g.players[seat].battle = vec![
                    Instance::new(1, vec![CARD.number.into()]),
                    Instance::new(3, vec![WHITE.number.into()]),
                    Instance::new(9, vec![SUSPEND.number.into()]),
                    Instance::new(8, vec![RESET.number.into()]),
                ];
                g.players[seat].hand = vec![OPTION5.number.into(); 2];
                let mut e = Engine::new(g, &registry);
                let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut e, &registry, step, first_accept);
                let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 8 }));
                finish(&mut e, &registry, step, true);
                let step = input(&mut e, &registry, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut e, &registry, step, true);
                assert_eq!(e.committed().players[seat].hand.len(), 1);
                assert_eq!(crate::memory_from(e.committed(), seat), 7);
            }
        }
    }
    #[test]
    fn q7405_actual_assembly_keeps_the_new_inherited_white_play_trigger() {
        let huck = &crate::cards::card_ex13_009::CARD;
        let bao = &crate::cards::card_ex13_011::CARD;
        let savior = &crate::cards::card_ex13_012::CARD;
        let token = &crate::cards::card_bt23_hinukamuy::CARD;
        let registry = Registry::new(vec![&CARD, huck, bao, savior, token, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].trash =
                vec![huck.number.into(), bao.number.into(), savior.number.into()];
            let action = crate::legal_actions(&g, &registry)
                .unwrap()
                .into_iter()
                .find(|a| matches!(a, Action::Assembly { .. }))
                .unwrap();
            let mut e = Engine::new(g, &registry);
            let step = input(&mut e, &registry, Ok(action));
            finish(&mut e, &registry, step, false);
            assert_eq!(e.committed().players[seat].battle[0].stack().len(), 4);
            assert_eq!(crate::memory_from(e.committed(), seat), 3);
        }
    }
    #[test]
    fn the_created_token_really_allies_reboots_and_blocks() {
        let token = &crate::cards::card_bt23_hinukamuy::CARD;
        let registry = Registry::new(vec![&CARD, &SOURCE, token, &BLACK, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![BLACK.number.into()])];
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
            finish(&mut e, &registry, step, true);
            let token_iid = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(token.number))
                .unwrap()
                .iid;
            for _ in 0..2 {
                let step = input(&mut e, &registry, Ok(Action::Pass));
                finish(&mut e, &registry, step, false);
            }
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: token_iid,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &registry, step, true);
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == token_iid)
                    .unwrap()
                    .suspended
            );
            let step = input(&mut e, &registry, Ok(Action::Pass));
            finish(&mut e, &registry, step, false);
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == token_iid)
                    .unwrap()
                    .suspended
            );
            let mut step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player,
                }),
            );
            let mut blocked = false;
            for _ in 0..32 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let choice = if d.prompt.intent == PickIntent::Block {
                    blocked = true;
                    Answer::Iids(vec![token_iid])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &registry, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(blocked);
            assert_eq!(e.committed().players[seat].security.len(), 5);
            assert!(e.committed().players[1 - seat].battle.is_empty());
        }
    }
}
