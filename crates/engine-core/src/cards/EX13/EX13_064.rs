//! EX13-064 LordKnightmon / ロードナイトモン — digimon; purple / black; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Virus; Traits: 聖騎士型 / ロイヤルナイツ / CS.
//! Digivolve: [{"colors": ["purple", "black"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Knightmon] in text: Cost 3[Digivolve] While you have 3 or fewer security cards, [Rie Kishibe]: Cost 5
//! [When Digivolving] You may play or use 1 play or use cost 8 or lower [Knightmon] text card from your hand or trash without paying the cost.[Your Turn] All of your [Knightmon] text Digimon gain ＜Alliance＞ and ＜Piercing＞.[Your Turn] [Once Per Turn] When any of your other Digimon or Tamers are played, 1 of your [Knightmon] text Digimon may gain ＜Rush＞ and ＜Collision＞ for the turn and attack.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ナイトモン」の記述があるLv.5:コスト3〔進化〕自分のセキュリティが3枚以下の間、「岸部リエ」:コスト5
//! 【進化時】自分の手札/トラッシュから、「ナイトモン」の記述がある登場/使用コスト8以下のカード1枚をコストを支払わず登場/使用できる。【自分のターン】「ナイトモン」の記述がある自分のデジモン全ては≪連携≫と≪貫通≫を得る。【自分のターン】[ターン1回]他の自分のデジモン/テイマーが登場したとき、ターン終了まで、「ナイトモン」の記述がある自分のデジモン1体は≪速攻≫と≪衝突≫を得て、そのデジモンでアタックできる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕有記載「騎士獸」Lv.5:消耗值3〔進化〕我方安全區卡片在3張以下時、「岸部里繪」:消耗值5【進化時】從我方手牌/廢卡區中，1張有記載「騎士獸」登場/使用消耗值8以下的卡片不需耗費消耗值即可登場/使用。【我方回合】我方有記載「騎士獸」的數碼寶貝全體獲得《聯手》和《貫通》。【我方回合】［每回合1次］我方其他的數碼寶貝/馴獸師登場時，在回合結束前，我方1隻有記載「騎士獸」的數碼寶貝獲得《速攻》和《衝突》、可以使用該數碼寶貝進行攻擊。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕记述有“骑士兽”的Lv.5：费用3
//! 〔进化〕我方持有的安防卡牌不多于3张期间，“岸部里绘”：费用5
//! 【进化时】可以从我方的手牌/废弃区中，不支付费用登场/使用1张记述有“骑士兽”且登场费用/费用不高于8的卡牌。
//! 【我方的回合】我方所有记述有“骑士兽”的数码宝贝获得《联协》和《贯通》效果。
//! 【我方的回合】[每回合1次]当我方的其它数码宝贝/驯兽师登场时，直到回合结束为止，我方1只记述有“骑士兽”的数码宝贝可以获得《速攻》和《冲突》效果，并用该数码宝贝进行攻击。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7418, Q7419, Q7420, Q7421, Q7422, Q7423, Q7424, Q7425, Q7426.
use crate::card_query::catalog::ex13_064 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_064::*;

