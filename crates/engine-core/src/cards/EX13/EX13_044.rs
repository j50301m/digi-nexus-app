//! EX13-044 Breakdramon / ブレイクドラモン — digimon; green / red; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Virus; Traits: 機竜型.
//! Digivolve: [{"colors": ["green", "red"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Groundramon]/[Wingdramon]: Cost 3
//! ＜Piercing＞ ＜Blocker＞[On Play] [When Digivolving] You may suspend up to 2 Digimon or Tamers. Then, 2 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.[All Turns] [Once Per Turn] When any of your Digimon suspend, 1 of your Digimon with [Dracomon] or [Examon] in its text may battle 1 of your opponent's Digimon.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all w/[Dracomon]/[Examon] in text
//! inherited_effect (en): [All Turns] [Once Per Turn] When any of your Digimon suspend, 1 of your Digimon with [Dracomon] or [Examon] in its text may battle 1 of your opponent's Digimon.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「グラウンドラモン」/「ウイングドラモン」:コスト3
//! ≪貫通≫≪ブロッカー≫【登場時】【進化時】デジモン/テイマー2体までをレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならない。【お互いのターン】[ターン1回]自分のデジモンがレストしたとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体と相手のデジモン1体でバトルできる。
//! [特殊登場] アセンブリ-5:「ドラコモン」/「エグザモン」の記述がある、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): 【お互いのターン】[ターン1回]自分のデジモンがレストしたとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体と相手のデジモン1体でバトルできる。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「地龍獸」/「翼龍獸」:消耗值3《貫通》《格擋》【登場時】【進化時】可使至多2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態。【雙方回合】［每回合1次］我方數碼寶貝休息時，我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝可以與對方1隻數碼寶貝對戰。集結-5:有記載「天龍獸」/「艾克薩獸」Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): 【雙方回合】［每回合1次］我方數碼寶貝休息時，我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝可以與對方1隻數碼寶貝對戰。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“地龙兽”/“翼龙兽”：费用3
//! 《贯通》《阻挡者》
//! 【登场时】【进化时】可以将最多2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态。
//! 【双方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以用我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝和对方的1只数码宝贝进行战斗。
//! 【组装-5：记述有“龙仔兽”/“艾可萨兽”，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): 【双方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以用我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝和对方的1只数码宝贝进行战斗。
//! security_effect (zh-Hans): none
//! Q&A: Q7345, Q7346, Q7347, Q7348, Q7349, Q7350, Q7351, Q7352, Q7353.
use crate::card_query::catalog::ex13_044 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_044::*;

