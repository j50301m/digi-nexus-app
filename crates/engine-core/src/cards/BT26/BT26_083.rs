//! BT26-083 Junomon: Hysteric Mode / ユノモン：ヒステリックモード — digimon; purple / yellow; Lv.7; DP 14000; play cost 14.
//! Form: 究極体; Attribute: ウィルス種; Traits: 神人型 / オリンポス十二神 / イリアス / TS.
//! Digivolve: [{"colors": ["purple", "yellow"], "cost": 4, "level": 6}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.6 w/[TS] trait: Cost 4
//! ＜Rush＞ ＜Piercing＞ ＜Execute＞ ＜Decode ([Junomon]/Lv.5 or lower w/[Iliad] trait)＞[On Play] [When Digivolving] Trash all of your security cards. For each card this effect trashed, delete 1 of your opponent's Digimon. Then, ＜Recovery +3＞.[On Deletion] Give all of your opponent's Digimon ＜Security A. -1＞ until their turn ends.
//! [Special Play Condition] Assembly -4: [Junomon]
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.6:コスト4
//! ≪速攻≫≪貫通≫≪エグゼキュート≫≪デコード《「ユノモン」/特徴「イリアス」を持つLv.5以下》≫【登場時】【進化時】自分のセキュリティを全て破棄する。この効果で破棄した1枚ごとに、相手のデジモン1体を消滅させる。その後、≪リカバリー+3≫。【消滅時】相手のターン終了まで、相手のデジモン全てに≪Sアタック-1≫を与える。
//! [特殊登場] アセンブリ-4:「ユノモン」
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.6:消耗值4《速攻》《貫通》《執行》《解碼《「朱諾獸」/擁有「伊利亞斯」特徵Lv.5以下》》【登場時】【進化時】廢除我方安全區全數卡片。以此效果每廢除1張卡片，消滅對方1隻的數碼寶貝。之後，《復活+3》。【消滅時】在對方回合結束前，造成對方全數數碼寶貝《S攻擊-1》。集結-4:「朱諾獸」
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.6：费用4
//! 《速攻》《贯通》《处决》《解码≪“朱诺兽”/拥有“伊利亚斯”特征且等级不高于Lv.5≫》
//! 【登场时】【进化时】丢弃我方所有的安防卡牌。通过此效果每丢弃1张卡牌，消灭对方的1只数码宝贝。此后，《恢复+3》。
//! 【消灭时】直到对方的回合结束为止，给与对方的所有数码宝贝《安防攻击-1》效果。
//! 【组装-4：“朱诺兽”】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7124.
use crate::card_query::catalog::bt26_083 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_083::*;
fn main(ctx: &Ctx) -> RunResult {
    let n = ctx.game.security_len(ctx.controller).min(u8::MAX as usize) as u8;
    Ok(Outcome::then_sequence(
        vec![Op::TrashSecurityTop {
            player: ctx.controller,
            n,
        }],
        |ctx, a| {
            let n = a.count(0).min(u8::MAX as usize) as u8;
            let targets = if n == 0 {
                vec![]
            } else {
                ctx.pick_from_iids_prompt(
                    ctx.all_digimons(Filter::opponent_digimon()),
                    n,
                    n,
                    &DELETE,
                )?
            };
            if targets.is_empty() {
                return Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 3,
                }]));
            }
            Ok(Outcome::then_sequence(
                Simultaneous::Delete { targets }.into_ops(),
                |ctx, _| {
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 3,
                    }]))
                },
            ))
        },
    ))
}
static DECODE: DecodeSpec = DecodeSpec {
    is: Some(|d| {
        query::JUNO.matches(&d) || (d.printed_level().at_most(5) && query::ILIAD.matches(&d))
    }),
    ..DecodeSpec::EMPTY
};

