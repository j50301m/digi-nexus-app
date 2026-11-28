//! EX13-077 Omnimon: Merciful Mode / オメガモン：マーシフルモード — digimon; white; Lv.7; DP 16000; play cost 16.
//! Form: Mega; Attribute: Vaccine; Traits: 聖騎士型 / アドベンチャー.
//! Digivolve: [{"colors": [], "cost": 6, "level": 6}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Omnimon]: Cost 2
//! [On Play] [When Digivolving] 1 of your Digimon may attack without suspending. Then, for every 2 of your Digimon and Tamers' colors, activate 1 effect below:・This Digimon may battle 1 of your opponent's Digimon.・By returning 5 cards from your opponent's trash to the bottom of the deck, ＜Recovery +1＞.[All Turns] This Digimon gains all colors in its digivolution cards, and +1000 DP for each of your Digimon and Tamers' colors.
//! [Special Play Condition] Assembly -8: 6 [ADVENTURE] trait Digimon cards w/different colors
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「オメガモン」:コスト2
//! 【登場時】【進化時】自分のデジモン1体でレストせずアタックできる。その後、自分のデジモンとテイマーの色2色ごとに、以下の効果から1つを発揮する。・このデジモンと相手のデジモン1体でバトルできる。・相手のトラッシュ5枚をデッキの下に戻すことで、≪リカバリー+1≫。【お互いのターン】このデジモンはこのデジモンの進化元の色全てを得て、自分のデジモンとテイマーの色1色ごとに、DP+1000。
//! [特殊登場] アセンブリ-8:特徴「アドベンチャー」を持つ色の異なるデジモンカード6枚
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「奧米加獸」:消耗值2【登場時】【進化時】我方1隻數碼寶貝可以不置為休息狀態進行攻擊。之後，我方數碼寶貝和馴獸師每有2種顏色，發揮以下其中1種効果。・此數碼寶貝可以與對方1隻數碼寶貝對戰。・將5張對方廢卡區中的卡片放回卡組下面，《復活+1》。【雙方回合】此數碼寶貝獲得此數碼寶貝進化元中的全數顏色、我方數碼寶貝和馴獸師每有1種顏色，DP值+1000。集結-8:擁有「大冒險」特徵顏色不同的數碼寶貝卡6張
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“奥米加兽”：费用2
//! 【登场时】【进化时】可以不将我方的1只数码宝贝转换为休息状态而进行攻击。此后，我方的数码宝贝/驯兽师每有2种颜色，发动以下的1个效果。
//! ·可以用此数码宝贝和对方的1只数码宝贝进行战斗。
//! ·可将对方废弃区中的5张卡牌放回到其卡组最下方，并《恢复+1》。
//! 【双方的回合】此数码宝贝获得此数码宝贝进化源中的所有颜色，且我方的数码宝贝/驯兽师每有1种颜色，DP+1000。
//! 【组装-8：6张拥有“大冒险”特征且颜色不同的数码宝贝卡牌】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7468, Q7469, Q7470, Q7471, Q7472, Q7473, Q7474, Q7475, Q7476, Q7477, Q7478.
use crate::card_query::catalog::ex13_077 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_077::*;

static NEXT: EffectStage<usize> = TICK.stage();
static TICK: Capture<usize, usize> =
    Capture::new(|_, input| Ok(input.captured().checked_sub(1)), &MODE_STAGE);
