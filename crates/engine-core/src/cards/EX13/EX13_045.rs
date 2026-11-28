//! EX13-045 Examon / エグザモン — digimon; green / red / blue; Lv.7; DP 15000; play cost 15.
//! Form: Mega; Attribute: Data; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["green", "red", "blue"], "cost": 5, "level": 6}].
//! effect (en): [Special Digivolution Condition] [DNA Digivolve] Green Lv.6 + blue Lv.6: Cost 0
//! ＜Raid＞ ＜Piercing＞ ＜Security A. +1＞ ＜Blocker＞ ＜Evade＞[When Digivolving] If DNA digivolving, this Digimon attacks and all of your Digimon get +10000 DP until your opponent's turn ends. Then, this Digimon may battle 1 of your opponent's Digimon.[Your Turn] [Once Per Turn] When this Digimon wins a battle, you may play or use 1 play or use cost 12 or lower [Dracomon] or [Examon] text card from your hand or its digivolution cards without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔ジョグレス〕緑Lv.6+青Lv.6:コスト0
//! ≪突進≫≪貫通≫≪Sアタック+1≫≪ブロッカー≫≪回避≫【進化時】ジョグレス進化していたなら、このデジモンでアタックし、相手のターン終了まで、自分のデジモン全てをDP+10000。その後、このデジモンと相手のデジモン1体でバトルできる。【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、自分の手札かこのデジモンの進化元から、「ドラコモン」/「エグザモン」の記述がある登場/使用コスト12以下のカード1枚をコストを支払わず登場/使用できる。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔合體進化〕綠Lv.6+藍Lv.6:消耗值0《突進》《貫通》《S攻擊+1》《格擋》《回避》【進化時】若進行合體進化，使用此數碼寶貝進行攻擊、在對方回合結束前，我方數碼寶貝全體DP值+10000。之後，此數碼寶貝可以與對方1隻數碼寶貝對戰。【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，從我方手牌中或從此數碼寶貝的進化元中，1張有記載「天龍獸」/「艾克薩獸」登場/使用消耗值12以下的卡片不需耗費消耗值即可登場/使用。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔合步〕绿色Lv.6+蓝色Lv.6：费用0
//! 《突进》《贯通》《安防攻击+1》《阻挡者》《回避》
//! 【进化时】若进行了合步进化，则用此数码宝贝进行攻击，且直到对方的回合结束为止，我方所有数码宝贝的DP+10000。此后，可以用此数码宝贝和对方的1只数码宝贝进行战斗。
//! 【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以从我方手牌中或此数码宝贝的进化源中，不支付费用登场/使用1张记述有“龙仔兽”/“艾可萨兽”且登场费用/费用不高于12的卡牌。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7354, Q7355, Q7356, Q7357, Q7358, Q7359, Q7360, Q7361, Q7362, Q7363, Q7364, Q7365, Q7366.
use crate::card_query::catalog::ex13_045 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_045::*;