fn lock(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(
            ctx.all_digimons(Filter::opponent_digimon().digimon_or_tamer()),
            2,
            2,
            &LOCK,
        )?
        .into_iter()
        .map(|iid| Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        })
        .collect(),
    ))
}
fn suspend(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_from_iids_prompt(
        ctx.all_digimons(Filter::any_digimon().digimon_or_tamer()),
        0,
        2,
        &SUSPEND,
    )?;
    let ops = Simultaneous::Suspend { targets }.into_ops();
    if ops.is_empty() {
        lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock(ctx)))
    }
}
static ARRIVE: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| suspend(ctx),
};
fn own_suspension(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::Suspended{members}if members.iter().any(|m|m.facts.owner==ctx.controller&&m.facts.is_digimon))
}
fn battle(ctx: &ActivationCtx, query: &'static crate::TextRef) -> RunResult {
    let yours = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            ctx.game
                .live_top(ctx.registry, iid)
                .is_some_and(|c| query.matches(&c))
        })
        .collect::<Vec<_>>();
    if yours.is_empty() || ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BATTLE, |ctx| {
        let Some(attacker) = ctx
            .pick_from_iids_prompt(yours, 1, 1, &OWN)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(ops_or_nothing(
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &OPPONENT)?
                .into_iter()
                .map(|target| Op::BattleByEffect {
                    attacker: attacker.clone(),
                    target,
                    comparison: BattleComparison::Rules,
                })
                .collect(),
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-044",
    name: "ブレイクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::MACHINE_DRAGON],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("グラウンドラモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ウイングドラモン"),
            cost: 3,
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
                "＜Piercing＞ ＜Blocker＞",
                "≪貫通≫≪ブロッカー≫",
                "《貫通》《格擋》",
                "《贯通》《阻挡者》",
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
                "[On Play] [When Digivolving] You may suspend up to 2 Digimon or Tamers. Then, 2 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】デジモン/テイマー2体までをレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならない。",
                "【登場時】【進化時】可使至多2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】可以将最多2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态。",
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
                "[All Turns] [Once Per Turn] When any of your Digimon suspend, 1 of your Digimon with [Dracomon] or [Examon] in its text may battle 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]自分のデジモンがレストしたとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体と相手のデジモン1体でバトルできる。",
                "【雙方回合】［每回合1次］我方數碼寶貝休息時，我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【双方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以用我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon suspend, 1 of your Digimon with [Dracomon] or [Examon] in its text may battle 1 of your opponent's Digimon.",
                "【お互いのターン】[ターン1回]自分のデジモンがレストしたとき、「ドラコモン」/「エグザモン」の記述がある自分のデジモン1体と相手のデジモン1体でバトルできる。",
                "【雙方回合】［每回合1次］我方數碼寶貝休息時，我方1隻有記載「天龍獸」/「艾克薩獸」的數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【双方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以用我方1只记述有“龙仔兽”/“艾可萨兽”的数码宝贝和对方的1只数码宝贝进行战斗。",
            ),
        },
    ],
    effects: &[
        ARRIVE.at(When::OnPlay),
        ARRIVE.at(When::WhenDigivolving),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(own_suspension)),
                run: |ctx| battle(ctx, &query::BATTLE),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(own_suspension)),
                run: |ctx| battle(ctx, &query::INHERITED),
            },
        ),
    ],
    properties: &[Property::Piercing, Property::Blocker],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: Some(5),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
            AssemblySlot {
                level: Some(4),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
            AssemblySlot {
                level: Some(3),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
        ]),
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

    static GREEN5: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T541-044-GREEN5", "Source", 5)
    };
    static GROUND: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T541-044-GROUND", "グラウンドラモン", 5)
    };
    static WING: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-044-WING", "ウイングドラモン", 5)
    };
    static BLUE: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-044-BLUE", "Other", 5)
    };
    const OPPONENT: CardDef = CardDef {
        dp: CardNumber::new(3000),
        ..body("T541-044-OPP", "Opponent", 4)
    };
    static STRONG: CardDef = CardDef {
        number: "T541-044-STRONG",
        dp: CardNumber::new(14000),
        ..OPPONENT
    };
    const DRACO: CardDef = CardDef {
        dp: CardNumber::new(15000),
        ..body("T541-044-DRACO", "ドラコモン", 6)
    };
    static OTHER: CardDef = CardDef {
        number: "T541-044-OTHER",
        name: "Other",
        ..DRACO
    };
    const MARKER: CardDef = CardDef {
        ..body("T541-044-MARKER", "Marker", 3)
    };
    static TAMER_MARKER: CardDef = CardDef {
        number: "T541-044-TAMER-MARKER",
        card_type: CardType::Tamer,
        ..MARKER
    };
    static RESET: CardDef = CardDef {
        number: "T541-044-RESET",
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
                        ctx.all_digimons(Filter::any_digimon().digimon_or_tamer())
                            .into_iter()
                            .map(|iid| Op::Unsuspend { iid })
                            .collect(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T541-044-SUSPENDER",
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
                        Simultaneous::Suspend {
                            targets: ctx
                                .all_digimons(Filter::any_digimon().card_type(None).max_level(3)),
                        }
                        .into_ops(),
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
        suspend: &[crate::Iid],
        lock: &[crate::Iid],
        accept: bool,
        own: Option<crate::Iid>,
    ) {
        for _ in 0..128 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let k = d.kind.selection_kind();
            let label = d.prompt.label.as_ref().map(|t| t.en.as_ref()).unwrap_or("");
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if label.starts_with("Choose up to 2 Digimon or Tamers") {
                Answer::Iids(suspend.to_vec())
            } else if label.starts_with("Choose 2 opponent Digimon or Tamers") {
                Answer::Iids(lock.to_vec())
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if label.starts_with("Choose the opponent Digimon to battle") {
                let DecisionKind::ChooseDigimon { options, .. } = k else {
                    panic!("opponent battler selector")
                };
                Answer::Iids(vec![
                    options
                        .iter()
                        .find(|iid| **iid == 20)
                        .or_else(|| options.first())
                        .copied()
                        .unwrap(),
                ])
            } else if label.starts_with("Choose your Digimon with") {
                let DecisionKind::ChooseDigimon { options, .. } = k else {
                    panic!("own battler selector")
                };
                if let Some(iid) = own {
                    assert!(options.contains(&iid));
                    Answer::Iids(vec![iid])
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                }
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
    fn q7347_and_q7348_real_play_or_evolution_suspend_either_side_then_independently_lock_two_different_opponent_cards()
     {
        let r = Registry::new(vec![
            &CARD,
            &GREEN5,
            &MARKER,
            &TAMER_MARKER,
            &OPPONENT,
            &RESET,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for suspend in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[seat].battle = vec![
                        Instance::new(2, vec![MARKER.number.into()]),
                        Instance::new(8, vec![RESET.number.into()]),
                    ];
                    g.players[1 - seat].battle = vec![
                        Instance::new(3, vec![TAMER_MARKER.number.into()]),
                        Instance::new(4, vec![OPPONENT.number.into()]).with_suspended(true),
                        Instance::new(5, vec![TAMER_MARKER.number.into()]),
                        Instance::new(18, vec![RESET.number.into()]),
                    ];
                    let action = if evolve {
                        g.players[seat]
                            .battle
                            .push(Instance::new(1, vec![GREEN5.number.into()]));
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 1,
                        }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(action));
                    settle(
                        &mut e,
                        &r,
                        step,
                        if suspend { &[2, 3] } else { &[] },
                        &[4, 5],
                        false,
                        None,
                    );
                    for iid in [4, 5] {
                        assert!(crate::restriction_active(
                            e.committed(),
                            &r,
                            iid,
                            Restriction::Unsuspend
                        ));
                        assert_eq!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == iid)
                                .unwrap()
                                .suspended,
                            iid == 4
                        )
                    }
                    if e.committed().turn == seat {
                        let step = input(&mut e, &r, Ok(Action::Pass));
                        settle(&mut e, &r, step, &[], &[], false, None);
                    }
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 18 }));
                    settle(&mut e, &r, step, &[], &[], false, None);
                    assert!(
                        !e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 3)
                            .unwrap()
                            .suspended
                    );
                    assert!(
                        e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 4)
                            .unwrap()
                            .suspended
                    );
                    let step = input(&mut e, &r, Ok(Action::Pass));
                    settle(&mut e, &r, step, &[], &[], false, None);
                    for iid in [4, 5] {
                        assert!(!crate::restriction_active(
                            e.committed(),
                            &r,
                            iid,
                            Restriction::Unsuspend
                        ));
                    }
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 8 }));
                    settle(&mut e, &r, step, &[], &[], false, None);
                    assert!(
                        !e.committed().players[1 - seat]
                            .battle
                            .iter()
                            .find(|i| i.iid == 4)
                            .unwrap()
                            .suspended
                    );
                }
            }
        }
    }
    #[test]
    fn own_digimon_suspension_on_either_turn_lets_another_matching_digimon_battle_and_top_or_inherited_decline_preserves_opt()
     {
        let r = Registry::new(vec![
            &CARD,
            &DRACO,
            &OTHER,
            &MARKER,
            &TAMER_MARKER,
            &STRONG,
            &RESET,
            &SUSPENDER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for own_turn in [false, true] {
                for inherited in [false, true] {
                    for own_marker in [false, true] {
                        for tamer in [false, true] {
                            for accept in [false, true] {
                                let actor = if own_turn { seat } else { 1 - seat };
                                let mut g = setup(actor);
                                let stack = if inherited {
                                    vec![CARD.number.into(), OTHER.number.into()]
                                } else {
                                    vec![CARD.number.into()]
                                };
                                g.players[seat].battle = vec![
                                    Instance::new(1, vec![DRACO.number.into()]),
                                    Instance::new(9, stack),
                                ];
                                g.players[if own_marker { seat } else { 1 - seat }]
                                    .battle
                                    .push(Instance::new(
                                        2,
                                        vec![
                                            if tamer {
                                                TAMER_MARKER.number
                                            } else {
                                                MARKER.number
                                            }
                                            .into(),
                                        ],
                                    ));
                                g.players[1 - seat].battle.extend([
                                    Instance::new(20, vec![STRONG.number.into()]),
                                    Instance::new(21, vec![STRONG.number.into()]),
                                ]);
                                g.players[actor].battle.extend([
                                    Instance::new(8, vec![RESET.number.into()]),
                                    Instance::new(18, vec![SUSPENDER.number.into()]),
                                ]);
                                let mut e = Engine::new(g, &r);
                                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 18 }));
                                settle(&mut e, &r, step, &[], &[], accept, Some(1));
                                let qualifies = own_marker && !tamer;
                                assert_eq!(
                                    e.committed().players[1 - seat]
                                        .battle
                                        .iter()
                                        .filter(|i| [20, 21].contains(&i.iid))
                                        .count(),
                                    if qualifies && accept { 1 } else { 2 },
                                    "seat={seat} own_turn={own_turn} inherited={inherited} own_marker={own_marker} tamer={tamer} accept={accept}"
                                );
                                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 8 }));
                                settle(&mut e, &r, step, &[], &[], true, Some(1));
                                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 18 }));
                                settle(&mut e, &r, step, &[], &[], true, Some(1));
                                assert_eq!(
                                    e.committed().players[1 - seat]
                                        .battle
                                        .iter()
                                        .filter(|i| [20, 21].contains(&i.iid))
                                        .count(),
                                    if qualifies { 1 } else { 2 }
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn q7351_and_q7352_effect_battle_and_normal_battle_offer_one_piercing_check_even_if_the_later_deletion_is_prevented()
     {
        let protector = &crate::cards::card_ex13_043::CARD;
        let r = Registry::new(vec![&CARD, &OPPONENT, protector, &FILL, &SEC]);
        for seat in 0..2 {
            for protect in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(9, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![OPPONENT.number.into()]),
                    Instance::new(21, vec![OPPONENT.number.into()]).with_suspended(true),
                ];
                if protect {
                    g.players[1 - seat]
                        .battle
                        .push(Instance::new(30, vec![protector.number.into()]));
                }
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 9,
                        target: crate::AttackTargetData::Digimon(21),
                    }),
                );
                settle(&mut e, &r, step, &[], &[], true, Some(9));
                assert_eq!(e.committed().players[1 - seat].security.len(), 4);
                assert!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .all(|i| i.iid != 20),
                    "seat={seat} protect={protect} events={:?}",
                    e.events()
                );
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 21),
                    protect
                );
            }
        }
    }
    #[test]
    fn real_normal_green_and_red_evolution_costs_four_and_both_exact_special_names_cost_three() {
        for source in [&GREEN5, &GROUND, &WING, &BLUE] {
            let r = Registry::new(vec![&CARD, source, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![source.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                let allowed = crate::legal_actions(&g, &r)
                    .unwrap()
                    .iter()
                    .any(|a| matches!(a, Action::Digivolve { .. }));
                assert_eq!(allowed, source.number != BLUE.number);
                if allowed {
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
                    settle(&mut e, &r, step, &[], &[], false, None);
                    assert_eq!(
                        crate::memory_from(e.committed(), seat),
                        10 - if source.number == GREEN5.number { 4 } else { 3 }
                    );
                }
            }
        }
    }
    const MAT3: CardDef = CardDef {
        colors: &[Color::Yellow],
        ..body("T541-044-MAT3", "ドラコモン", 3)
    };
    const MAT4: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-044-MAT4", "エグザモン", 4)
    };
    const MAT5: CardDef = CardDef {
        colors: &[Color::Blue],
        ..body("T541-044-MAT5", "ドラコモン", 5)
    };
    static WRONG_MATERIAL: CardDef = CardDef {
        number: "T541-044-WRONG-MATERIAL",
        name: "Other",
        ..MAT5
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T541-044-WRONG-LEVEL",
        level: CardNumber::new(4),
        ..MAT5
    };
    #[test]
    fn q7353_assembly_checks_dracomon_or_examon_text_on_every_distinct_level_without_imposing_color()
     {
        for last in [&MAT5, &WRONG_MATERIAL, &WRONG_LEVEL] {
            let r = Registry::new(vec![&CARD, &MAT3, &MAT4, last, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash =
                    vec![MAT3.number.into(), MAT4.number.into(), last.number.into()];
                let action = crate::legal_actions(&g, &r)
                    .unwrap()
                    .into_iter()
                    .find(|a| matches!(a, Action::Assembly { .. }));
                assert_eq!(action.is_some(), last.number == MAT5.number);
                if let Some(action) = action {
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(action));
                    settle(&mut e, &r, step, &[], &[], false, None);
                    assert_eq!(e.committed().players[seat].battle[0].stack().len(), 4);
                    assert_eq!(crate::memory_from(e.committed(), seat), 3);
                }
            }
        }
    }
}