static BATTLE_STEP: EffectStage<usize> = EffectStage::Then {
    run: |ctx, _| {
        let Some(attacker) = ctx
            .self_iid
            .as_ref()
            .filter(|iid| {
                ctx.game
                    .live_top(ctx.registry, iid)
                    .is_some_and(|c| c.is_digimon())
            })
            .cloned()
        else {
            return Ok(Vec::new());
        };
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon(), true, &BATTLE)?
            .into_iter()
            .map(|target| Op::BattleByEffect {
                attacker: attacker.clone(),
                target,
                comparison: BattleComparison::Rules,
            })
            .collect())
    },
    next: &NEXT,
};
static RECOVERY_STEP: EffectStage<usize> = EffectStage::Instead {
    clause: CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_COST),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: true,
            accept: |_| true,
            count: CostCardCount::Exact(5),
            auto_all: false,
            prompt: &RETURN_CARDS,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Then {
            run: |ctx, _| {
                Ok(vec![Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                }])
            },
            next: &NEXT,
        },
    },
    otherwise: &NEXT,
};
static MODE_STAGE: EffectStage<usize> = EffectStage::Choose {
    choose: |ctx, _| ctx.pick_mode_prompt(&[&BATTLE_MODE, &RECOVERY_MODE], &MODE),
    branches: &[&BATTLE_STEP, &RECOVERY_STEP],
};
static COUNT: Capture<(), usize> = Capture::new(
    |ctx, _| {
        let colors = ctx
            .game
            .battle(ctx.controller)
            .filter(|inst| {
                ctx.game
                    .live_top(ctx.registry, &inst.iid())
                    .is_some_and(|c| c.is_digimon() || c.is_tamer())
            })
            .flat_map(|inst| ctx.game.effective_colors(ctx.registry, &inst.iid()))
            .collect::<Vec<_>>();
        Ok(Some(
            crate::ColorSet::from_colors(&colors).to_colors().len() / 2,
        ))
    },
    &NEXT,
);
static COUNT_STAGE: EffectStage = COUNT.stage();
static ARRIVE: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        if ctx.game.current_attack().is_some() {
            return Ok(Vec::new());
        }
        Ok(ctx
            .pick_digimon_prompt(Filter::your_digimon(), true, &ATTACK)?
            .into_iter()
            .map(|attacker| Op::EndOfTurnAttack {
                attacker,
                suspend: false,
            })
            .collect())
    },
    next: &COUNT_STAGE,
};
static ARRIVAL: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &ARRIVE,
};