fn battle(ctx: &Ctx) -> RunResult {
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(ops_or_nothing(
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), true, &BATTLE)?
            .into_iter()
            .map(|target| Op::BattleByEffect {
                attacker: attacker.clone(),
                target,
                comparison: BattleComparison::Rules,
            })
            .collect(),
    ))
}
fn buff_then_battle(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .map(|iid| Op::ModifyDp {
            iid,
            delta: 10000,
            duration: until_their_turn_end(ctx),
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        battle(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| battle(ctx)))
    }
}
fn evolve(ctx: &Ctx) -> RunResult {
    if !matches!(&ctx.event, Event::Digivolved { dna: true, .. }) {
        return battle(ctx);
    }
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }],
        |ctx, _| buff_then_battle(ctx),
    ))
}
fn action(card: LiveCard<'_>) -> Option<common::PlayUseAction> {
    if !query::PLAY.matches(&card) {
        return None;
    }
    let action = common::PlayUsePermission::PlayOrUse.action_for(card)?;
    let cost = match action {
        common::PlayUseAction::Play => card.printed_play_cost(),
        common::PlayUseAction::Use => card.printed_use_cost(),
    };
    cost.matches(|cost| cost <= 12).then_some(action)
}
fn win(ctx: &ActivationCtx) -> RunResult {
    let eligible = |id: &str| {
        ctx.registry.get(id).and_then(action).is_some_and(|action| {
            action == common::PlayUseAction::Play || ctx.option_usable_free(ctx.controller, id)
        })
    };
    let mut candidates = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, id)| eligible(id))
        .map(|(index, id)| (SelectionSource::Hand(index), id.clone()))
        .collect::<Vec<_>>();
    if let Some(host) = ctx.self_iid.as_ref().and_then(|iid| ctx.game.instance(iid)) {
        candidates.extend(
            host.under_cards_with_ids(ctx.registry)
                .filter(|(_, id, _)| eligible(id))
                .map(|(position, id, _)| {
                    (
                        SelectionSource::Under {
                            host: host.iid(),
                            position,
                        },
                        id.to_string(),
                    )
                }),
        );
    }
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_CARD, |ctx| {
        let sources = candidates
            .iter()
            .map(|(source, _)| source.clone())
            .collect::<Vec<_>>();
        let Some(selected) = ctx
            .for_play_where(
                ctx.controller,
                CardZone::Hand,
                ctx.choose_card_sources_prompt(&sources, (1, 1), &PLAY_CARD),
                |c| {
                    common::PlayUsePermission::PlayOrUse.action_for(c)
                        == Some(common::PlayUseAction::Play)
                },
            )?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(card) = candidates
            .iter()
            .find(|(source, _)| match (source, &selected) {
                (SelectionSource::Hand(a), SelectedSource::Hand(b)) => a == b,
                (SelectionSource::Under { host, position }, SelectedSource::Under(card)) => {
                    host == &card.host() && *position == card.position()
                }
                _ => false,
            })
            .and_then(|(_, id)| ctx.registry.get(id))
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(action) = action(card) else {
            return Ok(Outcome::Nothing);
        };
        let op = match (selected, action) {
            (SelectedSource::Hand(index), common::PlayUseAction::Play) => Op::PlayCardFromZone {
                player: ctx.controller,
                zone: Zone::Hand,
                index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
            (SelectedSource::Hand(index), common::PlayUseAction::Use) => Op::UseOptionFree {
                player: ctx.controller,
                source: OptionUseSource::Hand(index),
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            (SelectedSource::Under(selected), common::PlayUseAction::Play)
                if card.printed_card_type() == CardType::Tamer =>
            {
                Op::PlayUnderCardAsTamer {
                    card: selected,
                    payment: Payment::WithoutPaying,
                }
            }
            (SelectedSource::Under(card), common::PlayUseAction::Play) => {
                Op::PlayUnderCardAsDigimon {
                    card,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                }
            }
            (SelectedSource::Under(card), common::PlayUseAction::Use) => Op::UseOptionFree {
                player: ctx.controller,
                source: OptionUseSource::UnderInstance { card },
                payment: Payment::WithoutPaying,
                used_to_security: false,
                waive_color: false,
            },
            _ => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-045",
    name: "エグザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red, Color::Blue],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
                PassiveEffectRef::Property(3),
                PassiveEffectRef::Property(4),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ ＜Piercing＞ ＜Security A. +1＞ ＜Blocker＞ ＜Evade＞",
                "≪突進≫≪貫通≫≪Sアタック+1≫≪ブロッカー≫≪回避≫",
                "《突進》《貫通》《S攻擊+1》《格擋》《回避》",
                "《突进》《贯通》《安防攻击+1》《阻挡者》《回避》",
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
                "[When Digivolving] If DNA digivolving, this Digimon attacks and all of your Digimon get +10000 DP until your opponent's turn ends. Then, this Digimon may battle 1 of your opponent's Digimon.",
                "【進化時】ジョグレス進化していたなら、このデジモンでアタックし、相手のターン終了まで、自分のデジモン全てをDP+10000。その後、このデジモンと相手のデジモン1体でバトルできる。",
                "【進化時】若進行合體進化，使用此數碼寶貝進行攻擊、在對方回合結束前，我方數碼寶貝全體DP值+10000。之後，此數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【进化时】若进行了合步进化，则用此数码宝贝进行攻击，且直到对方的回合结束为止，我方所有数码宝贝的DP+10000。此后，可以用此数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon wins a battle, you may play or use 1 play or use cost 12 or lower [Dracomon] or [Examon] text card from your hand or its digivolution cards without paying the cost.",
                "【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、自分の手札かこのデジモンの進化元から、「ドラコモン」/「エグザモン」の記述がある登場/使用コスト12以下のカード1枚をコストを支払わず登場/使用できる。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，從我方手牌中或從此數碼寶貝的進化元中，1張有記載「天龍獸」/「艾克薩獸」登場/使用消耗值12以下的卡片不需耗費消耗值即可登場/使用。",
                "【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，可以从我方手牌中或此数码宝贝的进化源中，不支付费用登场/使用1张记述有“龙仔兽”/“艾可萨兽”且登场费用/费用不高于12的卡牌。",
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
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: win,
            },
        ),
    ],
    properties: &[
        Property::Raid,
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::Blocker,
        Property::Evade,
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(6),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(6),
        },
        cost: 0,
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

    const GREEN6: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T541-045-GREEN6", "Green", 6)
    };
    static BLUE6: CardDef = CardDef {
        number: "T541-045-BLUE6",
        colors: &[Color::Blue],
        ..GREEN6
    };
    static RED6: CardDef = CardDef {
        number: "T541-045-RED6",
        colors: &[Color::Red],
        ..GREEN6
    };
    static PURPLE6: CardDef = CardDef {
        number: "T541-045-PURPLE6",
        colors: &[Color::Purple],
        ..GREEN6
    };
    static SMALL: CardDef = CardDef {
        ..body("T541-045-SMALL", "Small", 3)
    };
    const CHILD: CardDef = CardDef {
        play_cost: CardNumber::new(12),
        ..body("T541-045-CHILD", "ドラコモン", 3)
    };
    static EXPENSIVE: CardDef = CardDef {
        number: "T541-045-EXPENSIVE",
        play_cost: CardNumber::new(13),
        ..CHILD
    };
    static NO_COST: CardDef = CardDef {
        number: "T541-045-NOCOST",
        play_cost: CardNumber::ABSENT,
        ..CHILD
    };
    static WRONG: CardDef = CardDef {
        number: "T541-045-WRONG",
        name: "Other",
        ..CHILD
    };
    static TAMER: CardDef = CardDef {
        number: "T541-045-TAMER",
        card_type: CardType::Tamer,
        ..CHILD
    };
    const USE: EffectProgram = EffectProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: None,
        run: |ctx| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        },
    };
    const OPTION: CardDef = CardDef {
        number: "T541-045-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Green],
        effects: &[Effect::option_use(USE)],
        ..CHILD
    };
    static WRONG_COLOR: CardDef = CardDef {
        number: "T541-045-WRONGCOLOR",
        colors: &[Color::White],
        ..OPTION
    };
    static EXPENSIVE_OPTION: CardDef = CardDef {
        number: "T541-045-EXPENSIVE-OPTION",
        play_cost: CardNumber::new(13),
        ..OPTION
    };
    const DUAL: CardDef = CardDef {
        number: "T541-045-DUAL",
        play_cost: CardNumber::ABSENT,
        dual: Some(DualSide {
            name: "ドラコモン",
            colors: &[Color::Blue],
            use_cost: CardNumber::new(12),
            option_effect: &[Effect::option_use(USE)],
        }),
        ..CHILD
    };
    static EXPENSIVE_DUAL: CardDef = CardDef {
        number: "T541-045-EXPENSIVE-DUAL",
        dual: Some(DualSide {
            name: "ドラコモン",
            colors: &[Color::Blue],
            use_cost: CardNumber::new(13),
            option_effect: &[Effect::option_use(USE)],
        }),
        ..DUAL
    };
    static BATTLE_DRIVER: CardDef = CardDef {
        number: "T541-045-BATTLE",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(attacker) = ctx
                        .all_digimons(Filter::any_digimon().min_level(7))
                        .into_iter()
                        .next()
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(ops_or_nothing(
                        ctx.all_digimons(Filter::any_digimon().max_level(3))
                            .into_iter()
                            .take(1)
                            .map(|target| Op::BattleByEffect {
                                attacker: attacker.clone(),
                                target,
                                comparison: BattleComparison::Rules,
                            })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RESET: CardDef = CardDef {
        number: "T541-045-RESET",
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
                        ctx.all_digimons(Filter::any_digimon().min_level(7))
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        battle: bool,
        under: bool,
    ) {
        for _ in 0..192 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let k = d.kind.selection_kind();
            let label = d.prompt.label.as_ref().map(|t| t.en.as_ref()).unwrap_or("");
            let choice = if d.prompt.intent == PickIntent::Block
                || label.starts_with("＜Raid＞")
                || (!battle
                    && label.starts_with("Choose an opponent Digimon for this Digimon to battle"))
            {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::ChooseCards { zones, .. } = k {
                let desired = if under {
                    CardZone::Under
                } else {
                    CardZone::Hand
                };
                let index = zones.iter().position(|z| *z == desired).unwrap_or(0);
                Answer::Indices(vec![index])
            } else if let DecisionKind::ChoosePendingEffect { options } = k {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChooseReaction { options } = k {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(k, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }
    #[test]
    fn q7356_normal_green_red_or_blue_evolution_still_may_battle_without_a_dna_attack_or_ten_thousand_buff()
     {
        for source in [&GREEN6, &BLUE6, &RED6, &PURPLE6] {
            let r = Registry::new(vec![&CARD, source, &SMALL, &FILL, &SEC]);
            for seat in 0..2 {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![source.number.into()])];
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![SMALL.number.into()])];
                    let allowed = crate::legal_actions(&g, &r)
                        .unwrap()
                        .iter()
                        .any(|a| matches!(a, Action::Digivolve { .. }));
                    assert_eq!(allowed, source.number != PURPLE6.number);
                    if !allowed {
                        continue;
                    }
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }),
                    );
                    settle(&mut e, &r, step, accept, accept, false);
                    assert_eq!(crate::memory_from(e.committed(), seat), 5);
                    assert_eq!(crate::effective_dp(e.committed(), &r, 1), 15000);
                    assert!(!e.committed().players[seat].battle[0].suspended);
                    assert_eq!(
                        e.committed().players[1 - seat].battle.len(),
                        usize::from(!accept)
                    );
                    assert!(
                        !e.events()
                            .iter()
                            .any(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
                    );
                }
            }
        }
    }
    #[test]
    fn real_dna_requires_green_and_blue_six_then_mandatorily_attacks_and_buffs_only_own_digimon_until_opponent_end()
     {
        let r = Registry::new(vec![
            &CARD, &GREEN6, &BLUE6, &RED6, &SMALL, &TAMER, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            for correct in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].battle = vec![
                    Instance::new(1, vec![GREEN6.number.into()]),
                    Instance::new(
                        2,
                        vec![if correct { BLUE6.number } else { RED6.number }.into()],
                    ),
                    Instance::new(3, vec![SMALL.number.into()]),
                    Instance::new(4, vec![TAMER.number.into()]),
                ];
                let dna = Action::DnaDigivolve {
                    player: seat,
                    hand_idx: 0,
                    sources: [1, 2],
                };
                assert_eq!(
                    crate::legal_actions(&g, &r).unwrap().contains(&dna),
                    correct
                );
                if !correct {
                    continue;
                }
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(dna));
                settle(&mut e, &r, step, false, false, false);
                let host = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(|c| c.as_str()) == Some(CARD.number))
                    .unwrap()
                    .iid;
                assert_eq!(crate::memory_from(e.committed(), seat), 10);
                assert_eq!(crate::effective_dp(e.committed(), &r, host), 25000);
                assert_eq!(crate::effective_dp(e.committed(), &r, 3), 13000);
                assert_eq!(e.committed().players[1 - seat].security.len(), 3);
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == host)
                        .unwrap()
                        .suspended
                );
                let step = input(&mut e, &r, Ok(Action::Pass));
                settle(&mut e, &r, step, false, false, false);
                assert_eq!(crate::effective_dp(e.committed(), &r, host), 25000);
                let step = input(&mut e, &r, Ok(Action::Pass));
                settle(&mut e, &r, step, false, false, false);
                assert_eq!(crate::effective_dp(e.committed(), &r, host), 15000);
                assert_eq!(crate::effective_dp(e.committed(), &r, 3), 3000);
            }
        }
    }
    #[test]
    fn q7360_and_q7363_own_turn_battle_wins_include_security_and_prevented_loser_deletion_for_a_costed_color_legal_hand_or_self_under_card()
     {
        let protector = &crate::cards::card_ex13_043::CARD;
        for candidate in [
            &CHILD,
            &TAMER,
            &OPTION,
            &DUAL,
            &WRONG,
            &EXPENSIVE,
            &NO_COST,
            &WRONG_COLOR,
            &EXPENSIVE_OPTION,
            &EXPENSIVE_DUAL,
        ] {
            let r = Registry::new(vec![
                &CARD,
                candidate,
                &SMALL,
                &BATTLE_DRIVER,
                protector,
                &FILL,
                &SEC,
            ]);
            for seat in 0..2 {
                for own_turn in [false, true] {
                    for under in [false, true] {
                        for security in [false, true] {
                            for protect in [false, true] {
                                if security && (!own_turn || protect) {
                                    continue;
                                }
                                for accept in [false, true] {
                                    let actor = if own_turn { seat } else { 1 - seat };
                                    let mut g = setup(actor);
                                    let stack = if under {
                                        vec![candidate.number.into(), CARD.number.into()]
                                    } else {
                                        vec![CARD.number.into()]
                                    };
                                    g.players[seat].battle = vec![Instance::new(9, stack)];
                                    if !under {
                                        g.players[seat].hand = vec![candidate.number.into()]
                                    }
                                    if security {
                                        g.players[1 - seat].security =
                                            vec![SecCard::down(SMALL.number.into()); 5]
                                    } else {
                                        g.players[1 - seat].battle = vec![
                                            Instance::new(20, vec![SMALL.number.into()])
                                                .with_suspended(true),
                                        ];
                                        g.players[actor].battle.push(Instance::new(
                                            8,
                                            vec![BATTLE_DRIVER.number.into()],
                                        ));
                                        if protect {
                                            g.players[1 - seat].battle.push(Instance::new(
                                                30,
                                                vec![protector.number.into()],
                                            ));
                                        }
                                    }
                                    let mut e = Engine::new(g, &r);
                                    let action = if security {
                                        Action::Attack {
                                            attacker: 9,
                                            target: crate::AttackTargetData::Player,
                                        }
                                    } else {
                                        Action::ActivateMain { iid: 8 }
                                    };
                                    let step = input(&mut e, &r, Ok(action));
                                    settle(&mut e, &r, step, accept, false, under);
                                    if !security {
                                        assert_eq!(
                                            e.committed().players[1 - seat]
                                                .battle
                                                .iter()
                                                .any(|i| i.iid == 20),
                                            protect && accept
                                        );
                                    }
                                    let eligible =
                                        [CHILD.number, TAMER.number, OPTION.number, DUAL.number]
                                            .contains(&candidate.number);
                                    let used = own_turn && accept && eligible;
                                    if under {
                                        assert_eq!(
                                            e.committed().players[seat]
                                                .battle
                                                .iter()
                                                .find(|i| i.iid == 9)
                                                .unwrap()
                                                .stack()
                                                .len(),
                                            if used { 1 } else { 2 }
                                        )
                                    } else {
                                        assert_eq!(
                                            e.committed().players[seat]
                                                .hand
                                                .iter()
                                                .any(|c| c.as_str() == candidate.number),
                                            !used
                                        )
                                    }
                                    if used
                                        && (candidate.card_type == CardType::Option
                                            || candidate.dual.is_some())
                                    {
                                        assert_eq!(e.committed().players[seat].deck.len(), 23);
                                        assert!(
                                            e.committed().players[seat]
                                                .trash
                                                .iter()
                                                .any(|c| c.as_str() == candidate.number)
                                        );
                                        assert!(
                                            e.committed().players[seat]
                                                .battle
                                                .iter()
                                                .all(|i| i.stack_top().map(|c| c.as_str())
                                                    != Some(candidate.number))
                                        );
                                    }
                                    if used
                                        && candidate.dual.is_none()
                                        && candidate.card_type != CardType::Option
                                    {
                                        assert_eq!(
                                            e.committed().players[seat]
                                                .battle
                                                .iter()
                                                .filter(|i| i.stack_top().map(|c| c.as_str())
                                                    == Some(candidate.number))
                                                .count(),
                                            1
                                        );
                                    }
                                    assert_eq!(
                                        crate::memory_from(e.committed(), seat),
                                        if own_turn { 10 } else { -10 }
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
    fn only_hand_and_this_digimons_face_up_sources_are_offered_never_trash_other_hosts_or_face_down_sources()
     {
        let r = Registry::new(vec![
            &CARD,
            &CHILD,
            &GREEN6,
            &SMALL,
            &BATTLE_DRIVER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for location in 0..4 {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                match location {
                    0 => g.players[seat].trash = vec![CHILD.number.into()],
                    1 => g.players[seat].battle.push(Instance::new(
                        1,
                        vec![CHILD.number.into(), GREEN6.number.into()],
                    )),
                    2 => g.players[1 - seat].battle.push(Instance::new(
                        1,
                        vec![CHILD.number.into(), GREEN6.number.into()],
                    )),
                    _ => {
                        g.players[seat].battle[0] = Instance::new(9, vec![CARD.number.into()])
                            .with_facedown_digivolution(vec![CHILD.number.into()])
                    }
                };
                g.players[1 - seat]
                    .battle
                    .push(Instance::new(20, vec![SMALL.number.into()]));
                g.players[seat]
                    .battle
                    .push(Instance::new(8, vec![BATTLE_DRIVER.number.into()]));
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 8 }));
                settle(&mut e, &r, step, true, false, false);
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .all(|i| i.stack_top().map(|c| c.as_str()) != Some(CHILD.number))
                );
                assert!(e.committed().players[seat].hand.is_empty());
            }
        }
    }
    #[test]
    fn two_real_wins_share_one_opt_and_declining_the_first_leaves_the_second_available() {
        let r = Registry::new(vec![&CARD, &CHILD, &SMALL, &RESET, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                for under in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![
                        Instance::new(
                            9,
                            if under {
                                vec![CHILD.number.into(), CHILD.number.into(), CARD.number.into()]
                            } else {
                                vec![CARD.number.into()]
                            },
                        ),
                        Instance::new(8, vec![RESET.number.into()]),
                    ];
                    if !under {
                        g.players[seat].hand = vec![CHILD.number.into(); 2]
                    }
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![SMALL.number.into()]).with_suspended(true),
                        Instance::new(21, vec![SMALL.number.into()]).with_suspended(true),
                    ];
                    let mut e = Engine::new(g, &r);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 9,
                            target: crate::AttackTargetData::Digimon(20),
                        }),
                    );
                    settle(&mut e, &r, step, accept, false, under);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 8 }));
                    settle(&mut e, &r, step, true, false, under);
                    let step = input(
                        &mut e,
                        &r,
                        Ok(Action::Attack {
                            attacker: 9,
                            target: crate::AttackTargetData::Digimon(21),
                        }),
                    );
                    settle(&mut e, &r, step, true, false, under);
                    assert_eq!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .filter(|i| i.stack_top().map(|c| c.as_str()) == Some(CHILD.number))
                            .count(),
                        1
                    );
                    if under {
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 9)
                                .unwrap()
                                .stack()
                                .len(),
                            2
                        )
                    } else {
                        assert_eq!(
                            e.committed().players[seat]
                                .hand
                                .iter()
                                .filter(|c| c.as_str() == CHILD.number)
                                .count(),
                            1
                        )
                    }
                }
            }
        }
    }
    #[test]
    fn real_groundramon_and_wingdramon_are_level_six_only_for_this_dna_and_keep_their_inherited_effects()
     {
        let ground = &crate::cards::card_ex13_041::CARD;
        let wing = &crate::cards::card_ex13_021::CARD;
        let r = Registry::new(vec![&CARD, ground, wing, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].battle = vec![
                Instance::new(1, vec![ground.number.into()]),
                Instance::new(2, vec![wing.number.into()]),
            ];
            let legal = crate::legal_actions(&g, &r).unwrap();
            assert!(!legal.iter().any(|a| matches!(a, Action::Digivolve { .. })));
            let action = Action::DnaDigivolve {
                player: seat,
                hand_idx: 0,
                sources: [1, 2],
            };
            assert!(legal.contains(&action));
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(action));
            settle(&mut e, &r, step, true, false, false);
            let host = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().map(|c| c.as_str()) == Some(CARD.number))
                .unwrap();
            assert_eq!(host.stack().len(), 3);
            assert!(!host.suspended);
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
        }
    }
    #[test]
    fn q7366_real_dna_battle_win_and_wingdramon_ready_pending_can_resolve_in_either_order_before_one_security_check_phase()
     {
        let ground = &crate::cards::card_ex13_041::CARD;
        let wing = &crate::cards::card_ex13_021::CARD;
        let r = Registry::new(vec![&CARD, ground, wing, &CHILD, &SMALL, &FILL, &SEC]);
        for seat in 0..2 {
            for win_first in [false, true] {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into(), CHILD.number.into()];
                g.players[seat].battle = vec![
                    Instance::new(1, vec![ground.number.into()]),
                    Instance::new(2, vec![wing.number.into()]),
                ];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![SMALL.number.into()])];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::DnaDigivolve {
                        player: seat,
                        hand_idx: 0,
                        sources: [1, 2],
                    }),
                );
                let mut saw_both = false;
                for _ in 0..192 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let label = d.prompt.label.as_ref().map(|t| t.en.as_ref()).unwrap_or("");
                    let choice =
                        if d.prompt.intent == PickIntent::Block || label.starts_with("＜Raid＞") {
                            Answer::Iids(vec![])
                        } else if let DecisionKind::ChoosePendingEffect { options } =
                            d.kind.selection_kind()
                        {
                            let win = options.iter().position(|p| {
                                p.card.as_str() == CARD.number && p.inherited_from.is_none()
                            });
                            let ready = options
                                .iter()
                                .position(|p| p.inherited_from.as_deref() == Some(wing.number));
                            let index = if let (Some(a), Some(b)) = (win, ready) {
                                saw_both = true;
                                if win_first { a } else { b }
                            } else {
                                win.or(ready).unwrap_or(0)
                            };
                            Answer::Number(index as i32)
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                    step = answer(&mut e, &r, choice);
                }
                assert_eq!(step, StepResult::Idle);
                assert!(saw_both, "Q7366 seat={seat} win_first={win_first}");
                let host = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(|c| c.as_str()) == Some(CARD.number))
                    .unwrap();
                assert!(!host.suspended);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .filter(|i| i.stack_top().map(|c| c.as_str()) == Some(CHILD.number))
                        .count(),
                    1
                );
                assert!(e.committed().players[1 - seat].battle.is_empty());
                assert_eq!(e.committed().players[1 - seat].security.len(), 2);
            }
        }
    }
}
