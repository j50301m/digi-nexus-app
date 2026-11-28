//! BT26-033 Jupitermon / ユピテルモン — digimon; yellow / red; Lv.6; DP 13000; play cost None.
//! Form: 究極体; Attribute: ワクチン種; Traits: 神人型 / オリンポス十二神 / イリアス / TS.
//! Digivolve: [{"colors": ["yellow", "red"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 4
//! ＜Raid＞ ＜Alliance＞ ＜Engage＞ (At the end of your turn, this Digimon may attack.)[When Digivolving] Add your top security card to the hand. Then, if it's your turn, you may play or use 1 [Iliad] or [TS] trait card from your hand with the cost reduced by 5.[All Turns] When any of your [TS] trait Digimon or Tamers would leave the battle area, by placing this Digimon's top stacked card as the bottom security card, they don't leave.
//! [DUAL Effect] For each of your security cards, add 1 to this card's use cost.＜Use Req. ([TS] trait)＞ (Specified cards let you ignore color requirements.) [Main] Delete all of your opponent's Digimon with the lowest DP. Then, ＜Recovery +1＞.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.5:コスト4
//! ≪突進≫≪連携≫≪急襲≫（自分のターン終了時、このデジモンでアタックできる）【進化時】自分のセキュリティを上から1枚手札に加える。その後、自分のターンなら、自分の手札から、特徴「イリアス」/「TS」を持つカード1枚を支払うコスト-5で登場/使用できる。【お互いのターン】特徴「TS」を持つ自分のデジモン/テイマーがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚セキュリティの下に置くことで、離れない。
//! [デュアル効果] 自分のセキュリティ1枚ごとに、このカードの使用コスト+1。≪使用条件《特徴「TS」》≫（指定のカードで色条件を無視できる）【メイン】最もDPの低い相手のデジモン全てを消滅させる。その後、≪リカバリー+1≫。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.5:消耗值4《突進》《聯手》《突襲》（我方回合結束時，可使用此數碼寶貝進行攻擊）【進化時】從我方安全區最上面將1張卡片加入手牌。之後，若是我方回合，從我方手牌中，1張擁有「伊利亞斯」/「TS」特徵的卡片耗費消耗值-5即可登場/使用。【雙方回合】我方擁有「TS」特徵的數碼寶貝/馴獸師即將離開戰鬥區時，將疊放在此數碼寶貝最上面的1張卡片放置在安全區下面，即不會離開。
//! [DUAL顔色]黃/紅[DUAL消耗値]2我方安全區每有1張卡片，這張卡片的使用消耗值+1。《使用條件《「TS」特徵》》（以指定的卡片可以無視顏色條件）【主要】消滅對方全數DP值最低的數碼寶貝。之後，《復活+1》。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.5：费用4
//! 《突进》《联协》《急袭》（当我方的回合结束时，可以用此数码宝贝进行攻击）
//! 【进化时】将我方安防区最上方的1张卡牌加入手牌。此后，若在我方的回合中，则可以从我方的手牌中，以需支付的费用-5登场/使用1张拥有“伊利亚斯”/“TS”特征的卡牌。
//! 【双方的回合】当我方拥有“TS”特征的数码宝贝/驯兽师将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于安防区最下方，并使其不会离开。
//! 选项：广域神罚
//! 我方每持有1张安防卡牌，此卡牌的费用+1。
//! 《使用条件《特征“TS”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】消灭对方所有DP最低的数码宝贝。此后，《恢复+1》。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7004, Q7005, Q7006.
use crate::card_query::catalog::bt26_033 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_033::*;

