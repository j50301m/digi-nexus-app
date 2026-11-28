//! BT26-079 ZombiePlutomon / ゾンビプルートモン — digimon; purple; Lv.6; DP 12000; play cost 12.
//! Form: 究極体; Attribute: ウィルス種; Traits: アンデッド型 / タイタン族 / TS.
//! Digivolve: [{"colors": ["purple"], "cost": 4, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Plutomon]: Cost 1[Digivolve] Lv.5 w/[TS] trait: Cost 3
//! {Trash} [Main] If your hand has 5 or fewer cards, play this card with the cost reduced by 4.＜Security A. +1＞ ＜Decode ([Plutomon])＞ ＜Retaliation＞[On Play] [When Digivolving] [When Attacking] By trashing 1 card in your hand, delete 1 of your opponent's level 6 or lower Digimon.[All Turns] [Once Per Turn] When any of your opponent's Digimon are played or digivolve, both players trash cards in their hand so that they have 4 left.
//! [Special Play Condition] Assembly -2: [Plutomon]
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「プルートモン」:コスト1〔進化〕特徴「TS」を持つLv.5:コスト3
//! {トラッシュ}【メイン】自分の手札が5枚以下なら、このカードを支払うコスト-4で登場させる。≪Sアタック+1≫≪デコード《「プルートモン」》≫≪道連れ≫【登場時】【進化時】【アタック時】自分の手札1枚を破棄することで、Lv.6以下の相手のデジモン1体を消滅させる。【お互いのターン】[ターン1回]相手のデジモンが登場/進化したとき、お互いはそれぞれ手札が4枚になるように破棄する。
//! [特殊登場] アセンブリ-2:「プルートモン」
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「普路托獸」:消耗值1〔進化〕擁有「TS」特徵Lv.5:消耗值3｛廢卡區｝【主要】若我方手牌在5張卡片以下，使這張卡片耗費登場消耗值-4登場。《S攻擊+1》《解碼《「普路托獸」》》《同行》【登場時】【進化時】【攻擊時】廢除我方手牌1張，並消滅對方1隻Lv.6以下的數碼寶貝。【雙方回合】［每回合1次］對方數碼寶貝登場/進化時，雙方各自廢除手牌至4張。集結-2:「普路托獸」
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“普路托兽”：费用1
//! 〔进化〕拥有“TS”特征的Lv.5：费用3
//! {废弃区}【主要】若我方持有的手牌不多于5张，则以需支付的费用-4登场此卡牌。
//! 《安防攻击+1》《解码≪“普路托兽”≫》《同归于尽》
//! 【登场时】【进化时】【攻击时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.6的数码宝贝。
//! 【双方的回合】[每回合1次]当对方的数码宝贝登场/进化时，双方丢弃各自的手牌直到其变成4张。
//! 【组装-2：“普路托兽”】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7109, Q7110, Q7111.
use crate::card_query::catalog::bt26_079 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_079::*;
fn trash_main(ctx: &Ctx) -> RunResult {
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: ctx.controller,
        zone: Zone::Trash,
        index,
        payment: Payment::PrintedCost { discount: 4 },
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }]))
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &HAND,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(ctx
            .pick_digimon_prompt(Filter::opponent_digimon().max_level(6), false, &DELETE)?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    }),
});
fn trim(ctx: &Ctx) -> RunResult {
    let mut selections = vec![];
    for who in [ctx.game.turn(), 1 - ctx.game.turn()] {
        let n = ctx
            .game
            .hand_len(who)
            .saturating_sub(4)
            .min(u8::MAX as usize) as u8;
        if n > 0 {
            selections.push((
                who,
                ctx.pick_cards_for_prompt(who, who, CardZone::Hand, n, n, &TRIM)?,
            ))
        }
    }
    Ok(ops_or_nothing(
        Simultaneous::TrashHands { selections }.into_ops(),
    ))
}
static DECODE: DecodeSpec = DecodeSpec {
    name: Some("プルートモン"),
    ..DecodeSpec::EMPTY
};