pub static CARD: CardDef = CardDef {
    number: "BT26-083",
    name: "ユノモン：ヒステリックモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[
        TypeTrait::SHAMAN,
        TypeTrait::OLYMPOS_XII,
        TypeTrait::ILIAD,
        TypeTrait::TS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(6),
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
                PassiveEffectRef::Property(3),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Rush＞ ＜Piercing＞ ＜Execute＞ ＜Decode ([Junomon]/Lv.5 or lower w/[Iliad] trait)＞",
                "≪速攻≫≪貫通≫≪エグゼキュート≫≪デコード《「ユノモン」/特徴「イリアス」を持つLv.5以下》≫",
                "《速攻》《貫通》《執行》《解碼《「朱諾獸」/擁有「伊利亞斯」特徵Lv.5以下》》",
                "《速攻》《贯通》《处决》《解码≪“朱诺兽”/拥有“伊利亚斯”特征且等级不高于Lv.5≫》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash all of your security cards. For each card this effect trashed, delete 1 of your opponent's Digimon. Then, ＜Recovery +3＞.",
                "【登場時】【進化時】自分のセキュリティを全て破棄する。この効果で破棄した1枚ごとに、相手のデジモン1体を消滅させる。その後、≪リカバリー+3≫。",
                "【登場時】【進化時】廢除我方安全區全數卡片。以此效果每廢除1張卡片，消滅對方1隻的數碼寶貝。之後，《復活+3》。",
                "【登场时】【进化时】丢弃我方所有的安防卡牌。通过此效果每丢弃1张卡牌，消灭对方的1只数码宝贝。此后，《恢复+3》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Give all of your opponent's Digimon ＜Security A. -1＞ until their turn ends.",
                "【消滅時】相手のターン終了まで、相手のデジモン全てに≪Sアタック-1≫を与える。",
                "【消滅時】在對方回合結束前，造成對方全數數碼寶貝《S攻擊-1》。",
                "【消灭时】直到对方的回合结束为止，给与对方的所有数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                        targets: ctx.all_digimons(Filter::opponent_digimon()),
                        keyword: Kw::SecurityAttack(-1),
                        duration: until_their_turn_end(ctx),
                    }]))
                },
            },
        ),
    ],
    properties: &[
        Property::Rush,
        Property::Piercing,
        Property::Execute,
        Property::Decode { spec: &DECODE },
    ],
    assembly: Some(AssemblyReq {
        discount: 4,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            count: 1,
            is: |d| query::ASSEMBLY.matches(&d),
        }]),
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-083-FILL", 3, 1000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        traits: &[TypeTrait::TS],
        ..body("T539-083-HOST", 6, 12000)
    };
    static JUNO: CardDef = CardDef {
        name: "ユノモン",
        colors: &[Color::Purple],
        ..body("T539-083-JUNO", 6, 12000)
    };
    static ILIAD: CardDef = CardDef {
        traits: &[TypeTrait::ILIAD],
        ..body("T539-083-ILIAD", 5, 7000)
    };
    static DELETER: CardDef = CardDef {
        number: "T539-083-DELETE",
        card_type: CardType::Tamer,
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
    static SEC: CardDef = CardDef {
        number: "T539-083-SEC",
        card_type: CardType::Tamer,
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                let ids = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
            } else if let DecisionKind::ChooseMaterials { .. } = d.kind.selection_kind() {
                Answer::Indices(vec![])
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn q7124_actual_play_and_evolution_trash_current_security_delete_that_many_then_always_recover_three()
     {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for security in [0, 1, 3] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![CARD.number.into()];
                    g.players[seat].security = vec![SecCard::down(SEC.number.into()); security];
                    if evolve {
                        g.players[seat].battle = vec![Instance::new(1, vec![HOST.number.into()])]
                    } else {
                        g.memory = if seat == 0 { 10 } else { -10 }
                    }
                    g.players[1 - seat].battle = (20..24)
                        .map(|id| Instance::new(id, vec![FILL.number.into()]))
                        .collect();
                    let mut e = Engine::new(g, &r);
                    let action = if evolve {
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
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, true);
                    assert_eq!(e.committed().players[seat].security.len(), 3);
                    assert_eq!(e.committed().players[1 - seat].battle.len(), 4 - security);
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .filter(|c| c.as_str() == SEC.number)
                            .count(),
                        security
                    );
                }
            }
        }
    }
    #[test]
    fn opponent_deletion_grants_minus_one_and_decode_accepts_exact_juno_or_level_five_iliad() {
        let r = Registry::new(vec![&CARD, &FILL, &JUNO, &ILIAD, &DELETER, &SEC]);
        for seat in 0..2 {
            for base in [JUNO.number, ILIAD.number] {
                let mut g = setup(1 - seat);
                g.players[seat].battle =
                    vec![Instance::new(1, vec![base.into(), CARD.number.into()])];
                g.players[1 - seat].battle = vec![
                    Instance::new(20, vec![DELETER.number.into()]),
                    Instance::new(21, vec![FILL.number.into()]),
                ];
                let mut e = Engine::new(g, &r);
                let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
                finish(&mut e, &r, step, true);
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == base))
                );
                assert!(crate::has_keyword(
                    e.game(),
                    &r,
                    21,
                    Property::SecurityAttack(-1)
                ));
            }
        }
    }
    #[test]
    fn assembly_pays_ten_and_rush_piercing_reaches_security_on_its_play_turn() {
        let r = Registry::new(vec![&CARD, &FILL, &JUNO, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].trash = vec![JUNO.number.into()];
            g.players[seat].security.clear();
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![FILL.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            let mut step = input(
                &mut e,
                &r,
                Ok(Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                }),
            );
            for _ in 0..64 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap();
                let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                    Answer::Number(0)
                } else if let DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } = d.kind.selection_kind()
                {
                    Answer::Indices(constraints.complete_selection(&[], *min).unwrap())
                } else if let DecisionKind::OrderCards {
                    options,
                    constraints,
                    ..
                } = &d.kind
                {
                    let indices = (0..options.len()).collect::<Vec<_>>();
                    Answer::Indices(constraints.complete_order(&indices, &indices).unwrap())
                } else {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                };
                step = answer(&mut e, &r, a);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(e.committed().memory, 0);
            let host = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                .unwrap()
                .iid;
            assert_eq!(e.committed().players[seat].security.len(), 3);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: host,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
        }
    }
}
