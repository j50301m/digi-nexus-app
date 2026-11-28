//! EX13-043 Leopardmon / ドゥフトモン — digimon; green; Lv.6; DP 12000; play cost 12.
//! Form: Mega; Attribute: Data; Traits: 聖騎士型 / ロイヤルナイツ.
//! Digivolve: [{"colors": ["green"], "cost": 3, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Leopardmon: Leopard Mode]: Cost 1
//! [On Play] [When Digivolving] You may suspend 1 Digimon. Then, you may return 1 of your opponent's lowest DP Digimon to the bottom of the deck.[When Digivolving] [When Attacking] [Once Per Turn] You may play or use 1 [Mammal], [Beast], [Beastkin] or [Royal Knight] trait card from your hand with the cost reduced by 4. For each suspended Digimon, further reduce it by 1.[All Turns] [Once Per Turn] When any of your suspended Digimon would leave the battle area other than by your effects, by unsuspending 1 of your Digimon, they don't leave.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all green w/[Mammal]/[Beast]/[Beastkin] trait
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「ドゥフトモン：レオパルドモード」:コスト1
//! 【登場時】【進化時】デジモン1体をレストできる。その後、最もDPの低い相手のデジモン1体をデッキの下に戻せる。【進化時】【アタック時】[ターン1回]自分の手札から、特徴「哺乳類型」/「獣型」/「獣人型」/「ロイヤルナイツ」を持つカード1枚を支払うコスト-4で登場/使用できる。レスト状態のデジモン1体ごとに、この効果で支払うコスト-1。【お互いのターン】[ターン1回]レスト状態の自分のデジモンが自分の効果以外でバトルエリアを離れるとき、自分のデジモン1体をアクティブにすることで、離れない。
//! [特殊登場] アセンブリ-5:特徴「哺乳類型」/「獣型」/「獣人型」を持つ緑の、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「芳香獸：豹型態」:消耗值1【登場時】【進化時】1隻數碼寶貝可以休息。之後，可將對方1隻DP值最低的數碼寶貝放回卡組下面。【進化時】【攻擊時】［每回合1次］從我方手牌中，1張擁有「哺乳類型」/「獸型」/「獸人型」/「皇家騎士」特徵的卡片耗費消耗值-4即可登場/使用。每有1隻休息狀態的數碼寶貝，以此效果耗費的消耗值-1。【雙方回合】［每回合1次］我方休息狀態的數碼寶貝因我方效果以外的原因即將離開戰鬥區時，將我方1隻數碼寶貝置為活動狀態，即不會離開。集結-5:擁有「哺乳類型」/「獸型」/「獸人型」/「皇家騎士」特徵綠色Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“芳香兽：豹式形态”：费用1
//! 【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，可以将对方1只DP最低的数码宝贝放回到其卡组最下方。
//! 【进化时】【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-4登场/使用1张拥有“哺乳类型”/“兽型”/“兽人型”/“皇家骑士”特征的卡牌。场上每存在1只休息状态的数码宝贝，因此效果需支付的费用再-1。
//! 【双方的回合】[每回合1次]当我方休息状态的数码宝贝因我方效果以外的方式将要离开战斗区时，可将我方的1只数码宝贝转换为活跃状态，并使其不会离开。
//! 【组装-5：拥有“哺乳类型”/“兽型”/“兽人型”特征的绿色，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7341, Q7342, Q7343, Q7344.
//! Q7343: Each Assembly material is green and Mammal, Beast or Beastkin; Royal Knight alone is insufficient.
use crate::card_query::catalog::ex13_043 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_043::*;