pub static CARD: CardDef = CardDef {
    number: "EX13-077",
    name: "オメガモン：マーシフルモード",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::HOLY_WARRIOR, TypeTrait::ADVENTURE],
    digivolve: &[
        DigivolveReq {
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("オメガモン"),
            cost: 2,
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
                "[On Play] [When Digivolving] 1 of your Digimon may attack without suspending. Then, for every 2 of your Digimon and Tamers' colors, activate 1 effect below:・This Digimon may battle 1 of your opponent's Digimon.・By returning 5 cards from your opponent's trash to the bottom of the deck, ＜Recovery +1＞.",
                "【登場時】【進化時】自分のデジモン1体でレストせずアタックできる。その後、自分のデジモンとテイマーの色2色ごとに、以下の効果から1つを発揮する。・このデジモンと相手のデジモン1体でバトルできる。・相手のトラッシュ5枚をデッキの下に戻すことで、≪リカバリー+1≫。",
                "【登場時】【進化時】我方1隻數碼寶貝可以不置為休息狀態進行攻擊。之後，我方數碼寶貝和馴獸師每有2種顏色，發揮以下其中1種効果。・此數碼寶貝可以與對方1隻數碼寶貝對戰。・將5張對方廢卡區中的卡片放回卡組下面，《復活+1》。",
                "【登场时】【进化时】可以不将我方的1只数码宝贝转换为休息状态而进行攻击。此后，我方的数码宝贝/驯兽师每有2种颜色，发动以下的1个效果。\n·可以用此数码宝贝和对方的1只数码宝贝进行战斗。\n·可将对方废弃区中的5张卡牌放回到其卡组最下方，并《恢复+1》。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::Persistent(0),
                PassiveEffectRef::Persistent(1),
            ],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all colors in its digivolution cards, and +1000 DP for each of your Digimon and Tamers' colors.",
                "【お互いのターン】このデジモンはこのデジモンの進化元の色全てを得て、自分のデジモンとテイマーの色1色ごとに、DP+1000。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝進化元中的全數顏色、我方數碼寶貝和馴獸師每有1種顏色，DP值+1000。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中的所有颜色，且我方的数码宝贝/驯兽师每有1种颜色，DP+1000。",
            ),
        },
    ],
    effects: &[ARRIVAL.at(When::OnPlay), ARRIVAL.at(When::WhenDigivolving)],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DigivolutionColors,
        },
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Counted {
                count: |ctx| {
                    let colors = ctx
                        .game
                        .battle(ctx.controller)
                        .filter(|inst| {
                            ctx.game
                                .live_top(ctx.registry, &inst.iid())
                                .is_some_and(|c| c.is_digimon() || c.is_tamer())
                        })
                        .flat_map(|inst| ctx.effective_colors(&inst.iid()))
                        .collect::<Vec<_>>();
                    Some(ctx.count_colors(&colors))
                },
                grants: &[CountedModifier::Dp(1000)],
            },
        },
    ],
    assembly: Some(AssemblyReq {
        discount: 8,
        distinct_names: false,
        materials: AssemblyMaterials::DifferentColors {
            count: 6,
            is: |c| c.is_digimon_card() && query::MATERIAL.matches(&c),
        },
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

    const RED6: CardDef = CardDef {
        colors: &[Color::Red],
        ..body("T541-077-RED6", "Source", 6)
    };
    static BLUE6: CardDef = CardDef {
        number: "T541-077-BLUE6",
        colors: &[Color::Blue],
        ..RED6
    };
    static YELLOW6: CardDef = CardDef {
        number: "T541-077-YELLOW6",
        colors: &[Color::Yellow],
        ..RED6
    };
    static GREEN6: CardDef = CardDef {
        number: "T541-077-GREEN6",
        colors: &[Color::Green],
        ..RED6
    };
    static BLACK6: CardDef = CardDef {
        number: "T541-077-BLACK6",
        colors: &[Color::Black],
        ..RED6
    };
    static PURPLE6: CardDef = CardDef {
        number: "T541-077-PURPLE6",
        colors: &[Color::Purple],
        ..RED6
    };
    static WHITE6: CardDef = CardDef {
        number: "T541-077-WHITE6",
        colors: &[Color::White],
        ..RED6
    };
    static COLORLESS6: CardDef = CardDef {
        number: "T541-077-COLORLESS6",
        colors: &[],
        ..RED6
    };
    static OMNIMON: CardDef = CardDef {
        number: "T541-077-OMNI",
        name: "オメガモン",
        ..RED6
    };
    static WRONG_NAME: CardDef = CardDef {
        number: "T541-077-WRONGNAME",
        name: "オメガモン（X抗体）",
        ..RED6
    };
    const RED_BLUE: CardDef = CardDef {
        colors: &[Color::Red, Color::Blue],
        ..body("T541-077-RED-BLUE", "Two colors", 3)
    };
    static TAMER_RY: CardDef = CardDef {
        number: "T541-077-TAMER-RY",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        ..RED_BLUE
    };
    static OPTION_PURPLE: CardDef = CardDef {
        number: "T541-077-OPTION",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        dp: CardNumber::ABSENT,
        ..RED_BLUE
    };
    static SMALL: CardDef = CardDef {
        play_cost: CardNumber::new(3),
        ..body("T541-077-SMALL", "Small", 3)
    };
    static HUGE: CardDef = CardDef {
        dp: CardNumber::new(30000),
        ..body("T541-077-HUGE", "Huge", 7)
    };
    static TRASH_CARD: CardDef = CardDef {
        ..body("T541-077-TRASH", "Returned card", 3)
    };
    static EGG: CardDef = CardDef {
        number: "T541-077-EGG",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    static EGG_KEEP: CardDef = CardDef {
        number: "T541-077-EGG-KEEP",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static ATTACK_LOCK: CardDef = CardDef {
        number: "T541-077-LOCK",
        card_type: CardType::Tamer,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourMatching(|c| c.is_digimon()),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Restrict(Restriction::Attack)],
            },
        }],
        ..CardDef::EMPTY
    };
    static ON_DELETE: CardDef = CardDef {
        number: "T541-077-ONDELETE",
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..RED_BLUE
    };
    fn board(seat: Pid) -> Game {
        let mut g = setup(seat);
        g.players[seat].battle = vec![
            Instance::new(1, vec![RED6.number.into()]),
            Instance::new(2, vec![RED_BLUE.number.into()]),
            Instance::new(3, vec![TAMER_RY.number.into()]),
        ];
        g.players[seat].hand = vec![CARD.number.into()];
        g
    }
    fn settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        modes: &[usize],
        attack: bool,
        battle: bool,
        pay: bool,
    ) -> usize {
        let mut index = 0;
        for _ in 0..192 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let k = d.kind.selection_kind();
            let label = d.prompt.label.as_ref().map(|t| t.en.as_ref()).unwrap_or("");
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if label.starts_with("Choose your Digimon to attack without suspending") {
                Answer::Iids(if attack { vec![2] } else { vec![] })
            } else if label.starts_with("Choose the next effect to resolve") {
                let n = modes
                    .get(index)
                    .or_else(|| modes.last())
                    .copied()
                    .unwrap_or(0);
                index += 1;
                Answer::Number(n as i32)
            } else if !battle
                && label.starts_with("Choose an opponent Digimon for this Digimon to battle")
            {
                Answer::Iids(vec![])
            } else if !pay && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !pay && matches!(k, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else if matches!(
                k,
                DecisionKind::ChoosePendingEffect { .. } | DecisionKind::ChooseReaction { .. }
            ) {
                Answer::Number(0)
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = k
            {
                Answer::Number(
                    (0..labels.len())
                        .find(|n| Some(*n) != *decline)
                        .unwrap_or(0) as i32,
                )
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = k
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&order, &order).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
        index
    }
    #[test]
    fn q7475_and_q7478_real_evolution_counts_the_own_digimon_tamer_union_including_this_new_under_color_but_not_other_zones_or_roles()
     {
        let r = Registry::new(vec![
            &CARD,
            &RED6,
            &RED_BLUE,
            &TAMER_RY,
            &OPTION_PURPLE,
            &BLACK6,
            &GREEN6,
            &TRASH_CARD,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut g = board(seat);
            g.players[seat]
                .battle
                .push(Instance::new(4, vec![OPTION_PURPLE.number.into()]).with_effect_placement());
            g.players[seat].breeding = vec![Instance::new(5, vec![GREEN6.number.into()])];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![BLACK6.number.into()])];
            g.players[1 - seat].trash = vec![TRASH_CARD.number.into(); 10];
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
            let choices = settle(&mut e, &r, step, &[1], false, false, true);
            assert_eq!(choices, 2);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4)
            );
            assert_eq!(e.committed().players[seat].breeding.len(), 1);
            assert_eq!(crate::effective_dp(e.committed(), &r, 1), 20000);
            let colors = crate::effective_colors(e.committed(), &r, 1);
            assert_eq!(colors.len(), 2);
            assert!(colors.contains(&Color::Red) && colors.contains(&Color::White));
            assert_eq!(e.committed().players[seat].security.len(), 7);
            assert_eq!(e.committed().players[seat].deck.len(), 21);
            assert!(e.committed().players[1 - seat].trash.is_empty());
        }
    }
    #[test]
    fn real_normal_evolution_accepts_any_level_six_color_and_only_exact_omnimon_has_cost_two() {
        for source in [
            &RED6,
            &BLUE6,
            &YELLOW6,
            &GREEN6,
            &BLACK6,
            &PURPLE6,
            &WHITE6,
            &COLORLESS6,
            &OMNIMON,
            &WRONG_NAME,
        ] {
            let r = Registry::new(vec![&CARD, source, &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![source.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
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
                settle(&mut e, &r, step, &[0], false, false, false);
                assert_eq!(
                    crate::memory_from(e.committed(), seat),
                    if source.number == OMNIMON.number {
                        8
                    } else {
                        4
                    }
                );
                assert_eq!(
                    e.committed().players[seat].battle[0]
                        .stack_top()
                        .unwrap()
                        .as_str(),
                    CARD.number
                );
            }
        }
    }
    #[test]
    fn the_optional_attack_never_suspends_even_a_resting_attacker_but_does_not_waive_sickness_or_known_attack_prohibition()
     {
        let r = Registry::new(vec![
            &CARD,
            &RED6,
            &RED_BLUE,
            &TAMER_RY,
            &ATTACK_LOCK,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for rested in [false, true] {
                for sick in [false, true] {
                    for locked in [false, true] {
                        for attack in [false, true] {
                            let mut g = board(seat);
                            g.players[seat].battle[1] =
                                Instance::new(2, vec![RED_BLUE.number.into()])
                                    .with_suspended(rested)
                                    .with_played_this_turn(sick);
                            if locked {
                                g.players[seat]
                                    .battle
                                    .push(Instance::new(8, vec![ATTACK_LOCK.number.into()]));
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
                            let choices = settle(&mut e, &r, step, &[0], attack, false, false);
                            assert_eq!(choices, 2);
                            assert_eq!(
                                e.committed().players[seat]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 2)
                                    .unwrap()
                                    .suspended,
                                rested
                            );
                            assert_eq!(
                                e.committed().players[1 - seat].security.len(),
                                if attack && !sick && !locked { 4 } else { 5 },
                                "seat={seat} rested={rested} sick={sick} locked={locked} attack={attack}; {:?}",
                                e.events()
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn q7470_and_q7471_each_recovery_pays_exactly_five_and_routes_eggs_to_the_egg_deck_without_partial_payment()
     {
        let r = Registry::new(vec![
            &CARD,
            &RED6,
            &RED_BLUE,
            &TAMER_RY,
            &TRASH_CARD,
            &EGG,
            &EGG_KEEP,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for count in [0, 4, 5, 9, 10] {
                for pay in [false, true] {
                    let mut g = board(seat);
                    g.players[1 - seat].trash = (0..count)
                        .map(|n| {
                            if n % 2 == 0 {
                                EGG.number
                            } else {
                                TRASH_CARD.number
                            }
                            .into()
                        })
                        .collect();
                    g.players[1 - seat].egg_deck = vec![EGG_KEEP.number.into()];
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
                    let choices = settle(&mut e, &r, step, &[1], false, false, pay);
                    assert_eq!(choices, 2);
                    let recovery = if pay { (count / 5).min(2) } else { 0 };
                    let returned: usize = 5 * recovery;
                    let eggs = returned.div_ceil(2);
                    assert_eq!(e.committed().players[seat].security.len(), 5 + recovery);
                    assert_eq!(
                        e.committed().players[1 - seat].trash.len(),
                        count - returned
                    );
                    assert_eq!(e.committed().players[1 - seat].egg_deck.len(), 1 + eggs);
                    assert_eq!(
                        e.committed().players[1 - seat].deck.len(),
                        24 + returned - eggs
                    );
                    assert!(
                        e.committed().players[1 - seat]
                            .deck
                            .iter()
                            .take(returned - eggs)
                            .all(|c| c.as_str() == TRASH_CARD.number)
                    );
                }
            }
        }
    }
    #[test]
    fn q7472_q7473_and_q7476_choose_each_mode_after_the_previous_resolves_and_returning_the_deleted_card_cancels_its_pending_effect()
     {
        let r = Registry::new(vec![
            &CARD,
            &RED6,
            &RED_BLUE,
            &TAMER_RY,
            &ON_DELETE,
            &TRASH_CARD,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for modes in [
                &[0usize, 1][..],
                &[1usize, 0][..],
                &[0usize, 0][..],
                &[1usize, 1][..],
            ] {
                for pay in [false, true] {
                    let mut g = board(seat);
                    g.players[1 - seat].battle = vec![
                        Instance::new(20, vec![ON_DELETE.number.into()]),
                        Instance::new(21, vec![ON_DELETE.number.into()]),
                    ];
                    g.players[1 - seat].trash = vec![TRASH_CARD.number.into(); 4];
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
                    assert_eq!(settle(&mut e, &r, step, modes, false, true, pay), 2);
                    let battles = modes.iter().filter(|n| **n == 0).count();
                    let recovered = pay && modes == [0usize, 1];
                    assert_eq!(e.committed().players[1 - seat].battle.len(), 2 - battles);
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        5 + usize::from(recovered)
                    );
                    assert_eq!(
                        e.committed().players[1 - seat].hand.len(),
                        battles - usize::from(recovered)
                    );
                    assert_eq!(
                        e.committed().players[1 - seat].trash.len(),
                        if recovered { 0 } else { 4 + battles }
                    );
                }
            }
        }
    }
    #[test]
    fn q7474_the_initial_color_quota_survives_the_source_losing_its_first_battle() {
        let r = Registry::new(vec![
            &CARD,
            &RED6,
            &BLUE6,
            &YELLOW6,
            &GREEN6,
            &BLACK6,
            &TAMER_RY,
            &HUGE,
            &TRASH_CARD,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(
                    1,
                    vec![
                        BLUE6.number.into(),
                        YELLOW6.number.into(),
                        GREEN6.number.into(),
                        BLACK6.number.into(),
                        RED6.number.into(),
                    ],
                ),
                Instance::new(3, vec![TAMER_RY.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HUGE.number.into()])];
            g.players[1 - seat].trash = vec![TRASH_CARD.number.into(); 10];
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
            assert_eq!(settle(&mut e, &r, step, &[0, 1, 1], false, true, true), 3);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .all(|i| i.iid != 1)
            );
            assert_eq!(e.committed().players[seat].security.len(), 7);
            assert!(e.committed().players[1 - seat].trash.is_empty());
        }
    }
    const fn material(number: &'static str, colors: &'static [Color]) -> CardDef {
        CardDef {
            number,
            name: "Adventure material",
            card_type: CardType::Digimon,
            colors,
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            traits: &[TypeTrait::ADVENTURE],
            ..CardDef::EMPTY
        }
    }
    const MAT0: CardDef = material("T541-077-MAT0", &[Color::Red, Color::Blue]);
    static ONLY_RED: CardDef = CardDef {
        number: "T541-077-ONLYRED",
        colors: &[Color::Red],
        ..MAT0
    };
    static MAT1: CardDef = material("T541-077-MAT1", &[Color::Red]);
    static MAT2: CardDef = material("T541-077-MAT2", &[Color::Yellow]);
    static MAT3: CardDef = material("T541-077-MAT3", &[Color::Green]);
    static MAT4: CardDef = material("T541-077-MAT4", &[Color::Black]);
    const MAT5: CardDef = material("T541-077-MAT5", &[Color::Purple]);
    static WRONG_TRAIT: CardDef = CardDef {
        number: "T541-077-WRONGTRAIT",
        traits: &[],
        ..MAT5
    };
    static TAMER_MATERIAL: CardDef = CardDef {
        number: "T541-077-TAMERMAT",
        card_type: CardType::Tamer,
        ..MAT5
    };
    static NO_COLOR: CardDef = CardDef {
        number: "T541-077-NOCOLOR",
        colors: &[],
        ..MAT5
    };
    #[test]
    fn real_assembly_uses_six_adventure_digimon_with_an_injective_color_assignment_and_all_under_colors_then_power_this_card()
     {
        for first in [&MAT0, &ONLY_RED] {
            for last in [&MAT5, &WRONG_TRAIT, &TAMER_MATERIAL, &NO_COLOR] {
                let r = Registry::new(vec![
                    &CARD, first, &MAT1, &MAT2, &MAT3, &MAT4, last, &FILL, &SEC,
                ]);
                for seat in 0..2 {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[seat].trash = [
                        first.number,
                        MAT1.number,
                        MAT2.number,
                        MAT3.number,
                        MAT4.number,
                        last.number,
                    ]
                    .into_iter()
                    .map(Into::into)
                    .collect();
                    let action = crate::legal_actions(&g, &r)
                        .unwrap()
                        .into_iter()
                        .find(|a| matches!(a, Action::Assembly { .. }));
                    assert_eq!(
                        action.is_some(),
                        first.number == MAT0.number && last.number == MAT5.number
                    );
                    if let Some(action) = action {
                        let mut e = Engine::new(g, &r);
                        let step = input(&mut e, &r, Ok(action));
                        assert_eq!(settle(&mut e, &r, step, &[0], false, false, false), 3);
                        let host = &e.committed().players[seat].battle[0];
                        assert_eq!(host.stack().len(), 7);
                        assert_eq!(crate::memory_from(e.committed(), seat), 2);
                        assert_eq!(crate::effective_dp(e.committed(), &r, host.iid), 23000);
                        assert_eq!(
                            crate::effective_colors(e.committed(), &r, host.iid).len(),
                            7
                        );
                    }
                }
            }
        }
    }
    static PLAY_OTHER: CardDef = CardDef {
        number: "T541-077-PLAY-OTHER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                        player: 1 - ctx.controller,
                        zone: Zone::Hand,
                        index: 0,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_paid_play_and_an_opponent_turn_free_play_run_the_same_whole_effect_but_never_attack_on_the_opponents_turn()
     {
        let r = Registry::new(vec![
            &CARD,
            &RED6,
            &RED_BLUE,
            &TAMER_RY,
            &PLAY_OTHER,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for own in [false, true] {
                let mut g = board(seat);
                if !own {
                    g.turn = 1 - seat;
                    g.memory = if g.turn == 0 { 10 } else { -10 };
                    g.players[1 - seat].battle =
                        vec![Instance::new(20, vec![PLAY_OTHER.number.into()])];
                }
                let action = if own {
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }
                } else {
                    Action::ActivateMain { iid: 20 }
                };
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(action));
                assert_eq!(settle(&mut e, &r, step, &[0], !own, false, false), 2);
                let host = e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(|c| c.as_str()) == Some(CARD.number))
                    .unwrap();
                assert_eq!(crate::effective_dp(e.committed(), &r, host.iid), 20000);
                assert!(
                    !e.events()
                        .iter()
                        .any(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
                );
                assert_eq!(e.committed().players[1 - seat].security.len(), 5);
            }
        }
    }

    static INSTANT: PromptRef = PromptRef::new(
        "Play a new Digimon to prevent this deletion?",
        "新たなデジモンを登場させ、消滅を防ぐ？",
        "要登場新數碼寶貝，防止此消滅嗎？",
        "是否登场新的数码宝贝以防止此次消灭？",
    );
    static IMMEDIATE: CardDef = CardDef {
        number: "T541-077-IMMEDIATE",
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Immune(Immunity::OpponentAllEffects)],
            },
        }],
        effects: &[Effect::new(
            When::WouldBeDeleted,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    if ctx.game.own_hand().is_empty() || !ctx.activation_gate(&INSTANT)? {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Prevent(PendingReplacement {
                        cost_sequence: vec![Op::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Hand,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        }],
                        replace: Replace::PreventLeave,
                    }))
                },
            },
        )],
        ..RED_BLUE
    };
    #[test]
    fn the_next_battle_choice_can_target_a_new_opponent_from_an_immediate_effect_and_effect_immunity_does_not_prevent_battle()
     {
        let r = Registry::new(vec![
            &CARD, &RED6, &RED_BLUE, &TAMER_RY, &IMMEDIATE, &SMALL, &FILL, &SEC,
        ]);
        for seat in 0..2 {
            let mut g = board(seat);
            g.players[1 - seat].battle = vec![Instance::new(20, vec![IMMEDIATE.number.into()])];
            g.players[1 - seat].hand = vec![SMALL.number.into()];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            let mut mode = 0;
            let mut battle = 0;
            let mut new_target = None;
            for _ in 0..192 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let k = d.kind.selection_kind();
                let label = d.prompt.label.as_ref().map(|t| t.en.as_ref()).unwrap_or("");
                let choice = if d.prompt.intent == PickIntent::Block
                    || label.starts_with("Choose your Digimon to attack without suspending")
                {
                    Answer::Iids(vec![])
                } else if label.starts_with("Choose the next effect to resolve") {
                    mode += 1;
                    Answer::Number(0)
                } else if label.starts_with("Choose an opponent Digimon for this Digimon to battle")
                {
                    let DecisionKind::ChooseDigimon { options, .. } = k else {
                        panic!("battle selector")
                    };
                    let target = if battle == 0 {
                        20
                    } else {
                        let iid = options.iter().find(|iid| **iid != 20).copied().expect(
                            "the newly played Digimon is available to the next battle choice",
                        );
                        new_target = Some(iid);
                        iid
                    };
                    battle += 1;
                    Answer::Iids(vec![target])
                } else if matches!(
                    k,
                    DecisionKind::ChoosePendingEffect { .. } | DecisionKind::ChooseReaction { .. }
                ) {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, choice);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!((mode, battle), (2, 2));
            let target = new_target.unwrap();
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert!(
                e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .all(|i| i.iid != target)
            );
            assert_eq!(e.committed().players[1 - seat].battle.len(), 1);
            assert!(e.committed().players[1 - seat].hand.is_empty());
            assert!(
                e.committed().players[1 - seat]
                    .trash
                    .iter()
                    .any(|c| c.as_str() == SMALL.number)
            );
        }
    }
}
