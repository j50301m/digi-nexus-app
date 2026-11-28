//! P-250 オーガモンX抗体 — digimon; purple/black; play 6; Lv 4; DP 7000.
//! Form: Champion; Attribute: Virus; Traits: 鬼人型/X抗体.
//! Digivolve: [{"colors": ["purple", "black"], "cost": 3, "level": 3}].
//! effect: [特殊進化] 〔進化〕「オーガモン」/「フーガモン」/「ヒョーガモン」:コスト1
//! effect: {トラッシュ}【自分のターン終了時】自分の手札が5枚以下なら、特徴「鬼人型」を持つ自分のデジモン1体をこのカードに進化できる。【登場時】【進化時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、相手のターン終了まで、特徴「鬼人型」/「神人型」/「アンデッド型」を持つ自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。
//! inherited_effect: 【消滅時】登場コスト6以下の相手のデジモン1体を消滅させる。
//! Q&A: Q7482.
use crate::card_query::catalog::p_250 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_250::*;
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let candidates = ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| {
                    query::TARGET_0.matches(&d)
                        || query::TARGET_1.matches(&d)
                        || query::TARGET_2.matches(&d)
                })
            })
            .collect();
        let Some(iid) = ctx
            .pick_from_iids_prompt(candidates, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![iid.clone()],
                keyword: Kw::Blocker,
                duration: until_their_turn_end(ctx),
            },
            Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Retaliation,
                duration: until_their_turn_end(ctx),
            },
        ]))
    }),
});