pub static CARD: CardDef = CardDef {
    number: "BT26-079",
    name: "ゾンビプルートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::UNDEAD, TypeTrait::TITAN, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("プルートモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "trash-main",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [Main]",
                "{トラッシュ}【メイン】",
                "｛廢卡區｝【主要】",
                "{废弃区}【主要】",
            )),
            text: PromptText::new(
                "{Trash} [Main] If your hand has 5 or fewer cards, play this card with the cost reduced by 4.",
                "{トラッシュ}【メイン】自分の手札が5枚以下なら、このカードを支払うコスト-4で登場させる。",
                "｛廢卡區｝【主要】若我方手牌在5張卡片以下，使這張卡片耗費登場消耗值-4登場。",
                "{废弃区}【主要】若我方持有的手牌不多于5张，则以需支付的费用-4登场此卡牌。",
            ),
        },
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
                "＜Security A. +1＞ ＜Decode ([Plutomon])＞ ＜Retaliation＞",
                "≪Sアタック+1≫≪デコード《「プルートモン」》≫≪道連れ≫",
                "《S攻擊+1》《解碼《「普路托獸」》》《同行》",
                "《安防攻击+1》《解码≪“普路托兽”≫》《同归于尽》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] By trashing 1 card in your hand, delete 1 of your opponent's level 6 or lower Digimon.",
                "【登場時】【進化時】【アタック時】自分の手札1枚を破棄することで、Lv.6以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】【攻擊時】廢除我方手牌1張，並消滅對方1隻Lv.6以下的數碼寶貝。",
                "【登场时】【进化时】【攻击时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.6的数码宝贝。",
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
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are played or digivolve, both players trash cards in their hand so that they have 4 left.",
                "【お互いのターン】[ターン1回]相手のデジモンが登場/進化したとき、お互いはそれぞれ手札が4枚になるように破棄する。",
                "【雙方回合】［每回合1次］對方數碼寶貝登場/進化時，雙方各自廢除手牌至4張。",
                "【双方的回合】[每回合1次]当对方的数码宝贝登场/进化时，双方丢弃各自的手牌直到其变成4张。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.game.hand_len(ctx.controller) <= 5
                })),
                run: |ctx| trash_main(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::AnyPlayedOrAnyDigivolved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    ctx.event
                        .digimon_plays()
                        .any(|p| p.receipt().player != ctx.controller)
                        || matches!(&ctx.event,Event::Digivolved{iid,..}if ctx.game.battle(1-ctx.controller).any(|i|i.iid()==*iid&&top_card_def(ctx.game,ctx.registry,i.iid()).is_some_and(|d|d.is_digimon())))
                })),
                run: |ctx| trim(ctx),
            },
        ),
    ],
    properties: &[
        Property::SecurityAttack(1),
        Property::Decode { spec: &DECODE },
        Property::Retaliation,
    ],
    assembly: Some(AssemblyReq {
        discount: 2,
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
        ..body("T539-079-FILL", 3, 1000)
    };
    static PLUTO: CardDef = CardDef {
        name: "プルートモン",
        colors: &[Color::Purple],
        play_cost: CardNumber::new(13),
        ..body("T539-079-PLUTO", 6, 13000)
    };
    static HOST: CardDef = CardDef {
        colors: &[Color::Purple],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..body("T539-079-HOST", 4, 7000)
    };
    static ENEMY: CardDef = CardDef {
        ..body("T539-079-ENEMY", 6, 15000)
    };
    static DELETE: CardDef = CardDef {
        number: "T539-079-DELETE",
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
        number: "T539-079-SEC",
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
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut step: StepResult,
        accept: bool,
        assembly: bool,
    ) {
        for _ in 0..64 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if let DecisionKind::ChooseMaterials {
                constraints, min, ..
            } = d.kind.selection_kind()
            {
                Answer::Indices(if assembly {
                    constraints.complete_selection(&[], *min).unwrap()
                } else {
                    vec![]
                })
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                let ids = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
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
    fn q7110_trash_main_hand_gate_and_assembly_discount_use_the_same_actual_play() {
        let r = Registry::new(vec![&CARD, &FILL, &PLUTO, &SEC]);
        for seat in 0..2 {
            for hand in [5, 6] {
                for assembly in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].hand = vec![FILL.number.into(); hand];
                    g.players[seat].trash = vec![CARD.number.into(), PLUTO.number.into()];
                    let mut e = Engine::new(g, &r);
                    let action = Action::ActivateTrashMain {
                        player: seat,
                        trash_idx: 0,
                    };
                    if hand == 6 {
                        assert!(
                            !crate::legal_actions(e.game(), &r)
                                .unwrap()
                                .contains(&action)
                        );
                        continue;
                    }
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, false, assembly);
                    assert!(
                        e.committed().players[seat]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                    );
                    let expected = 2 + 2 * i32::from(assembly);
                    assert_eq!(
                        e.committed().memory,
                        if seat == 0 { expected } else { -expected }
                    );
                    assert_eq!(
                        e.committed().players[seat].battle[0].stack().len(),
                        1 + usize::from(assembly)
                    );
                }
            }
        }
    }
    #[test]
    fn opposing_actual_play_and_evolution_make_each_player_choose_their_own_cards_down_to_four() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &SEC]);
        for seat in 0..2 {
            for evolve in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].hand = vec![FILL.number.into(); 6];
                g.players[1 - seat].hand = vec![FILL.number.into(); 6];
                if evolve {
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                    g.players[1 - seat].hand[0] = HOST.number.into();
                }
                let mut e = Engine::new(g, &r);
                let action = if evolve {
                    Action::Digivolve {
                        player: 1 - seat,
                        hand_idx: 0,
                        target: 20,
                    }
                } else {
                    Action::PlayFromHand {
                        player: 1 - seat,
                        idx: 0,
                    }
                };
                let mut step = input(&mut e, &r, Ok(action));
                let mut choosers = vec![];
                for _ in 0..64 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    if d.prompt.label.as_ref() == Some(TRIM.text()) {
                        choosers.push(d.chooser)
                    }
                    let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a)
                }
                assert_eq!(step, StepResult::Idle);
                assert!(choosers.contains(&seat) && choosers.contains(&(1 - seat)));
                assert_eq!(e.committed().players[seat].hand.len(), 4);
                assert_eq!(e.committed().players[1 - seat].hand.len(), 4);
            }
        }
    }
    #[test]
    fn real_battle_loss_has_retaliation_and_decode_can_play_the_exact_named_under_card_on_opponent_deletion()
     {
        let r = Registry::new(vec![&CARD, &FILL, &PLUTO, &ENEMY, &DELETE, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[1 - seat].battle =
                vec![Instance::new(20, vec![ENEMY.number.into()]).with_suspended(true)];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                }),
            );
            finish(&mut e, &r, step, false, false);
            assert!(e.committed().players[seat].battle.is_empty());
            assert!(e.committed().players[1 - seat].battle.is_empty());
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![PLUTO.number.into(), CARD.number.into()],
            )];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![DELETE.number.into()])];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 20 }));
            finish(&mut e, &r, step, true, false);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().is_some_and(|c| c == PLUTO.number))
            );
        }
    }
    #[test]
    fn attack_pays_one_hand_card_deletes_level_six_and_checks_two_security_cards() {
        let r = Registry::new(vec![&CARD, &FILL, &ENEMY, &SEC]);
        for seat in 0..2 {
            for pay in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                g.players[seat].hand = vec![FILL.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 1,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, pay, false);
                assert_eq!(e.committed().players[seat].hand.len(), usize::from(!pay));
                assert_eq!(
                    e.committed().players[1 - seat].battle.len(),
                    usize::from(!pay)
                );
                assert_eq!(e.committed().players[1 - seat].security.len(), 3);
                assert_eq!(e.committed().players[seat].trash.len(), usize::from(pay));
            }
        }
    }
    #[test]
    fn two_opponent_entries_in_the_same_turn_do_not_reuse_the_hand_trim() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(1 - seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            g.players[seat].hand = vec![FILL.number.into(); 6];
            g.players[1 - seat].hand = vec![FILL.number.into(); 7];
            let mut e = Engine::new(g, &r);
            for expected in [4, 3] {
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::PlayFromHand {
                        player: 1 - seat,
                        idx: 0,
                    }),
                );
                finish(&mut e, &r, step, false, false);
                assert_eq!(e.committed().players[1 - seat].hand.len(), expected);
                assert_eq!(e.committed().players[seat].hand.len(), 4);
            }
        }
    }
}
