//! BT26-041 Hudiemon / フーディエモン — digimon; green / yellow; Lv.4; DP 5000; play cost 4.
//! Form: 成熟期; Attribute: フリー; Traits: 昆虫型 / NSp.
//! Digivolve: [{"colors": ["green", "yellow"], "cost": 3, "level": 3}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.3 w/[Larva]/[Insectoid]/[NSp] trait: Cost 2
//! [On Play] [When Digivolving] Add your top security card to the hand and ＜Recovery +1＞. Then, you may suspend 1 Digimon.
//! inherited_effect (en): [Your Turn] [Once Per Turn] When this Digimon wins a battle, gain 1 memory.
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「幼虫型」/「昆虫型」/「NSp」を持つLv.3:コスト2
//! 【登場時】【進化時】自分のセキュリティを上から1枚手札に加え、≪リカバリー+1≫。その後、デジモン1体をレストできる。
//! inherited_effect (ja): 【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、メモリー+1。
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「幼蟲型」/「昆蟲型」/「NSp」特徵Lv.3:消耗值2【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌，《復活+1》。之後，可使1隻數碼寶貝休息。
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，記憶體+1。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“幼虫型”/“昆虫型”/“NSp”特征的Lv.3：费用2
//! 【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌，并《恢复+1》。此后，可以将1只数码宝贝转换为休息状态。
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，内存值+1。
//! security_effect (zh-Hans): none
//! Q&A: Q7024, Q7025, Q7026, Q7027, Q7028, Q7029, Q7030.
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_041::*;
fn suspend(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_from_iids_or_none_prompt(ctx.all_digimons(Filter::any_digimon()), 1, &SUSPEND)?
            .into_iter()
            .map(|iid| Op::Suspend { iid })
            .collect(),
    ))
}
fn recover(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| suspend(ctx),
    ))
}
fn main(ctx: &Ctx) -> RunResult {
    let take = ctx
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
    if take.is_empty() {
        recover(ctx)
    } else {
        Ok(Outcome::then_sequence(take, |ctx, _| recover(ctx)))
    }
}
fn gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT26-041",
    name: "フーディエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    form: Form::Champion,
    attribute: Attribute::Free,
    traits: &[TypeTrait::INSECTOID, TypeTrait::NSP],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["幼虫型"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["昆虫型"],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["NSp"],
            level: Some(3),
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
                "[On Play] [When Digivolving] Add your top security card to the hand and ＜Recovery +1＞. Then, you may suspend 1 Digimon.",
                "【登場時】【進化時】自分のセキュリティを上から1枚手札に加え、≪リカバリー+1≫。その後、デジモン1体をレストできる。",
                "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌，《復活+1》。之後，可使1隻數碼寶貝休息。",
                "【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌，并《恢复+1》。此后，可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon wins a battle, gain 1 memory.",
                "【自分のターン】[ターン1回]このデジモンがバトルに勝ったとき、メモリー+1。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，記憶體+1。",
                "【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-041-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-041-HOST",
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
        number: "T538-041-DELETE",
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
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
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
        number: "T538-041-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    #[test]
    fn zero_security_still_recovers_and_optional_suspend_targets_either_side() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            for sec in [0, 2] {
                let mut g = setup(seat);
                g.players[seat].security = vec![SecCard::down(FILL.number.into()); sec];
                g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])];
                g.players[seat].hand = vec![CARD.number.into()];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().players[seat].security.len(), sec.max(1));
                assert_eq!(e.committed().players[seat].deck.len(), 11);
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(sec > 0));
                assert!(e.committed().players[seat].battle[0].suspended);
            }
        }
    }
    #[test]
    fn inherited_field_and_security_wins_gain_one_memory() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &TAMER]);
        for seat in 0..2 {
            for security in [false, true] {
                let mut g = setup(seat);
                g.memory = if seat == 0 { 5 } else { -5 };
                g.players[seat].battle = vec![Instance::new(
                    1,
                    vec![CARD.number.into(), HOST.number.into()],
                )];
                g.players[1 - seat].battle = vec![{
                    let mut i = Instance::new(20, vec![FILL.number.into()]);
                    i.suspended = true;
                    i
                }];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: if security {
                            crate::AttackTargetData::Player
                        } else {
                            crate::AttackTargetData::Digimon(20)
                        },
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().memory, if seat == 0 { 6 } else { -6 });
            }
        }
    }

    static EVOLUTION_SOURCE: CardDef = CardDef {
        number: "T538-041-SOURCE",
        name: "Evolution source",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_evolution_recovers_even_with_no_security_and_can_suspend_either_side() {
        let r = Registry::new(vec![&CARD, &FILL, &EVOLUTION_SOURCE]);
        for seat in 0..2 {
            for sec in [0, 2] {
                for target in [1, 20] {
                    let mut g = setup(seat);
                    g.players[seat].security = vec![SecCard::down(FILL.number.into()); sec];
                    g.players[seat].battle =
                        vec![Instance::new(1, vec![EVOLUTION_SOURCE.number.into()])];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                    g.players[seat].hand = vec![CARD.number.into()];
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
                    let mut saw = false;
                    for _ in 0..16 {
                        if step != StepResult::AwaitDecision {
                            break;
                        }
                        let d = e.decision().expect("actual evolution decision");
                        let choice = if d.prompt.label.as_ref() == Some(SUSPEND.text()) {
                            saw = true;
                            Answer::Iids(vec![target])
                        } else {
                            crate::card_test_choices::first_complete_selection(&d.kind)
                        };
                        step = answer(&mut e, &r, choice);
                    }
                    assert_eq!(step, StepResult::Idle);
                    assert!(saw);
                    assert_eq!(
                        e.committed().players[seat].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                    assert_eq!(e.committed().players[seat].security.len(), sec.max(1));
                    assert_eq!(e.committed().players[seat].deck.len(), 10);
                    assert_eq!(
                        e.committed().players[seat].hand.len(),
                        1 + usize::from(sec > 0)
                    );
                    assert!(
                        e.committed().players[if target == 1 { seat } else { 1 - seat }].battle[0]
                            .suspended
                    );
                    assert_eq!(e.committed().memory, if seat == 0 { 7 } else { -7 });
                }
            }
        }
    }
}