fn trash_evolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.hand_len(ctx.controller) > 5 {
        return Ok(Outcome::Nothing);
    }
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    let mode = crate::effect_evolution::catalog::p_250::TRASH.mode();
    let payment = Payment::PrintedCost { discount: 0 };
    let hosts = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|h| {
            top_card_def(ctx.game, ctx.registry, h).is_some_and(|d| query::DEMON.matches(&d))
                && ctx
                    .effect_digivolve_candidates(
                        h,
                        CardZone::Trash,
                        &mode,
                        LineScope::PrintedRequirements,
                        None,
                        &|_| true,
                    )
                    .contains(&index)
                && ctx.trash_digivolution_payment_allows(h, index, &payment)
        })
        .collect::<Vec<_>>();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &HOST)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target,
            trash_index: index,
            payment,
            requirements: mode,
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn delete(ctx: &Ctx) -> RunResult {
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_play_cost(6), false, &DELETE)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-250",
    name: "オーガモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    form: Form::Champion,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::DEMON, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("オーガモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("フーガモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ヒョーガモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [End of Your Turn]",
                "{トラッシュ}【自分のターン終了時】",
                "｛廢卡區｝【我方回合結束時】",
                "{废弃区}【我方的回合结束时】",
            )),
            text: PromptText::new(
                "{Trash} [End of Your Turn] If your hand has 5 or fewer cards, 1 of your [Demon] trait Digimon may digivolve into this card.",
                "{トラッシュ}【自分のターン終了時】自分の手札が5枚以下なら、特徴「鬼人型」を持つ自分のデジモン1体をこのカードに進化できる。",
                "｛廢卡區｝【我方回合結束時】若我方手牌在5張卡片以下，我方1隻擁有「鬼人型」特徵的數碼寶貝可以進化成這張卡片。",
                "{废弃区}【我方的回合结束时】若我方持有的手牌不多于5张，则可以将我方1只拥有“鬼人型”特征的数码宝贝进化成此卡牌。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターン1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] By trashing 1 card in your hand, 1 of your [Demon], [Shaman] or [Undead] trait Digimon gains ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends.",
                "【登場時】【進化時】【アタック時】[ターン1回]自分の手札1枚を破棄することで、相手のターン終了まで、特徴「鬼人型」/「神人型」/「アンデッド型」を持つ自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
                "【登場時】【進化時】【攻擊時】［每回合1次］廢除我方手牌1張，在對方回合結束前，我方1隻擁有「鬼人型」/「神人型」/「不死型」特徵的數碼寶貝獲得《格擋》和《同行》。",
                "【登场时】【进化时】【攻击时】[每回合1次]可丢弃我方的1张手牌，直到对方的回合结束为止，我方1只拥有“鬼人型”/“神人型”/“不死型”特征的数码宝贝获得《阻挡者》和《同归于尽》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's Digimon with a play cost of 6 or less.",
                "【消滅時】登場コスト6以下の相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻登場消耗值6以下的數碼寶貝。",
                "【消灭时】消灭对方1只登场费用不高于6的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                run: trash_evolve,
            },
        ),
        Effect::staged(
            When::WhenPlayedDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PAY,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete(ctx),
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
        number: "T537-L-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    fn setup() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 10];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = &e.decision().expect("actual decision").kind;
            let choice = if !accept && matches!(kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
        assert!(e.refusals().is_empty());
    }

    static DEMON: CardDef = CardDef {
        number: "T537-L-DEMON",
        name: "オーガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        traits: &[TypeTrait::DEMON],
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T537-L-DRIVER",
        name: "Driver",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(iid) = ctx
                        .game
                        .battle(ctx.controller)
                        .find(|i| Some(i.iid()) != ctx.self_iid)
                        .map(|i| i.iid())
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn trash_own_end_uses_original_copy_and_pays_printed_special_cost() {
        let r = Registry::new(vec![&CARD, &FILL, &DEMON]);
        let mut g = setup();
        g.players[0].battle = vec![Instance::new(1, vec![DEMON.number.into()])];
        g.players[0].trash = vec![CARD.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::Pass));
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step, true);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(CARD.number)
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .all(|c| c != CARD.number)
        );
        assert_eq!(e.committed().memory, -4);
    }

    #[test]
    fn fugamon_and_hyogamon_special_evolution_pay_one_and_refuse_near_names_at_both_seats() {
        let fugamon = &crate::cards::card_bt4_010::CARD;
        let hyogamon = &crate::cards::card_bt11_026::CARD;
        let r = Registry::new(vec![&CARD, &FILL, fugamon, hyogamon]);
        for player in [0, 1] {
            for (source, allowed) in [
                (fugamon, true),
                (hyogamon, true),
                (&FILL, false),
                (&CARD, false),
            ] {
                let mut g = setup();
                g.turn = player;
                g.memory = if player == 0 { 9 } else { -9 };
                g.players[player].battle = vec![Instance::new(1, vec![source.number.into()])];
                g.players[player].hand = vec![CARD.number.into()];
                let mut e = Engine::new(g, &r);
                let action = Action::Digivolve {
                    player,
                    hand_idx: 0,
                    target: 1,
                };
                assert_eq!(
                    legal_actions(e.game(), &r)
                        .expect("public legal actions")
                        .contains(&action),
                    allowed
                );
                if allowed {
                    let step = input(&mut e, &r, Ok(action));
                    finish(&mut e, &r, step, false);
                    assert_eq!(e.committed().memory, if player == 0 { 8 } else { -8 });
                    assert_eq!(
                        e.committed().players[player].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(CARD.number)
                    );
                    assert_eq!(
                        e.committed().players[player].battle[0]
                            .stack_bottom()
                            .map(String::as_str),
                        Some(source.number)
                    );
                    assert_eq!(
                        e.committed().players[player].hand,
                        vec![FILL.number.to_string()]
                    );
                    assert!(e.committed().players[player].trash.is_empty());
                }
            }
        }
    }
    #[test]
    fn six_cards_or_unqualified_receiver_do_not_offer_trash_evolution() {
        for qualified in [false, true] {
            let r = Registry::new(vec![&CARD, &FILL, &DEMON]);
            let mut g = setup();
            g.players[0].battle = vec![Instance::new(
                1,
                vec![if qualified {
                    DEMON.number.into()
                } else {
                    FILL.number.into()
                }],
            )];
            g.players[0].hand = vec![FILL.number.into(); if qualified { 6 } else { 0 }];
            g.players[0].trash = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, true);
            assert_eq!(
                e.committed().players[0].trash,
                vec![CARD.number.to_string()]
            );
        }
    }
    #[test]
    fn play_fee_grants_blocker_and_retaliation_and_shared_once_limit() {
        let r = Registry::new(vec![&CARD, &FILL, &DEMON]);
        let mut g = setup();
        g.players[0].hand = vec![CARD.number.into(), FILL.number.into()];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::PlayFromHand { player: 0, idx: 0 }));
        assert_eq!(step, StepResult::AwaitDecision);
        finish(&mut e, &r, step, true);
        let iid = e.committed().players[0].battle[0].iid;
        assert!(has_keyword(e.committed(), &r, iid, Property::Blocker));
        assert!(has_keyword(e.committed(), &r, iid, Property::Retaliation));
        let mut same = e.committed().clone();
        same.memory = 9;
        same.players[0].battle[0].played_this_turn = false;
        same.players[0].hand = vec![FILL.number.into()];
        let mut e = Engine::new(same, &r);
        let step = input(
            &mut e,
            &r,
            Ok(Action::Attack {
                attacker: iid,
                target: crate::AttackTargetData::Player,
            }),
        );
        finish(&mut e, &r, step, true);
        assert_eq!(e.committed().players[0].hand, vec![FILL.number.to_string()]);
    }
    #[test]
    fn inherited_deletion_uses_play_cost_bound_not_level() {
        let r = Registry::new(vec![&CARD, &FILL, &DEMON, &DRIVER]);
        let mut g = setup();
        g.players[0].battle = vec![
            Instance::new(1, vec![CARD.number.into(), DEMON.number.into()]),
            Instance::new(2, vec![DRIVER.number.into()]),
        ];
        g.players[1].battle = vec![Instance::new(20, vec![FILL.number.into()])];
        let mut e = Engine::new(g, &r);
        let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
        finish(&mut e, &r, step, true);
        assert!(e.committed().players[1].battle.is_empty());
    }

    static HIGH_CHEAP: CardDef = CardDef {
        number: "T537-L-HIGH-CHEAP",
        name: "High cheap",
        card_type: CardType::Digimon,
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LOW_EXPENSIVE: CardDef = CardDef {
        number: "T537-L-LOW-EXPENSIVE",
        name: "Low expensive",
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    #[test]
    fn inherited_deletion_selects_high_level_cost_six_and_retains_low_level_cost_seven_at_both_seats()
     {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &DEMON,
            &DRIVER,
            &HIGH_CHEAP,
            &LOW_EXPENSIVE,
        ]);
        for player in [0, 1] {
            let mut g = setup();
            g.turn = player;
            g.memory = if player == 0 { 9 } else { -9 };
            g.players[player].battle = vec![
                Instance::new(1, vec![CARD.number.into(), DEMON.number.into()]),
                Instance::new(2, vec![DRIVER.number.into()]),
            ];
            g.players[1 - player].battle = vec![
                Instance::new(20, vec![HIGH_CHEAP.number.into()]),
                Instance::new(21, vec![LOW_EXPENSIVE.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().players[1 - player].battle.len(), 1);
            assert_eq!(e.committed().players[1 - player].battle[0].iid, 21);
            assert_eq!(
                e.committed().players[1 - player].trash,
                vec![HIGH_CHEAP.number.to_string()]
            );
            assert_eq!(e.committed().memory, if player == 0 { 9 } else { -9 });
        }
    }
}
