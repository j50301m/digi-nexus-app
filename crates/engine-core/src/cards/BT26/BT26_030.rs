//! BT26-030 Pumpkinmon / パンプモン — digimon; yellow / purple; Lv.5; DP 6000; play cost 6.
//! Form: 完全体; Attribute: データ種; Traits: パペット型 / イリアス / TS.
//! Digivolve: [{"colors": ["yellow", "purple"], "cost": 4, "level": 4}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [Security] You may play 1 [Angel] or [TS] trait card with a play cost of 4 or less from your hand or trash without paying the cost.[On Play] [When Digivolving] By trashing 1 card in your hand, 1 of your [Iliad] trait Digimon gains ＜Execute＞ and ＜Ascension＞ for the turn. (When this Digimon is deleted, you may place this card as the top security card.)
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「TS」を持つLv.4:コスト3
//! 【セキュリティ】自分の手札/トラッシュから、特徴「天使型」/「TS」を持つ登場コスト4以下のカード1枚をコストを支払わず登場できる。【登場時】【進化時】自分の手札1枚を破棄することで、ターン終了まで、特徴「イリアス」を持つ自分のデジモン1体は≪エグゼキュート≫と≪天昇≫（このデジモンが消滅したとき、このカードをセキュリティの上に置ける）を得る。
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「TS」特徵Lv.4:消耗值3【登場時】【進化時】廢除我方手牌1張，在回合結束前，我方1隻擁有「伊利亞斯」特徵的數碼寶貝獲得《執行》和《昇天》（此數碼寶貝消滅時，可將這張卡片放置在安全區上面）。
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): 【安全區】從我方手牌/廢卡區中，1張擁有「天使型」/「TS」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。
//! effect (zh-Hans): 〔进化〕拥有“TS”特征的Lv.4：费用3
//! 【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“天使型”/“TS”特征且登场费用不高于4的卡牌。
//! 【登场时】【进化时】可丢弃我方的1张手牌，直到回合结束为止，我方1只拥有“伊利亚斯”特征的数码宝贝获得《处决》和《升天》（当此数码宝贝被消灭时，可以将此卡牌置于安防区的最上方）效果。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q6996.
use crate::card_query::catalog::bt26_030 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_030::*;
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
            .pick_digimon_prompt(
                Filter::your_digimon().with_trait(&query::ILIAD),
                false,
                &TARGET,
            )?
            .map_or(Outcome::Nothing, |target| {
                Outcome::Sequence(vec![
                    Op::GrantKeyword {
                        targets: vec![target.clone()],
                        keyword: Kw::Execute,
                        duration: Duration::ThisTurn,
                    },
                    Op::GrantKeyword {
                        targets: vec![target],
                        keyword: Kw::Ascension,
                        duration: Duration::ThisTurn,
                    },
                ])
            }))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT26-030",
    name: "パンプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    form: Form::Ultimate,
    attribute: Attribute::Data,
    traits: &[TypeTrait::PUPPET, TypeTrait::ILIAD, TypeTrait::TS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["TS"],
            level: Some(4),
            cost: 3,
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
                "[On Play] [When Digivolving] By trashing 1 card in your hand, 1 of your [Iliad] trait Digimon gains ＜Execute＞ and ＜Ascension＞ for the turn. (When this Digimon is deleted, you may place this card as the top security card.)",
                "【登場時】【進化時】自分の手札1枚を破棄することで、ターン終了まで、特徴「イリアス」を持つ自分のデジモン1体は≪エグゼキュート≫と≪天昇≫（このデジモンが消滅したとき、このカードをセキュリティの上に置ける）を得る。",
                "【登場時】【進化時】廢除我方手牌1張，在回合結束前，我方1隻擁有「伊利亞斯」特徵的數碼寶貝獲得《執行》和《昇天》（此數碼寶貝消滅時，可將這張卡片放置在安全區上面）。",
                "【登场时】【进化时】可丢弃我方的1张手牌，直到回合结束为止，我方1只拥有“伊利亚斯”特征的数码宝贝获得《处决》和《升天》（当此数码宝贝被消灭时，可以将此卡牌置于安防区的最上方）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Angel] or [TS] trait card with a play cost of 4 or less from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴「天使型」/「TS」を持つ登場コスト4以下のカード1枚をコストを支払わず登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「天使型」/「TS」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“天使型”/“TS”特征且登场费用不高于4的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ops_or_nothing(
                        pick_free_play_from_zones_gated(
                            ctx,
                            &[Zone::Hand, Zone::Trash],
                            |d| {
                                d.printed_play_cost().at_most(4)
                                    && (query::ANGEL.matches(&d) || query::TS.matches(&d))
                            },
                            &PLAY,
                        )?
                        .into_iter()
                        .collect(),
                    ))
                },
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
        number: "T538-030-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-030-HOST",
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
        number: "T538-030-DELETE",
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
            } else if let DecisionKind::ChooseMode {
                labels,
                decline: Some(skip),
                ..
            } = &d.kind
            {
                Answer::Number(
                    labels
                        .iter()
                        .enumerate()
                        .find(|(index, _)| index != skip)
                        .map(|(index, _)| index as i32)
                        .expect("an offered attack target"),
                )
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty(), "{:?}", e.refusals());
    }

    static ILIAD: CardDef = CardDef {
        number: "T538-030-ILIAD",
        name: "Iliad",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        traits: &[TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-030-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        play_cost: CardNumber::new(4),
        traits: &[TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T538-030-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    #[test]
    fn paid_play_and_evolution_grants_both_keywords_to_an_iliad_digimon() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &ILIAD, &TAMER, &SOURCE]);
        for seat in 0..2 {
            for evolve in [false, true] {
                for accept in [false, true] {
                    let mut g = setup(seat);
                    g.players[seat].battle = vec![Instance::new(1, vec![ILIAD.number.into()])];
                    if evolve {
                        g.players[seat]
                            .battle
                            .push(Instance::new(2, vec![SOURCE.number.into()]));
                    }
                    g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
                    let mut e = Engine::new(g, &r);
                    let a = if evolve {
                        Action::Digivolve {
                            player: seat,
                            hand_idx: 0,
                            target: 2,
                        }
                    } else {
                        Action::PlayFromHand {
                            player: seat,
                            idx: 0,
                        }
                    };
                    let step = input(&mut e, &r, Ok(a));
                    finish(&mut e, &r, step, accept);
                    assert_eq!(
                        crate::has_keyword(e.game(), &r, 1, Property::Execute),
                        accept
                    );
                    assert_eq!(
                        crate::has_keyword(e.game(), &r, 1, Property::Ascension),
                        accept
                    );
                    assert_eq!(
                        e.committed().players[seat]
                            .trash
                            .iter()
                            .any(|c| c.as_str() == FILL.number),
                        accept
                    );
                }
            }
        }
    }
    #[test]
    fn granted_execute_attacks_then_deletes_and_ascension_places_that_card_in_security() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &ILIAD, &TAMER, &SOURCE]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![ILIAD.number.into()])];
            g.players[seat].hand = vec![CARD.number.into(), FILL.number.into()];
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
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1)
            );
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            assert_eq!(e.committed().players[seat].security.len(), 6);
            assert_eq!(
                e.committed().players[seat]
                    .security
                    .last()
                    .expect("top security")
                    .card
                    .as_str(),
                ILIAD.number
            );
        }
    }
    #[test]
    fn security_can_play_a_four_cost_tamer_and_still_battles_the_attacker() {
        let r = Registry::new(vec![&CARD, &FILL, &HOST, &DELETE, &ILIAD, &TAMER, &SOURCE]);
        for seat in 0..2 {
            for trash in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                if trash {
                    g.players[seat].trash = vec![TAMER.number.into()];
                } else {
                    g.players[seat].hand = vec![TAMER.number.into()];
                }
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let before = e.committed().memory;
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, true);
                assert_eq!(e.committed().memory, before);
                assert!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == TAMER.number))
                );
                assert!(e.committed().players[1 - seat].battle.is_empty());
                assert!(e.committed().players[seat].security.is_empty());
            }
        }
    }
}
