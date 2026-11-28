//! BT26-098 Queen of Thorns / 茨の女王 — option; green; play cost 5.
//! Form: None; Attribute: None; Traits: セイバーズ.
//! Digivolve: [].
//! effect (en): When this card would be used, by trashing the bottom face-down card from under any of your Tamers, reduce the cost by 2.[Main] By placing 1 [Sunflowmon] and 1 [Lilamon] from your trash as 1 of your [Lalamon]'s bottom digivolution cards, that Digimon may digivolve into [Rosemon] in the hand, ignoring digivolution requirements and without paying the cost.
//! inherited_effect (en): none
//! security_effect (en): [Security] You may play 1 [Lalamon] or [Yoshino Fujieda] from your hand or trash without paying the cost. Then, add this card to the hand.
//! effect (ja): このカードを使用するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-2。【メイン】自分のトラッシュから、「サンフラウモン」と「ライラモン」1枚ずつを自分の「ララモン」1体の進化元の下に置くことで、そのデジモンを手札の「ロゼモン」に進化条件を無視してコストを支払わず進化できる。
//! inherited_effect (ja): none
//! security_effect (ja): 【セキュリティ】自分の手札/トラッシュから、「ララモン」/「藤枝淑乃」1枚をコストを支払わず登場できる。その後、このカードを手札に加える。
//! effect (zh-Hant): 使用這張卡片時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-2。【主要】從我方廢卡區中，將「向日葵獸」和「丁香獸」各1張放置在我方1隻「拉拉獸」的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「薔薇獸」。
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): 【安全區】從我方手牌/廢卡區中，1張「拉拉獸」/「藤枝淑乃」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。
//! effect (zh-Hans): 当将要使用此卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-2。
//! 【主要】可从我方的废弃区中，将1张“向日葵兽”和1张“丁香兽”置于我方1只“拉拉兽”的进化源最下方，并可以将该数码宝贝无视进化条件且不支付费用进化成手牌中的“蔷薇兽”。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): 【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“拉拉兽”/“藤枝淑乃”。此后，此卡牌加入手牌。
//! Q&A: Q7173.
use crate::card_query::catalog::bt26_098 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_098::*;
static WOULD_USE_REDUCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DISCOUNT),
    payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReduceUseCost(2)),
});

static MAIN_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |d| query::SUNFLOW.matches(&d),
            prompt: &SUNFLOW_PICK,
            auto_single: false,
        },
        second: CostTrashCard {
            accept: |d| query::LILA.matches(&d),
            prompt: &LILA_PICK,
            auto_single: false,
        },
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().matches_name(&query::LALA)),
            prompt: &HOST,
            auto_single: false,
        },
        host_first: true,
        include_self: false,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        {
            let mirages: Vec<(usize, CardId)> = ctx
                .effect_digivolve_candidates(
                    &host,
                    CardZone::Hand,
                    &crate::effect_evolution::catalog::bt26_098::IGNORE_ALL.mode(),
                    LineScope::PrintedRequirements,
                    None,
                    &|d| query::ROSE.matches(&d),
                )
                .into_iter()
                .filter_map(|i| ctx.game.own_hand().get(i).cloned().map(|card| (i, card)))
                .collect();
            if mirages.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = mirages.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &EVOLVE)?
                .first()
                .and_then(|&j| mirages.get(j))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: host,
                hand_index,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::bt26_098::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }
    }),
});

