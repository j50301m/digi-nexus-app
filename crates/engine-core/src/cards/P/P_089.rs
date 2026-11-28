//! P-089 Amphimon（アンフィモン） — Digimon, blue, play 11.
//! Lv.6, DP 11000, Mega / Data / サイボーグ型.
//! Digivolve: blue Lv.5: Cost 3.
//! Effect: 【進化時】自分の手札の青のカードを3枚まで破棄できる。この効果で破棄した1枚ごとに、相手のデジモンかテイマーの下から選んで1枚破棄できる。その後、次の相手のターン終了まで、下にカードが無い相手のデジモンかテイマー1体はレストできない。【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分のトラッシュから、「ジェリーモン」の記述があるカード3枚をデッキの下に戻すことで、そのアタックを終了させる。
//! Inherited: none
//! Security: none
//! Q4181: Returning fewer than 3 cards cannot meet the optional processing condition.

use crate::cards::prelude::*;

fn opponent_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|c| c.is_digimon() || c.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn lock_bare(ctx: &Ctx) -> RunResult {
    let options = opponent_hosts(ctx)
        .into_iter()
        .filter(|iid| {
            ctx.game
                .instance(iid)
                .is_some_and(|i| i.digivolution_len() == 0)
        })
        .collect();
    let Some(iid) = ctx
        .pick_from_iids_prompt(
            options,
            1,
            1,
            &crate::decision::prompt::catalog::p_089::LOCK_PICK,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Suspend,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}
fn trash_round(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining == 0 {
        return lock_bare(ctx);
    }
    let cards = ctx.choose_under_slots_prompt(
        &opponent_hosts(ctx),
        0,
        1,
        &crate::decision::prompt::catalog::p_089::UNDER_PICK,
    )?;
    if cards.is_empty() {
        return trash_round(ctx, remaining.saturating_sub(1));
    }
    Ok(Outcome::then_sequence(
        Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen { cards, count: None })
            .into_ops(),
        move |ctx, _| trash_round(ctx, remaining.saturating_sub(1)),
    ))
}
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let indices = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Hand,
        CardFilter::any().color(Color::Blue),
        0,
        3,
        &crate::decision::prompt::catalog::p_089::HAND_PICK,
    )?;
    if indices.is_empty() {
        return lock_bare(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: ctx.controller,
            indices,
        }],
        |ctx, applied| trash_round(ctx, applied.trashed_hand_cards().count().min(3)),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "P-089",
    name: "アンフィモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(11),
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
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
                "[When Digivolving] Trash up to 3 blue cards in your hand. For each one, you may trash any 1 card under your opponent's Digimon or Tamers. Then, until the end of your opponent's next turn, 1 of their Digimon or Tamers without cards under it can't suspend.\n",
                "【進化時】自分の手札の青のカードを3枚まで破棄できる。この効果で破棄した1枚ごとに、相手のデジモンかテイマーの下から選んで1枚破棄できる。その後、次の相手のターン終了まで、下にカードが無い相手のデジモンかテイマー1体はレストできない。",
                "【進化時】可以廢除我方手牌中至多3張藍色卡片。以此效果每廢除1張卡片，可以選擇並廢除對方數碼寶貝/馴獸師下面的卡片1張。之後，在下一個對方回合結束前，對方1隻下面沒有卡片的數碼寶貝/馴獸師無法休息。",
                "【进化时】可以丢弃我方手牌中的最多3张蓝色卡牌。通过此效果每丢弃1张卡牌，可以选择对方数码宝贝或驯兽师下方的1张卡牌丢弃。此后，直到下个对方的回合结束为止，对方1只下方没有卡牌的数码宝贝或驯兽师无法转换为休息状态。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by returning 3 cards with [Jellymon] in their texts from your trash to the bottom of the deck, end the attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分のトラッシュから、「ジェリーモン」の記述があるカード3枚をデッキの下に戻すことで、そのアタックを終了させる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從我方廢卡區中，將3張有記載「海蜇獸」的卡片放回卡組下面，即可結束該攻擊。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可从我方的废弃区中，将3张记述有“洁莉兽”的卡牌放回到卡组最下方，并结束该次攻击。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(
                        &crate::decision::prompt::catalog::p_089::RECYCLE_GATE,
                    ),
                    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
                        auto_all: false,
                        opponent: false,
                        accept: |c| crate::card_query::catalog::p_089::JELLYMON_TEXT.matches(&c),
                        count: CostCardCount::Exact(3),
                        prompt: &crate::decision::prompt::catalog::p_089::RECYCLE_PICK,
                        position: CostPlacementPosition::Bottom,
                    }),
                    benefit: &EffectStage::Process(|_, _| {
                        Ok(Outcome::Sequence(vec![Op::EndTheAttack]))
                    }),
                }),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-GHOST-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-GHOST-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST]);
        Registry::new(cards)
    }
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert!(e.decision().unwrap().is_explained());
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let mut twin = Engine::restore(
            serde_json::from_slice(&serde_json::to_vec(&e.snapshot()).unwrap()).unwrap(),
            r,
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                serde_json::to_value(e.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap(),
                serde_json::to_value(twin.event_log().project(crate::EventViewer::Seat(seat)))
                    .unwrap()
            );
        }
        let s = e.resume(a.clone());
        assert_eq!(twin.resume(a), s);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(twin.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(twin.events()).unwrap()
        );
        assert_eq!(e.decision(), twin.decision());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(twin.game(), seat, r).unwrap()).unwrap()
            );
        }
        s
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut s: StepResult, accept: bool) {
        for _ in 0..80 {
            if s != StepResult::AwaitDecision {
                assert_eq!(s, StepResult::Idle);
                return;
            }
            let d = e.decision().unwrap();
            let raw = if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match d.kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                    DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                        Answer::Iids(vec![options[0]])
                    }
                    DecisionKind::ChooseCards { min, .. } => Answer::Indices(
                        (0..usize::from(if accept && *min == 0 { 1 } else { *min })).collect(),
                    ),
                    DecisionKind::ChooseDigimon { options, min, .. } => Answer::Iids(
                        options
                            .iter()
                            .take(usize::from(if accept && *min == 0 { 1 } else { *min }))
                            .copied()
                            .collect(),
                    ),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(accept),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected decision {other:?}"),
                }
            };
            s = answer(e, r, raw);
        }
        panic!("resolution did not finish");
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action, accept: bool) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s, accept);
    }
    fn attack<'a>(e: &mut Engine<'a>, r: &'a Registry, attacker: crate::Iid, accept: bool) {
        act(
            e,
            r,
            Action::Attack {
                attacker,
                target: crate::AttackTargetData::Player,
            },
            accept,
        );
    }

    #[test]
    fn blue_hand_discard_trashes_only_under_cards_across_digimon_and_tamer_then_locks_bare() {
        let r = registry();
        let mut g = game();
        g.players[0].hand = vec![
            CARD.number.into(),
            FILL.number.into(),
            FILL.number.into(),
            FILL.number.into(),
            "P-001".into(),
        ];
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        let mut tamer = inst(10, &[FILL.number, "P-064"]);
        tamer.stack_mut()[0].face_down = true;
        g.players[1].battle = vec![inst(9, &[FILL.number, FILL.number, HOST.number]), tamer];
        let mut e = Engine::new(g, &r);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        let s = answer(&mut e, &r, Answer::Indices(vec![0, 1, 2]));
        finish(&mut e, &r, s, true);
        assert_eq!(e.committed().players[0].trash.len(), 3);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "P-001"));
        assert_eq!(e.committed().players[1].trash.len(), 3);
        assert_eq!(e.committed().players[1].battle[0].stack(), [HOST.number]);
        assert_eq!(e.committed().players[1].battle[1].stack(), ["P-064"]);
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            9,
            Restriction::Suspend
        ));
    }
    #[test]
    fn zero_discard_still_locks_and_duration_survives_next_opponent_turn() {
        let r = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[1].battle = vec![inst(9, &[HOST.number])];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            false,
        );
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            9,
            Restriction::Suspend
        ));
        assert!(e.committed().players[0].trash.is_empty());
        act(&mut e, &r, Action::Pass, false);
        for _ in 0..5 {
            if e.committed().phase == Phase::Main {
                break;
            }
            act(&mut e, &r, Action::AdvancePhase, false);
        }
        assert_eq!(e.committed().turn, 1);
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            9,
            Restriction::Suspend
        ));
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 9, .. }))
        );
        act(&mut e, &r, Action::Pass, false);
        assert!(!crate::restriction_active(
            e.committed(),
            &r,
            9,
            Restriction::Suspend
        ));
    }
    #[test]
    fn exactly_three_printed_text_cards_pay_and_end_only_first_attack() {
        let r = registry();
        for count in [2, 3, 6] {
            let mut g = game();
            g.turn = 1;
            g.memory = -10;
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            g.players[0].trash = vec!["P-064".into(); count];
            g.players[1].battle = vec![inst(9, &[HOST.number]), inst(10, &[HOST.number])];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 9, true);
            assert_eq!(
                e.committed().players[0].security.len(),
                if count >= 3 { 5 } else { 4 }
            );
            let remaining_sources = e.committed().players[0]
                .trash
                .iter()
                .filter(|card| card.number().as_str() == "P-064")
                .count();
            assert_eq!(
                remaining_sources,
                if count >= 3 { count - 3 } else { count }
            );
            let checked_cards = usize::from(count < 3);
            assert_eq!(
                e.committed().players[0].trash.len(),
                remaining_sources + checked_cards
            );
            assert_eq!(
                e.committed().players[0].deck.len(),
                if count >= 3 { 23 } else { 20 }
            );
            if count == 6 {
                attack(&mut e, &r, 10, true);
                assert_eq!(e.committed().players[0].security.len(), 4);
                assert_eq!(
                    e.committed().players[0]
                        .trash
                        .iter()
                        .filter(|card| card.number().as_str() == "P-064")
                        .count(),
                    3
                );
                assert_eq!(e.committed().players[0].trash.len(), 4);
            }
        }
    }
}