fn evolve(ctx: &Ctx) -> RunResult {
    let first = ctx
        .game
        .security_len(ctx.controller)
        .checked_sub(1)
        .map(|index| Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![index],
        })
        .into_iter()
        .collect::<Vec<_>>();
    let next = |ctx: &Ctx| {
        if ctx.game.turn() != ctx.controller {
            return Ok(Outcome::Nothing);
        }
        let mut ops = vec![];
        play_or_use_discounted_step(
            ctx,
            &mut ops,
            PlayUsePermission::PlayOrUse,
            |d| query::ILIAD.matches(&d) || query::PLAY_TS.matches(&d),
            5,
            &PLAY,
        )?;
        Ok(ops_or_nothing(ops))
    };
    if first.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(first, move |ctx, _| next(ctx)))
    }
}
static LEAVERS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets = members
            .iter()
            .filter(|m| {
                m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && (d.is_digimon || d.is_tamer)
                        && d.matches_trait(&query::TS)
                })
            })
            .map(|m| m.iid.clone())
            .collect::<Vec<_>>();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&KEEP),
        payment: CostPlan::One(CostPart::FieldTopToSecurity {
            host: CostPlacementHost::This,
            bottom: true,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PROTECT: EffectStage = LEAVERS.stage();
fn dual_main(ctx: &Ctx) -> RunResult {
    let targets = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(targets.iter().map(|iid| ctx.dp(iid)));
    let victims = targets
        .into_iter()
        .filter(|iid| ctx.dp(iid).equal_to(min))
        .collect::<Vec<_>>();
    let ops = Simultaneous::Delete { targets: victims }.into_ops();
    if ops.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]));
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }))
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_TS.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-033",
    name: "ユピテルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::SHAMAN,
        TypeTrait::OLYMPOS_XII,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Raid＞ ＜Alliance＞ ＜Engage＞ (At the end of your turn, this Digimon may attack.)",
                "≪突進≫≪連携≫≪急襲≫（自分のターン終了時、このデジモンでアタックできる）",
                "《突進》《聯手》《突襲》（我方回合結束時，可使用此數碼寶貝進行攻擊）",
                "《突进》《联协》《急袭》（当我方的回合结束时，可以用此数码宝贝进行攻击）",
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
                "[When Digivolving] Add your top security card to the hand. Then, if it's your turn, you may play or use 1 [Iliad] or [TS] trait card from your hand with the cost reduced by 5.",
                "【進化時】自分のセキュリティを上から1枚手札に加える。その後、自分のターンなら、自分の手札から、特徴「イリアス」/「TS」を持つカード1枚を支払うコスト-5で登場/使用できる。",
                "【進化時】從我方安全區最上面將1張卡片加入手牌。之後，若是我方回合，從我方手牌中，1張擁有「伊利亞斯」/「TS」特徵的卡片耗費消耗值-5即可登場/使用。",
                "【进化时】将我方安防区最上方的1张卡牌加入手牌。此后，若在我方的回合中，则可以从我方的手牌中，以需支付的费用-5登场/使用1张拥有“伊利亚斯”/“TS”特征的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [TS] trait Digimon or Tamers would leave the battle area, by placing this Digimon's top stacked card as the bottom security card, they don't leave.",
                "【お互いのターン】特徴「TS」を持つ自分のデジモン/テイマーがバトルエリアを離れるとき、このデジモンに重ねられているカードを上から1枚セキュリティの下に置くことで、離れない。",
                "【雙方回合】我方擁有「TS」特徵的數碼寶貝/馴獸師即將離開戰鬥區時，將疊放在此數碼寶貝最上面的1張卡片放置在安全區下面，即不會離開。",
                "【双方的回合】当我方拥有“TS”特征的数码宝贝/驯兽师将要离开战斗区时，可将重叠在此数码宝贝最上方的1张卡牌置于安防区最下方，并使其不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "dual-main",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete all of your opponent's Digimon with the lowest DP. Then, ＜Recovery +1＞.",
                "【メイン】最もDPの低い相手のデジモン全てを消滅させる。その後、≪リカバリー+1≫。",
                "【主要】消滅對方全數DP值最低的數碼寶貝。之後，《復活+1》。",
                "【主要】消灭对方所有DP最低的数码宝贝。此后，《恢复+1》。",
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
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PROTECT,
            },
        ),
    ],
    properties: &[
        Property::Raid,
        Property::Alliance,
        Property::Engage,
        Property::ArtsDigivolve,
    ],
    use_requirement: Some(use_requirement),
    option_cost: Some(OptionCost::Everywhere(|ctx| {
        2_i32.saturating_add(ctx.game.security_len(ctx.controller).min(i32::MAX as usize) as i32)
    })),
    dual: Some(DualSide {
        name: "ワイドプラズメント",
        colors: &[Color::Yellow, Color::Red],
        use_cost: CardNumber::new(2),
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
    static FILL: CardDef = CardDef {
        number: "T538-033-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-033-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-033-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static TAMER: CardDef = CardDef {
        number: "T538-033-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(6),
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T538-033-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static MASS: CardDef = CardDef {
        number: "T538-033-MASS",
        name: "Mass",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        Simultaneous::Delete {
                            targets: vec![ctx.game.test_reference(2), ctx.game.test_reference(3)],
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T538-033-LOW",
        name: "Low",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &TAMER, &SOURCE, &MASS, &LOW,
        ])
    }
    #[test]
    fn evolution_takes_security_then_discount_plays_a_tamer() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), TAMER.number.into()];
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
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].security.len(), 4);
            assert_eq!(e.committed().players[seat].battle.len(), 2);
            assert_eq!(e.committed().memory, if seat == 0 { 5 } else { -5 });
            assert_eq!(e.committed().players[seat].hand.len(), 2);
        }
    }
    #[test]
    fn one_top_stack_payment_protects_both_ts_digimon_and_tamer() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![HOST.number.into(), CARD.number.into()]),
                Instance::new(2, vec![SOURCE.number.into()]),
                Instance::new(3, vec![TAMER.number.into()]),
            ];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![MASS.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[seat].battle.len(), 3);
            assert_eq!(
                e.committed().players[seat].battle[0].stack(),
                vec![HOST.number.to_string()]
            );
            assert_eq!(e.committed().players[seat].security.len(), 6);
            assert_eq!(e.committed().players[seat].security[0].card, CARD.number);
            assert!(e.committed().players[seat].trash.is_empty());
        }
    }
    #[test]
    fn dual_cost_reads_current_security_and_deletes_all_lowest_ties_then_recovers() {
        let r = registry();
        for seat in 0..2 {
            for security in [0, 3] {
                let mut g = setup(seat);
                g.players[seat].security = vec![SecCard::down(FILL.number.into()); security];
                g.players[seat].battle = vec![Instance::new(1, vec![TAMER.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![LOW.number.into()]),
                    Instance::new(21, vec![LOW.number.into()]),
                    Instance::new(22, vec![HOST.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::UseOption {
                        player: seat,
                        hand_idx: 0,
                    }),
                );
                finish(&mut e, &r, step, false);
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        8 - security as i32
                    } else {
                        -8 + security as i32
                    }
                );
                assert_eq!(e.committed().players[seat].security.len(), security + 1);
                assert_eq!(
                    e.committed().players[1 - seat]
                        .battle
                        .iter()
                        .map(|i| i.iid)
                        .collect::<Vec<_>>(),
                    vec![22]
                );
                assert_eq!(e.committed().players[1 - seat].trash.len(), 2);
            }
        }
    }
    static USE_OPTION: CardDef = CardDef {
        number: "T538-033-USE-OPTION",
        name: "Use partner",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(7),
        traits: &[TypeTrait::TS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static USE_DUAL: CardDef = CardDef {
        number: "T538-033-USE-DUAL",
        name: "Dual partner",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        traits: &[TypeTrait::TS],
        dual: Some(DualSide {
            name: "Dual option partner",
            colors: &[Color::Yellow],
            use_cost: CardNumber::new(6),
            option_effect: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            })],
        }),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_benefit_uses_ordinary_and_dual_option_faces_with_discounted_payment() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &SOURCE, &USE_OPTION, &USE_DUAL]);
        for seat in 0..2 {
            for dual in [false, true] {
                let partner = if dual { &USE_DUAL } else { &USE_OPTION };
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                g.players[seat].hand = vec![CARD.number.into(), partner.number.into()];
                let action = Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                };
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(action));
                finish(&mut e, &r, step, true);
                let total_paid = 4 + (if dual { 6 } else { 7 } - 5) - 1;
                assert_eq!(
                    e.committed().memory,
                    if seat == 0 {
                        10 - total_paid
                    } else {
                        -10 + total_paid
                    },
                    "actual Option-side payment then GainMemory1; no Digimon-side play cost"
                );
                assert!(
                    e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c.as_str() == partner.number),
                    "the Option completed and went to the trash"
                );
                assert!(
                    !e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == partner.number)),
                    "a DUAL benefit used its Option face"
                );
                assert!(e.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated{source,timing,..} if source.card.as_deref()==Some(partner.number) && *timing==Some(EffectTiming::Main))));
            }
        }
    }
    #[test]
    fn dynamic_dual_cost_reads_the_current_owners_security_in_all_printed_zones() {
        let r = registry();
        for seat in 0..2 {
            for security in [0, 3] {
                let mut g = setup(seat);
                g.players[seat].security = vec![SecCard::down(FILL.number.into()); security];
                g.players[1 - seat].security = vec![SecCard::down(FILL.number.into()); 1];
                for zone in [
                    CardZone::Hand,
                    CardZone::Trash,
                    CardZone::Deck,
                    CardZone::Security,
                    CardZone::Under,
                ] {
                    assert!(
                        crate::query_board(&g, seat, |b| b.option_use_cost(&r, seat, zone, &CARD))
                            .expect("cost query settles")
                            .equal_to(2 + security as i32)
                    );
                    assert!(
                        crate::query_board(&g, seat, |b| b.option_use_cost(
                            &r,
                            1 - seat,
                            zone,
                            &CARD
                        ))
                        .expect("other owner query settles")
                        .equal_to(3)
                    );
                    assert!(
                        !CARD.play_cost.exists(),
                        "the absent Digimon play cost stays absent"
                    );
                }
            }
        }
    }
    static NON_TS_TAMER: CardDef = CardDef {
        number: "T538-033-NON-TS-TAMER",
        name: "Other family Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_top_stack_protection_covers_own_and_opponent_deletions_only_for_ts_recipients() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST,
            &SOURCE,
            &TAMER,
            &MASS,
            &NON_TS_TAMER,
        ]);
        for seat in 0..2 {
            for own_actor in [false, true] {
                for ts in [false, true] {
                    let actor = if own_actor { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.players[seat].battle = vec![
                        Instance::new(1, vec![HOST.number.into(), CARD.number.into()]),
                        Instance::new(2, vec![if ts { SOURCE.number } else { FILL.number }.into()]),
                        Instance::new(
                            3,
                            vec![
                                if ts {
                                    TAMER.number
                                } else {
                                    NON_TS_TAMER.number
                                }
                                .into(),
                            ],
                        ),
                    ];
                    g.players[actor]
                        .battle
                        .push(Instance::new(20, vec![MASS.number.into()]));
                    let mut e = Engine::new(g, &r);
                    let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                    finish(&mut e, &r, step, true);
                    for iid in [2, 3] {
                        assert_eq!(
                            e.committed().players[seat]
                                .battle
                                .iter()
                                .any(|i| i.iid == iid),
                            ts
                        );
                    }
                    let carrier = e.committed().players[seat]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("protector");
                    assert_eq!(carrier.stack().len(), if ts { 1 } else { 2 });
                    assert_eq!(
                        e.committed().players[seat].security.len(),
                        if ts { 6 } else { 5 }
                    );
                    if ts {
                        assert_eq!(e.committed().players[seat].security[0].card, CARD.number);
                    }
                }
            }
        }
    }
    #[test]
    fn printed_alliance_and_raid_actually_pay_and_retarget_the_player_attack() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![CARD.number.into()]),
                Instance::new(2, vec![FILL.number.into()]),
            ];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![HOST.number.into()])];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            for _ in 0..24 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("keyword actual choice");
                let a = if d.prompt.intent == PickIntent::Block {
                    Answer::Iids(vec![])
                } else if let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind()
                {
                    Answer::Iids(vec![if options.contains(&2) { 2 } else { 20 }])
                } else if matches!(
                    d.kind.selection_kind(),
                    DecisionKind::ChoosePendingEffect { .. }
                ) {
                    Answer::Number(0)
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(
                !e.committed().players[1 - seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 20)
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("paid ally")
                    .suspended
            );
            assert!(e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::KeywordActivated {
                    keyword: Kw::Alliance,
                    ..
                }
            )));
            assert!(
                e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::AttackDeclared { switched: true, .. }))
            );
        }
    }
    #[test]
    fn printed_engage_at_real_turn_end_preserves_the_play_turn_lock() {
        let r = registry();
        for seat in 0..2 {
            for newly_played in [false, true] {
                let mut g = setup(seat);
                let mut carrier = Instance::new(1, vec![CARD.number.into()]);
                carrier.played_this_turn = newly_played;
                g.players[seat].battle = vec![carrier];
                let mut e = Engine::new(g, &r);
                let mut step = input(&mut e, &r, Ok(Action::Pass));
                if newly_played {
                    assert_eq!(
                        step,
                        StepResult::Idle,
                        "trusted new/nonRush card never offers a target"
                    );
                }
                for _ in 0..16 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("actual Engage target");
                    let a = if let DecisionKind::ChooseMode {
                        labels,
                        decline,
                        target_iids,
                    } = d.kind.selection_kind()
                    {
                        let ix = (0..labels.len())
                            .find(|ix| {
                                Some(*ix) != *decline
                                    && target_iids.get(*ix).is_none_or(Option::is_none)
                            })
                            .expect("player target");
                        Answer::Number(ix as i32)
                    } else if matches!(
                        d.kind.selection_kind(),
                        DecisionKind::ChoosePendingEffect { .. }
                    ) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle);
                assert_eq!(
                    e.committed().players[1 - seat].security.len(),
                    if newly_played { 5 } else { 4 }
                );
            }
        }
    }
}