fn security(ctx: &Ctx) -> RunResult {
    let ops = pick_free_play_from_zones_offered(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| query::SEC_LALA.matches(&d) || query::YOSHINO.matches(&d),
        &PLAY,
    )?
    .into_iter()
    .collect::<Vec<_>>();
    Ok(if ops.is_empty() {
        Outcome::Sequence(vec![Op::ReturnThisSecurityCard])
    } else {
        Outcome::then_sequence(ops, |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT26-098",
    name: "茨の女王",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::DATA_SQUAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be used, by trashing the bottom face-down card from under any of your Tamers, reduce the cost by 2.",
                "このカードを使用するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-2。",
                "使用這張卡片時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-2。",
                "当将要使用此卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By placing 1 [Sunflowmon] and 1 [Lilamon] from your trash as 1 of your [Lalamon]'s bottom digivolution cards, that Digimon may digivolve into [Rosemon] in the hand, ignoring digivolution requirements and without paying the cost.",
                "【メイン】自分のトラッシュから、「サンフラウモン」と「ライラモン」1枚ずつを自分の「ララモン」1体の進化元の下に置くことで、そのデジモンを手札の「ロゼモン」に進化条件を無視してコストを支払わず進化できる。",
                "【主要】從我方廢卡區中，將「向日葵獸」和「丁香獸」各1張放置在我方1隻「拉拉獸」的進化元下面，該數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中的「薔薇獸」。",
                "【主要】可从我方的废弃区中，将1张“向日葵兽”和1张“丁香兽”置于我方1只“拉拉兽”的进化源最下方，并可以将该数码宝贝无视进化条件且不支付费用进化成手牌中的“蔷薇兽”。",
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
                "[Security] You may play 1 [Lalamon] or [Yoshino Fujieda] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「ララモン」/「藤枝淑乃」1枚をコストを支払わず登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張「拉拉獸」/「藤枝淑乃」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“拉拉兽”/“藤枝淑乃”。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged_incoming_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &WOULD_USE_REDUCE_STAGES,
        }),
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_PLACE_THEN_DIGIVOLVE_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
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
        ..body("T539-098-FILL", 3, 1000)
    };
    static LALA: CardDef = CardDef {
        name: "ララモン",
        colors: &[Color::Green],
        ..body("T539-098-LALA", 3, 3000)
    };
    static SUNFLOW: CardDef = CardDef {
        name: "サンフラウモン",
        ..body("T539-098-SUNFLOW", 4, 4000)
    };
    static LILA: CardDef = CardDef {
        name: "ライラモン",
        ..body("T539-098-LILA", 5, 7000)
    };
    static ROSE: CardDef = CardDef {
        name: "ロゼモン",
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..body("T539-098-ROSE", 6, 12000)
    };
    static STORE: CardDef = CardDef {
        number: "T539-098-STORE",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T539-098-SEC",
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
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn actual_use_reduces_two_only_after_stored_payment_and_requires_both_named_trash_cards_before_free_ignored_line_evolution()
     {
        let r = Registry::new(vec![
            &CARD, &FILL, &LALA, &SUNFLOW, &LILA, &ROSE, &STORE, &SEC,
        ]);
        for seat in 0..2 {
            for complete in [false, true] {
                for stored in [false, true] {
                    for accept in [false, true] {
                        let mut g = setup(seat);
                        g.players[seat].battle = vec![
                            Instance::new(1, vec![LALA.number.into()]),
                            Instance::new(2, vec![STORE.number.into()]).with_stored_facedown(
                                vec![FILL.number.into(); usize::from(stored)],
                            ),
                        ];
                        g.players[seat].hand = vec![CARD.number.into(), ROSE.number.into()];
                        g.players[seat].trash = vec![SUNFLOW.number.into()];
                        if complete {
                            g.players[seat].trash.push(LILA.number.into())
                        }
                        let mut e = Engine::new(g, &r);
                        let step = input(
                            &mut e,
                            &r,
                            Ok(Action::UseOption {
                                player: seat,
                                hand_idx: 0,
                            }),
                        );
                        finish(&mut e, &r, step, accept);
                        let evolved = complete && accept;
                        assert_eq!(
                            e.committed().players[seat].battle[0]
                                .stack_top()
                                .map(String::as_str),
                            Some(if evolved { ROSE.number } else { LALA.number })
                        );
                        assert_eq!(
                            e.committed().players[seat].battle[0].stack().len(),
                            if evolved { 4 } else { 1 }
                        );
                        assert_eq!(
                            e.committed().memory,
                            if seat == 0 {
                                5 + 2 * i32::from(stored && accept)
                            } else {
                                -5 - 2 * i32::from(stored && accept)
                            }
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn security_always_returns_this_card_to_hand_after_optional_named_free_play() {
        let r = Registry::new(vec![&CARD, &FILL, &LALA, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].security = vec![SecCard::down(CARD.number.into())];
                g.players[seat].trash = vec![LALA.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, step, accept);
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .any(|c| c.as_str() == CARD.number)
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().is_some_and(|c| c == LALA.number)),
                    accept
                );
            }
        }
    }
}
