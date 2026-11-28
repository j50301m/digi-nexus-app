//! P-088 Siriusmon（シリウスモン） — Digimon, red, play 11.
//! Lv.6, DP 11000, Mega / Vaccine / 光竜型.
//! Digivolve: red Lv.5: Cost 3.
//! Effect: 【進化時】自分の手札から、名称に「ガンマモン」を含むカード1枚をこのデジモンの進化元の下に置くことで、このターンの間、このデジモンをDP+2000。【アタック時】DP6000以下の相手のデジモン1体を消滅させる。このデジモンのDPが12000以上なら、代わりにDP6000以下の相手のデジモン2体を消滅させる。
//! Inherited: none
//! Security: none
//! Q4180: With 12000 DP or more, choose 2 qualifying targets whenever possible.

use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "P-088",
    name: "シリウスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    play_cost: CardNumber::new(11),
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[TypeTrait::LIGHT_DRAGON],
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
                "[When Digivolving] By placing 1 card with [Gammamon] in its name from your hand as this Digimon's bottom digivolution card, this Digimon gets +2000 DP for the turn.\n",
                "【進化時】自分の手札から、名称に「ガンマモン」を含むカード1枚をこのデジモンの進化元の下に置くことで、このターンの間、このデジモンをDP+2000。",
                "【進化時】從我方手牌中，將1張名稱包含「伽馬獸」的卡片放置到此數碼寶貝的進化元下面，在這個回合，此數碼寶貝的DP值+2000。",
                "【进化时】可从我方的手牌中，将1张名称中包含“伽马兽”的卡牌置于此数码宝贝的进化源最下方，本回合中，此数码宝贝的DP+2000。\n",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 6000 DP or less. If this Digimon has 12000 DP or more, delete 2 such Digimon instead.",
                "【アタック時】DP6000以下の相手のデジモン1体を消滅させる。このデジモンのDPが12000以上なら、代わりにDP6000以下の相手のデジモン2体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值6000以下的數碼寶貝。若此數碼寶貝的DP值在12000以上，則替換成消滅對方2隻DP值6000以下的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于6000的数码宝贝。若此数码宝贝的DP为12000或更高，则效果改为消灭对方2只DP不高于6000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::By(CostClause {
                    clause: CostClauseId::By(0),
                    offer: CostOffer::Optional(
                        &crate::decision::prompt::catalog::p_088::PLACE_GATE,
                    ),
                    payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
                        accept: |c| crate::card_query::catalog::p_088::GAMMAMON.matches(&c),
                        bottom: true,
                        prompt: &crate::decision::prompt::catalog::p_088::PLACE_PICK,
                    }),
                    benefit: &EffectStage::Process(|ctx, _| {
                        let Some(iid) = ctx.self_iid.clone() else {
                            return Ok(Outcome::Nothing);
                        };
                        Ok(Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: 2000,
                            duration: Duration::ThisTurn,
                        }]))
                    }),
                }),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(Outcome::Nothing);
                    };
                    let count = if ctx.dp(&me).at_least(12000) { 2 } else { 1 };
                    let targets = ctx.pick_digimons_prompt(
                        Filter::opponent_digimon()
                            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
                        count,
                        count,
                        &crate::decision::prompt::catalog::p_088::DELETE_PICK,
                    )?;
                    Ok(Outcome::Sequence(
                        Simultaneous::Delete { targets }.into_ops(),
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

    static GAMMA_OPTION: CardDef = CardDef {
        number: "T-GHOST-GAMMA-OPTION",
        name: "ガンマモン補助",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    #[test]
    fn hand_card_with_name_fragment_can_pay_including_option_and_must_be_bottom() {
        let mut cards = crate::cards::all_cards();
        cards.extend([&FILL, &HOST, &GAMMA_OPTION]);
        let r = Registry::new(cards);
        for accept in [true, false] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into(), GAMMA_OPTION.number.into()];
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                accept,
            );
            assert_eq!(
                crate::effective_dp(e.committed(), &r, 1),
                if accept { 13000 } else { 11000 }
            );
            assert_eq!(
                e.committed().players[0].battle[0].stack(),
                if accept {
                    vec![GAMMA_OPTION.number, HOST.number, CARD.number]
                } else {
                    vec![HOST.number, CARD.number]
                }
            );
            assert_eq!(e.committed().memory, 7);
        }
    }
    #[test]
    fn dp_threshold_changes_mandatory_deletion_count_and_above_cap_survives() {
        let r = registry();
        for boosted in [false, true] {
            let mut g = game();
            let sources = if boosted {
                vec!["P-059", CARD.number]
            } else {
                vec![CARD.number]
            };
            g.players[0].battle = vec![inst(1, &sources)];
            if boosted {
                g.players[0]
                    .battle
                    .push(inst(2, &["P-062"]).with_suspended(true));
            }
            g.players[1].battle = vec![
                inst(8, &[FILL.number]),
                inst(9, &[HOST.number]),
                inst(10, &["P-090"]),
            ];
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1, false);
            assert_eq!(
                e.committed().players[1].battle.len(),
                if boosted { 1 } else { 2 }
            );
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            let deleted = e
                .events()
                .iter()
                .filter(|event| {
                    matches!(event,
                        ClientEvent::Deleted { card, cause: Cause::Effect, .. }
                        if matches!(card.iid, Some(8 | 9))
                    )
                })
                .count();
            assert_eq!(deleted, if boosted { 2 } else { 1 });
            assert_eq!(e.committed().players[1].security.len(), 4);
            assert_eq!(e.committed().players[1].trash.len(), deleted + 1);
        }
    }
}