fn bottom(ctx: &Ctx) -> RunResult {
    let candidates = ctx.all_digimons(Filter::opponent_digimon());
    let minimum = CardNumber::lowest(candidates.iter().map(|iid| ctx.dp(iid)));
    let targets = candidates
        .into_iter()
        .filter(|iid| ctx.dp(iid).equal_to(minimum))
        .collect();
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(targets, 0, 1, &BOTTOM)?
            .into_iter()
            .map(|iid| Op::ReturnToDeckBottom { iid, top: false })
            .collect(),
    ))
}
fn suspend(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::any_digimon(), true, &SUSPEND)? else {
        return bottom(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid }],
        |ctx, _| bottom(ctx),
    ))
}
static ARRIVE: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| suspend(ctx),
};
static PLAY: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| {
        let suspended = ctx
            .all_digimons(Filter::any_digimon().suspended(true))
            .len()
            .min((i32::MAX - 4) as usize) as i32;
        let mut ops = Vec::new();
        common::gated_play_or_use_discounted(
            ctx,
            &mut ops,
            common::PlayUsePermission::PlayOrUse,
            |c| {
                query::MAMMAL.matches(&c)
                    || query::BEAST.matches(&c)
                    || query::BEASTKIN.matches(&c)
                    || query::ROYAL.matches(&c)
            },
            4 + suspended,
            &PLAY_CARD,
            &PLAY_CARD,
        )?;
        Ok(ops_or_nothing(ops))
    },
};
static PROTECTED: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets = members
            .iter()
            .filter(|m| {
                m.by_player != Some(ctx.controller)
                    && m.facts.as_ref().is_some_and(|f| {
                        f.owner == ctx.controller && f.is_digimon && f.suspended == Some(true)
                    })
            })
            .map(|m| m.iid.clone())
            .collect::<Vec<_>>();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::UnsuspendTogether {
            subjects: &[CostPlacementHost::Field {
                candidates: |ctx| ctx.all_digimons(Filter::your_digimon().suspended(true)),
                prompt: &READY,
                auto_single: false,
            }],
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT: EffectStage = PROTECTED.stage();

pub static CARD: CardDef = CardDef {
    number: "EX13-043",
    name: "ドゥフトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ROYAL_KNIGHT],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ドゥフトモン：レオパルドモード"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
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
                "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, you may return 1 of your opponent's lowest DP Digimon to the bottom of the deck.",
                "【登場時】【進化時】デジモン1体をレストできる。その後、最もDPの低い相手のデジモン1体をデッキの下に戻せる。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。之後，可將對方1隻DP值最低的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，可以将对方1只DP最低的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play or use 1 [Mammal], [Beast], [Beastkin] or [Royal Knight] trait card from your hand with the cost reduced by 4. For each suspended Digimon, further reduce it by 1.",
                "【進化時】【アタック時】[ターン1回]自分の手札から、特徴「哺乳類型」/「獣型」/「獣人型」/「ロイヤルナイツ」を持つカード1枚を支払うコスト-4で登場/使用できる。レスト状態のデジモン1体ごとに、この効果で支払うコスト-1。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中，1張擁有「哺乳類型」/「獸型」/「獸人型」/「皇家騎士」特徵的卡片耗費消耗值-4即可登場/使用。每有1隻休息狀態的數碼寶貝，以此效果耗費的消耗值-1。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌中，以需支付的费用-4登场/使用1张拥有“哺乳类型”/“兽型”/“兽人型”/“皇家骑士”特征的卡牌。场上每存在1只休息状态的数码宝贝，因此效果需支付的费用再-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your suspended Digimon would leave the battle area other than by your effects, by unsuspending 1 of your Digimon, they don't leave.",
                "【お互いのターン】[ターン1回]レスト状態の自分のデジモンが自分の効果以外でバトルエリアを離れるとき、自分のデジモン1体をアクティブにすることで、離れない。",
                "【雙方回合】［每回合1次］我方休息狀態的數碼寶貝因我方效果以外的原因即將離開戰鬥區時，將我方1隻數碼寶貝置為活動狀態，即不會離開。",
                "【双方的回合】[每回合1次]当我方休息状态的数码宝贝因我方效果以外的方式将要离开战斗区时，可将我方的1只数码宝贝转换为活跃状态，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        ARRIVE.at(When::OnPlay),
        ARRIVE.at(When::WhenDigivolving),
        PLAY.at(When::WhenDigivolving),
        PLAY.at(When::WhenAttacking),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT,
            },
        ),
    ],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: Some(5),
                count: 1,
                is: |c| {
                    c.has_color(Color::Green)
                        && (query::ASSEMBLY_MAMMAL.matches(&c)
                            || query::ASSEMBLY_BEAST.matches(&c)
                            || query::ASSEMBLY_BEASTKIN.matches(&c))
                },
            },
            AssemblySlot {
                level: Some(4),
                count: 1,
                is: |c| {
                    c.has_color(Color::Green)
                        && (query::ASSEMBLY_MAMMAL.matches(&c)
                            || query::ASSEMBLY_BEAST.matches(&c)
                            || query::ASSEMBLY_BEASTKIN.matches(&c))
                },
            },
            AssemblySlot {
                level: Some(3),
                count: 1,
                is: |c| {
                    c.has_color(Color::Green)
                        && (query::ASSEMBLY_MAMMAL.matches(&c)
                            || query::ASSEMBLY_BEAST.matches(&c)
                            || query::ASSEMBLY_BEASTKIN.matches(&c))
                },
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

    const GREEN5: CardDef = CardDef {
        colors: &[Color::Green],
        ..body("T541-043-GREEN5", "Source", 5)
    };
    static MODE: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T541-043-MODE", "ドゥフトモン：レオパルドモード", 6)
    };
    static LOW: CardDef = CardDef {
        dp: CardNumber::new(1000),
        ..body("T541-043-LOW", "Low", 4)
    };
    static HIGH: CardDef = CardDef {
        dp: CardNumber::new(6000),
        ..body("T541-043-HIGH", "High", 4)
    };
    static NO_DP: CardDef = CardDef {
        dp: CardNumber::ABSENT,
        ..body("T541-043-NODP", "No DP", 4)
    };
    fn settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        suspend: Option<crate::Iid>,
        bottom: bool,
        accept: bool,
    ) {
        for _ in 0..96 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let k = d.kind.selection_kind();
            let label = d.prompt.label.as_ref().map(|t| t.en.as_ref()).unwrap_or("");
            let selection = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if label.starts_with("Choose 1 Digimon to suspend") {
                Answer::Iids(suspend.into_iter().collect())
            } else if !bottom && label.starts_with("Choose 1 opponent Digimon with the lowest DP") {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChoosePendingEffect { options } = k {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if let DecisionKind::ChooseReaction { options } = k {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(k, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, selection);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }
    #[test]
    fn actual_play_and_digivolution_can_suspend_either_side_then_independently_return_a_current_lowest_dp_digimon()
     {
        let r = Registry::new(vec![&CARD, &GREEN5, &LOW, &HIGH, &NO_DP, &FILL, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for choice in [None, Some(2), Some(3)] {
                    for bottom in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].hand = vec![CARD.number.into()];
                        g.players[seat].battle = vec![Instance::new(2, vec![HIGH.number.into()])];
                        g.players[1 - seat].battle = vec![
                            Instance::new(3, vec![LOW.number.into()]),
                            Instance::new(4, vec![LOW.number.into()]),
                            Instance::new(5, vec![HIGH.number.into()]),
                            Instance::new(6, vec![NO_DP.number.into()]),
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
                        settle(&mut e, &r, step, choice, bottom, true);
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid == 2)
                                .unwrap()
                                .suspended,
                            choice == Some(2)
                        );
                        assert_eq!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 3),
                            !bottom
                        );
                        assert!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 4)
                        );
                        assert!(
                            e.committed().players[1 - seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 5)
                        );
                        assert!(e.events().iter().any(|event|matches!(event,ClientEvent::LeftField{card,reason:Some(LeaveReason::DigimonWithoutDp),to:Zone::Trash,..}if card.iid==Some(6))),"a DP-less Digimon is rule-trashed, never returned as the lowest DP target");
                        if bottom {
                            assert_eq!(
                                e.committed().players[1 - seat]
                                    .deck
                                    .first()
                                    .unwrap()
                                    .as_str(),
                                LOW.number
                            )
                        }
                    }
                }
            }
        }
    }
    const ROYAL: CardDef = CardDef {
        play_cost: CardNumber::new(8),
        traits: &[TypeTrait::ROYAL_KNIGHT],
        ..body("T541-043-ROYAL", "Royal", 3)
    };
    static MAMMAL: CardDef = CardDef {
        number: "T541-043-MAMMAL",
        traits: &[TypeTrait::MAMMAL],
        ..ROYAL
    };
    static BEAST: CardDef = CardDef {
        number: "T541-043-BEAST",
        traits: &[TypeTrait::BEAST],
        ..ROYAL
    };
    static BEASTKIN: CardDef = CardDef {
        number: "T541-043-BEASTKIN",
        traits: &[TypeTrait::BEASTKIN],
        ..ROYAL
    };
    static WRONG: CardDef = CardDef {
        number: "T541-043-WRONG",
        traits: &[],
        ..ROYAL
    };
    static TAMER: CardDef = CardDef {
        number: "T541-043-TAMER",
        card_type: CardType::Tamer,
        ..ROYAL
    };
    const OPTION: CardDef = CardDef {
        number: "T541-043-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Green],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..ROYAL
    };
    static WRONG_COLOR: CardDef = CardDef {
        number: "T541-043-WRONG-COLOR",
        colors: &[Color::Red],
        ..OPTION
    };
    #[test]
    fn real_attack_play_or_use_discount_counts_all_suspended_digimon_but_never_tamers_and_keeps_option_colors()
     {
        for candidate in [
            &ROYAL,
            &MAMMAL,
            &BEAST,
            &BEASTKIN,
            &WRONG,
            &TAMER,
            &OPTION,
            &WRONG_COLOR,
        ] {
            let r = Registry::new(vec![&CARD, candidate, &LOW, &HIGH, &FILL, &SEC]);
            for seat in 0..2 {
                for extra in 0..=3 {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![CARD.number.into()]),
                            Instance::new(8, vec![SEC.number.into()]).with_suspended(true),
                        ];
                        g.players[1 - seat].battle =
                            vec![Instance::new(9, vec![SEC.number.into()]).with_suspended(true)];
                        for n in 0..extra {
                            g.players[if n % 2 == 0 { seat } else { 1 - seat }]
                                .battle
                                .push(
                                    Instance::new(20 + n, vec![HIGH.number.into()])
                                        .with_suspended(true),
                                );
                        }
                        g.players[seat].hand = vec![candidate.number.into()];
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::Attack {
                                attacker: 1,
                                target: crate::AttackTargetData::Player,
                            }),
                        );
                        settle(&mut e, &r, step, None, true, accept);
                        let played = accept
                            && candidate.number != WRONG.number
                            && candidate.number != WRONG_COLOR.number;
                        assert_eq!(
                            crate::memory_from(e.committed(), seat),
                            10 - if played { 3 - extra as i32 } else { 0 },
                            "{} seat={seat} extra={extra} accept={accept}",
                            candidate.number
                        );
                        assert_eq!(
                            e.committed().players[seat]
                                .hand
                                .iter()
                                .any(|c| c.as_str() == candidate.number),
                            !played
                        );
                        if played && candidate.card_type == CardType::Option {
                            assert_eq!(e.committed().players[seat].deck.len(), 23);
                            assert_eq!(
                                e.committed().players[seat].trash.last().unwrap().as_str(),
                                candidate.number
                            )
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn real_evolution_and_attack_share_the_same_once_per_turn_box_and_special_mode_costs_one() {
        for source in [&GREEN5, &MODE] {
            let r = Registry::new(vec![&CARD, source, &ROYAL, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![source.number.into()])];
                g.players[seat].hand =
                    vec![CARD.number.into(), ROYAL.number.into(), ROYAL.number.into()];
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
                settle(&mut e, &r, step, None, true, true);
                assert_eq!(
                    crate::memory_from(e.committed(), seat),
                    10 - if source.number == MODE.number { 1 } else { 3 } - 4
                );
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                settle(&mut e, &r, step, None, true, true);
                assert_eq!(e.committed().players[seat].battle.len(), 2);
                assert_eq!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .filter(|c| c.as_str() == ROYAL.number)
                        .count(),
                    1
                );
            }
        }
    }
    static BATCH: CardDef = CardDef {
        number: "T541-043-BATCH",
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
                        Simultaneous::ReturnToHand {
                            targets: ctx
                                .all_digimons(Filter::any_digimon().min_level(4).max_level(4)),
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BLOCKED: CardDef = CardDef {
        number: "T541-043-BLOCKED",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|c| c.is_digimon()),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Unsuspend)],
            },
        }],
        ..GREEN5
    };
    #[test]
    fn frozen_suspended_batch_uses_live_payment_on_either_turn_and_rejects_own_effects_or_unpayable_costs()
     {
        for seat in 0..2 {
            for own_cause in [false, true] {
                for accept in [false, true] {
                    for blocked in [false, true] {
                        let r =
                            Registry::new(vec![&CARD, &HIGH, &LOW, &BATCH, &BLOCKED, &FILL, &SEC]);
                        let actor = if own_cause { seat } else { 1 - seat };
                        let mut g = setup(actor);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![HIGH.number.into()]).with_suspended(true),
                            Instance::new(2, vec![LOW.number.into()]),
                            Instance::new(9, vec![CARD.number.into()]),
                        ];
                        if blocked {
                            g.players[seat]
                                .battle
                                .push(Instance::new(8, vec![BLOCKED.number.into()]));
                        }
                        g.players[actor]
                            .battle
                            .push(Instance::new(20, vec![BATCH.number.into()]));
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                        settle(&mut e, &r, step, None, true, accept);
                        let kept = !own_cause && accept && !blocked;
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == 1),
                            kept
                        );
                        assert!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .all(|i| i.iid != 2)
                        );
                        if kept {
                            assert!(
                                !e.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 1)
                                    .unwrap()
                                    .suspended
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn q7342_two_formal_sources_still_pay_after_the_first_readies_the_original_subject() {
        let r = Registry::new(vec![&CARD, &HIGH, &GREEN5, &BATCH, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![HIGH.number.into()]).with_suspended(true),
                Instance::new(2, vec![GREEN5.number.into()]).with_suspended(true),
                Instance::new(10, vec![CARD.number.into()]),
                Instance::new(11, vec![CARD.number.into()]),
            ];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![BATCH.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            settle(&mut e, &r, step, None, true, true);
            for iid in [1, 2] {
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .unwrap()
                        .suspended
                )
            }
            assert!(e.committed().players[seat].hand.is_empty());
        }
    }
    const MAT3: CardDef = CardDef {
        colors: &[Color::Green],
        traits: &[TypeTrait::MAMMAL],
        ..body("T541-043-MAT3", "Mammal", 3)
    };
    const MAT4: CardDef = CardDef {
        colors: &[Color::Green],
        traits: &[TypeTrait::BEAST],
        ..body("T541-043-MAT4", "Beast", 4)
    };
    const MAT5: CardDef = CardDef {
        colors: &[Color::Green],
        traits: &[TypeTrait::BEASTKIN],
        ..body("T541-043-MAT5", "Beastkin", 5)
    };
    static ROYAL_ONLY: CardDef = CardDef {
        number: "T541-043-ROYALONLY",
        traits: &[TypeTrait::ROYAL_KNIGHT],
        ..MAT5
    };
    static RED_MATERIAL: CardDef = CardDef {
        number: "T541-043-RED-MAT",
        colors: &[Color::Red],
        ..MAT5
    };
    static WRONG_LEVEL: CardDef = CardDef {
        number: "T541-043-WRONG-LEVEL",
        level: CardNumber::new(4),
        ..MAT5
    };
    #[test]
    fn q7343_each_green_assembly_level_requires_mammal_beast_or_beastkin_and_royal_knight_alone_is_insufficient()
     {
        for last in [&MAT5, &ROYAL_ONLY, &RED_MATERIAL, &WRONG_LEVEL] {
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
                    settle(&mut e, &r, step, None, false, false);
                    assert_eq!(e.committed().players[seat].battle[0].stack().len(), 4);
                    assert_eq!(crate::memory_from(e.committed(), seat), 3);
                }
            }
        }
    }
}