fn candidate(c: LiveCard<'_>) -> bool {
    if !query::PLAY.matches(&c) {
        return false;
    }
    match common::PlayUsePermission::PlayOrUse.action_for(c) {
        Some(common::PlayUseAction::Use) => c.printed_use_cost().matches(|n| n <= 8),
        Some(common::PlayUseAction::Play) => c.is_play_cost_at_most(8),
        None => false,
    }
}
fn play(ctx: &ActivationCtx) -> RunResult {
    common::gated_free_play_or_use_from_zones(
        ctx,
        &[Zone::Hand, Zone::Trash],
        common::PlayUsePermission::PlayOrUse,
        candidate,
        &PLAY_GATE,
        &PLAY,
    )
}
fn attack(ctx: &ActivationCtx) -> RunResult {
    let targets = ctx.all_digimons(Filter::your_digimon().in_text(&query::ATTACK));
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&ATTACK_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(targets, 1, 1, &ATTACK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        let attacker = iid.clone();
        Ok(Outcome::then_sequence(
            vec![
                Op::GrantKeyword {
                    targets: vec![iid.clone()],
                    keyword: Kw::Rush,
                    duration: Duration::ThisTurn,
                },
                Op::GrantKeyword {
                    targets: vec![iid],
                    keyword: Kw::Collision,
                    duration: Duration::ThisTurn,
                },
            ],
            move |_, _| {
                Ok(Outcome::Sequence(vec![Op::ForceAttack {
                    attacker: attacker.clone(),
                    end_of_turn: false,
                    suspend: true,
                    digimon_only: false,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
static PLAYED: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        ctx.event.plays().iter().any(|p| {
            p.player == ctx.controller
                && (p.is_digimon || p.is_tamer)
                && Some(&p.iid) != ctx.self_iid.as_ref()
        })
    })),
    run: attack,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-064",
    name: "ロードナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::HOLY_WARRIOR,
        TypeTrait::ROYAL_KNIGHT,
        TypeTrait::CS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::Knightmon),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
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
                "[When Digivolving] You may play or use 1 play or use cost 8 or lower [Knightmon] text card from your hand or trash without paying the cost.",
                "【進化時】自分の手札/トラッシュから、「ナイトモン」の記述がある登場/使用コスト8以下のカード1枚をコストを支払わず登場/使用できる。",
                "【進化時】從我方手牌/廢卡區中，1張有記載「騎士獸」登場/使用消耗值8以下的卡片不需耗費消耗值即可登場/使用。",
                "【进化时】可以从我方的手牌/废弃区中，不支付费用登场/使用1张记述有“骑士兽”且登场费用/费用不高于8的卡牌。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] All of your [Knightmon] text Digimon gain ＜Alliance＞ and ＜Piercing＞.",
                "【自分のターン】「ナイトモン」の記述がある自分のデジモン全ては≪連携≫と≪貫通≫を得る。",
                "【我方回合】我方有記載「騎士獸」的數碼寶貝全體獲得《聯手》和《貫通》。",
                "【我方的回合】我方所有记述有“骑士兽”的数码宝贝获得《联协》和《贯通》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your other Digimon or Tamers are played, 1 of your [Knightmon] text Digimon may gain ＜Rush＞ and ＜Collision＞ for the turn and attack.",
                "【自分のターン】[ターン1回]他の自分のデジモン/テイマーが登場したとき、ターン終了まで、「ナイトモン」の記述がある自分のデジモン1体は≪速攻≫と≪衝突≫を得て、そのデジモンでアタックできる。",
                "【我方回合】［每回合1次］我方其他的數碼寶貝/馴獸師登場時，在回合結束前，我方1隻有記載「騎士獸」的數碼寶貝獲得《速攻》和《衝突》、可以使用該數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝/驯兽师登场时，直到回合结束为止，我方1只记述有“骑士兽”的数码宝贝可以获得《速攻》和《冲突》效果，并用该数码宝贝进行攻击。",
            ),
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
                run: play,
            },
        ),
        PLAYED.at(When::WhenPlayed),
        PLAYED.at(When::WhenTamerPlayed),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|c| c.is_digimon() && query::AURA.matches(c)),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Keyword(Property::Alliance),
                Modifier::Keyword(Property::Piercing),
            ],
        },
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_name: Some("岸部リエ"),
        cost: 5,
        condition: |ctx| ctx.game.security_len(ctx.controller) <= 3,
        ..ConditionalDigivolveFrom::CONDITION
    }],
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

    fn settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        play: bool,
        react: bool,
        trash: bool,
    ) {
        for _ in 0..128 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let k = d.kind.selection_kind();
            let allowed = |f: &crate::EffectRef| {
                f.card != CARD.number
                    || match f.id.as_str() {
                        "main-1" => play,
                        "main-3" => react,
                        _ => true,
                    }
            };
            let choice = if d.prompt.intent == PickIntent::Block {
                if matches!(k, DecisionKind::ChooseDigimon { min: 1, .. }) {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                } else {
                    Answer::Iids(vec![])
                }
            } else if d.prompt.effect_ref.as_ref().is_some_and(|f| !allowed(f))
                && matches!(d.kind, DecisionKind::Optional { .. })
            {
                Answer::Optional(None)
            } else if let DecisionKind::ChoosePendingEffect { options } = k {
                Answer::Number(
                    options
                        .iter()
                        .position(|o| o.effect_ref.as_ref().is_none_or(allowed))
                        .unwrap_or(options.len()) as i32,
                )
            } else if let DecisionKind::ChooseReaction { options } = k {
                Answer::Number(options.len() as i32)
            } else if matches!(k, DecisionKind::YesNo | DecisionKind::Confirm) {
                Answer::Bool(d.prompt.effect_ref.as_ref().is_none_or(allowed))
            } else if let DecisionKind::ChooseCards { options, zones, .. } = k {
                let at = if trash {
                    zones
                        .iter()
                        .position(|z| *z == CardZone::Trash)
                        .unwrap_or(0)
                } else {
                    0
                };
                Answer::Indices(if options.is_empty() { vec![] } else { vec![at] })
            } else if let DecisionKind::ChooseDigimon { options, .. } = k {
                Answer::Iids(options.iter().max().copied().into_iter().collect())
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = k
            {
                Answer::Number(decline.unwrap_or_else(|| (0..labels.len()).next().unwrap()) as i32)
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
    const GAIN: EffectBox = EffectBox {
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
    };
    const CHILD: CardDef = CardDef {
        colors: &[Color::Black],
        play_cost: CardNumber::new(8),
        effects: &[GAIN.at(When::OnPlay)],
        ..body("T541-064-CHILD", "ダークナイトモン", 3)
    };
    static CHILD_TAMER: CardDef = CardDef {
        number: "T541-064-CHILD-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..CHILD
    };
    static TOO_HIGH: CardDef = CardDef {
        number: "T541-064-TOO-HIGH",
        play_cost: CardNumber::new(9),
        ..CHILD
    };
    static COSTLESS: CardDef = CardDef {
        number: "T541-064-COSTLESS",
        play_cost: CardNumber::ABSENT,
        ..CHILD
    };
    static WRONG: CardDef = CardDef {
        number: "T541-064-WRONG",
        name: "Other",
        ..CHILD
    };
    const OPTION: CardDef = CardDef {
        number: "T541-064-OPTION",
        name: "ナイトモンの試験",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(8),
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
    static OPTION_HIGH: CardDef = CardDef {
        number: "T541-064-OPTION-HIGH",
        play_cost: CardNumber::new(9),
        ..OPTION
    };
    static OPTION_RED: CardDef = CardDef {
        number: "T541-064-OPTION-RED",
        colors: &[Color::Red],
        ..OPTION
    };
    static DUAL_LOW: CardDef = CardDef {
        number: "T541-064-DUAL-LOW",
        play_cost: CardNumber::new(12),
        properties: &[Property::ArtsDigivolve],
        dual: Some(DualSide {
            name: "ナイトモンの試験",
            colors: &[Color::Black],
            use_cost: CardNumber::new(8),
            option_effect: &[Effect::option_use(EffectProgram {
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
        }),
        ..CHILD
    };
    static DUAL_HIGH: CardDef = CardDef {
        number: "T541-064-DUAL-HIGH",
        play_cost: CardNumber::new(3),
        properties: &[Property::ArtsDigivolve],
        dual: Some(DualSide {
            name: "ナイトモンの試験",
            colors: &[Color::Black],
            use_cost: CardNumber::new(9),
            option_effect: &[Effect::option_use(EffectProgram {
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
        }),
        ..CHILD
    };

    static SOURCE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-064-SOURCE", "ダークナイトモン", 5)
    };
    #[test]
    fn real_text_evolution_can_play_or_use_only_a_costed_color_legal_card_from_either_printed_zone()
    {
        for (candidate, eligible, is_use) in [
            (&CHILD, true, false),
            (&CHILD_TAMER, true, false),
            (&OPTION, true, true),
            (&OPTION_HIGH, false, true),
            (&OPTION_RED, false, true),
            (&TOO_HIGH, false, false),
            (&COSTLESS, false, false),
            (&WRONG, false, false),
            (&DUAL_LOW, true, true),
            (&DUAL_HIGH, false, true),
        ] {
            let registry = Registry::new(vec![&CARD, &SOURCE, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for zone in 0..3 {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                        g.players[seat].hand = vec![CARD.number.into()];
                        if zone != 1 {
                            g.players[seat].hand.push(candidate.number.into())
                        }
                        if zone != 0 {
                            g.players[seat].trash.push(candidate.number.into())
                        }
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
                        settle(&mut e, &registry, step, accept, false, zone != 0);
                        let acted = eligible && accept;
                        let from_trash = zone != 0;
                        let hand_left = usize::from(zone != 1) - usize::from(acted && !from_trash);
                        assert_eq!(
                            e.committed().players[seat]
                                .hand
                                .iter()
                                .filter(|c| c.as_str() == candidate.number)
                                .count(),
                            hand_left,
                            "seat{seat} zone{zone} accept{accept} {}",
                            candidate.number
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .trash
                                .iter()
                                .filter(|c| c.as_str() == candidate.number)
                                .count(),
                            usize::from(zone != 0) - usize::from(acted && from_trash)
                                + usize::from(acted && is_use)
                        );
                        assert_eq!(
                            e.committed().players[seat].battle.len(),
                            1 + usize::from(acted && !is_use)
                        );
                        assert_eq!(
                            crate::memory_from(e.committed(), seat),
                            7 + if acted { 2 } else { 0 }
                        );
                    }
                }
            }
        }
    }
    const RIE: CardDef = CardDef {
        number: "T541-064-RIE",
        name: "岸部リエ",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static IMPOSTER: CardDef = CardDef {
        number: "T541-064-IMPOSTER",
        name: "岸部リエの友人",
        ..RIE
    };
    #[test]
    fn q7421_to_q7423_named_tamer_evolution_requires_low_security_draws_once_and_keeps_play_sickness()
     {
        let registry = Registry::new(vec![&CARD, &RIE, &IMPOSTER, &FILL, &SEC]);
        for seat in 0..2 {
            for sec in [3, 4] {
                for source in [&RIE, &IMPOSTER] {
                    for fresh in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].security.truncate(sec);
                        g.players[seat].hand = if fresh {
                            vec![source.number.into(), CARD.number.into()]
                        } else {
                            vec![CARD.number.into()]
                        };
                        if !fresh {
                            g.players[seat].battle =
                                vec![Instance::new(1, vec![source.number.into()])]
                        }
                        let mut e = Engine::new(g, &registry);
                        let iid = if fresh {
                            let step = input(
                                &mut e,
                                &registry,
                                Ok(Action::PlayFromHand {
                                    player: seat,
                                    idx: 0,
                                }),
                            );
                            settle(&mut e, &registry, step, false, false, false);
                            e.committed().players[seat].battle[0].iid
                        } else {
                            1
                        };
                        let action = Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: iid,
                        };
                        let offered = crate::legal_actions(e.committed(), &registry)
                            .unwrap()
                            .contains(&action);
                        assert_eq!(offered, sec == 3 && source.number == RIE.number);
                        if offered {
                            let step = input(&mut e, &registry, Ok(action));
                            settle(&mut e, &registry, step, false, false, false);
                            assert_eq!(crate::memory_from(e.committed(), seat), 5);
                            assert_eq!(e.committed().players[seat].deck.len(), 23);
                            assert_eq!(e.committed().players[seat].battle[0].stack().len(), 2);
                            assert_eq!(
                                crate::legal_actions(e.committed(), &registry)
                                    .unwrap()
                                    .iter()
                                    .any(
                                        |a| matches!(a,Action::Attack{attacker,..}if *attacker==iid)
                                    ),
                                !fresh
                            );
                        }
                    }
                }
            }
        }
    }
    const KNIGHT: CardDef = CardDef {
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(0),
        ..body("T541-064-KNIGHT", "ナイトモンの味方", 3)
    };
    const OTHER: CardDef = CardDef {
        play_cost: CardNumber::new(0),
        ..body("T541-064-OTHER", "Other", 3)
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T541-064-OTHER-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..OTHER
    };
    static BLOCKER: CardDef = CardDef {
        properties: &[Property::Blocker],
        play_cost: CardNumber::new(3),
        ..body("T541-064-BLOCKER", "Blocker", 3)
    };
    #[test]
    fn q7419_other_digimon_or_tamer_play_grants_rush_collision_and_a_real_attack_once_only_on_own_turn()
     {
        for played in [&OTHER, &OTHER_TAMER] {
            let registry = Registry::new(vec![&CARD, &KNIGHT, played, &BLOCKER, &FILL, &SEC]);
            for seat in 0..2 {
                for own in [false, true] {
                    for accept in [false, true] {
                        let actor = if own { seat } else { 1 - seat };
                        let mut g = setup(actor);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()]).with_suspended(true),
                            Instance::new(2, vec![KNIGHT.number.into()]),
                        ];
                        g.players[1 - seat].battle =
                            vec![Instance::new(20, vec![BLOCKER.number.into()])];
                        g.players[actor].hand = vec![played.number.into(); 2];
                        let mut e = Engine::new(g, &registry);
                        let step = input(
                            &mut e,
                            &registry,
                            Ok(Action::PlayFromHand {
                                player: actor,
                                idx: 0,
                            }),
                        );
                        settle(&mut e, &registry, step, false, accept, false);
                        assert_eq!(
                            e.committed().players[1 - seat].security.len(),
                            if own && accept {
                                if played.card_type == CardType::Digimon {
                                    3
                                } else {
                                    4
                                }
                            } else {
                                5
                            }
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 2)
                                .unwrap()
                                .suspended,
                            own && accept
                        );
                        let step = input(
                            &mut e,
                            &registry,
                            Ok(Action::PlayFromHand {
                                player: actor,
                                idx: 0,
                            }),
                        );
                        settle(&mut e, &registry, step, false, true, false);
                        assert_eq!(
                            e.committed().players[1 - seat].security.len(),
                            if own {
                                if played.card_type == CardType::Digimon {
                                    3
                                } else {
                                    4
                                }
                            } else {
                                5
                            }
                        );
                        for kw in [Property::Rush, Property::Collision] {
                            assert_eq!(crate::has_keyword(e.committed(), &registry, 2, kw), own);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn its_own_play_never_triggers_the_other_play_box() {
        let registry = Registry::new(vec![&CARD, &KNIGHT, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![Instance::new(2, vec![KNIGHT.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            settle(&mut e, &registry, step, false, true, false);
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .suspended
            );
        }
    }
    #[test]
    fn the_own_turn_aura_really_allies_and_pierces_then_disappears_on_the_opponents_turn() {
        let registry = Registry::new(vec![&CARD, &KNIGHT, &BLOCKER, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![KNIGHT.number.into()]),
            ];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![BLOCKER.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            settle(&mut e, &registry, step, false, true, false);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap()
                    .suspended
            );
            let step = input(&mut e, &registry, Ok(Action::Pass));
            settle(&mut e, &registry, step, false, false, false);
            for kw in [Property::Alliance, Property::Piercing] {
                assert!(!crate::has_keyword(e.committed(), &registry, 2, kw));
            }
        }
    }
}
