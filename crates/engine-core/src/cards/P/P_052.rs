//! P-052 Vikemon（ヴァイクモン） — Digimon, blue, Lv.6, DP 11000, play 12.
//! Mega / Free / 獣人型.
//! Digivolve: blue Lv.5: Cost 4.
//! Effect: 【進化時】自分のテイマーがいるとき、次の相手のターン終了時まで、進化元を持たない相手のデジモン3体まではアタックできない。 【アタック時】[ターンに1回]進化元を持たない相手のデジモン1体を手札に戻す。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_052::*;
fn own_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}
fn restrict(ctx: &Ctx) -> RunResult {
    let targets = ctx.pick_digimons_prompt(
        Filter::opponent_digimon().max_digivolution_cards(0),
        0,
        3,
        &LOCK,
    )?;
    Ok(Outcome::Sequence(
        targets
            .into_iter()
            .map(|iid| Op::Restrict {
                iid,
                restriction: Restriction::Attack,
                duration: Duration::UntilEndOfOpponentsNextTurn,
            })
            .collect(),
    ))
}
fn bounce(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_digivolution_cards(0),
            false,
            &BOUNCE,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "P-052",
    name: "ヴァイクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Mega,
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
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
                "[When Digivolving] If you have a Tamer in play, up to 3 of your opponent's Digimon with no digivolution cards can't attack until the end of your opponent's next turn.",
                "【進化時】自分のテイマーがいるとき、次の相手のターン終了時まで、進化元を持たない相手のデジモン3体まではアタックできない。",
                "【進化時】場上存在我方馴獸師時，在下一個對方回合結束前，對方至多3隻未持有進化元的數碼寶貝無法攻擊。",
                "【进化时】当我方的场上存在驯兽师时，直到下个对方的回合结束时为止，对方最多3只没有进化源的数码宝贝无法攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Return 1 of your opponent's Digimon with no digivolution cards to its owner's hand.",
                "【アタック時】[ターンに1回]進化元を持たない相手のデジモン1体を手札に戻す。",
                "【攻擊時】［每回合1次］將對方1隻未持有進化元的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]将对方1只没有进化源的数码宝贝放回到其手牌中。",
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
                condition: Some(EffectCondition::AtActivation(own_tamer)),
                run: |ctx| restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    // Artificial support cards isolate the authored effect while public actions execute normally.
    static FILL: CardDef = CardDef {
        number: "T-P-LATE-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-P-LATE-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Green,
            Color::Yellow,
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
    fn inst(iid: u32, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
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
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(e.committed(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.committed(), seat, r).unwrap())
                    .unwrap()
            );
        }
        *e = restored;
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                assert_eq!(step, StepResult::Idle);
                return;
            }
            let a = if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    DecisionKind::ChooseCards { min, .. } => {
                        Answer::Indices((0..usize::from(*min)).collect())
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        Answer::Iids(options.iter().take(usize::from(*min)).copied().collect())
                    }
                    DecisionKind::ChooseGrouped { .. } => Answer::Indices(vec![0]),
                    DecisionKind::OrderCards {
                        selected,
                        constraints,
                        ..
                    } => Answer::Indices(constraints.complete_order(selected, &[]).unwrap()),
                    DecisionKind::YesNo => Answer::Bool(false),
                    DecisionKind::Confirm => Answer::Bool(true),
                    other => panic!("unexpected {other:?}"),
                }
            };
            step = answer(e, r, a);
        }
        panic!("did not finish: {:?}", e.decision());
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) {
        assert!(crate::legal_actions(e.committed(), r).unwrap().contains(&a));
        let s = e.act(a);
        finish(e, r, s);
    }

    fn attack<'a>(e: &mut Engine<'a>, r: &'a Registry, attacker: u32) {
        act(
            e,
            r,
            Action::Attack {
                attacker,
                target: crate::AttackTargetData::Player,
            },
        );
    }

    #[test]
    fn digivolution_requires_own_live_tamer() {
        let r = registry();
        for tamer in [true, false] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![inst(1, &[HOST.number])];
            if tamer {
                g.players[0].battle.push(inst(2, &["BT1-085"]));
            }
            g.players[1].battle = vec![
                inst(10, &[FILL.number]),
                inst(11, &[FILL.number, HOST.number]),
            ];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
            );
            assert!(!crate::restriction_active(
                e.committed(),
                &r,
                11,
                Restriction::Attack
            ));
            if tamer {
                assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            }
        }
    }

    #[test]
    fn attack_bounces_only_a_target_without_sources_and_restores_the_pick() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![
            inst(10, &[FILL.number]),
            inst(11, &[FILL.number, HOST.number]),
        ];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
        assert_eq!(e.committed().players[1].hand.len(), 1);
    }

    #[test]
    fn a_chosen_underless_target_stays_locked_after_real_digivolution_until_opponent_turn_ends() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![inst(1, &[HOST.number]), inst(2, &["BT1-085"])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(10, &[FILL.number])];
        g.players[1].hand = vec!["ST2-06".into()];
        let mut e = Engine::new(g, &r);
        let a = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        let s = answer(&mut e, &r, Answer::Iids(vec![10]));
        finish(&mut e, &r, s);
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Attack
        ));
        act(&mut e, &r, Action::Pass);
        for _ in 0..5 {
            if e.committed().phase == Phase::Main {
                break;
            }
            act(&mut e, &r, Action::AdvancePhase);
        }
        assert_eq!(e.committed().turn, 1);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 10,
            },
        );
        assert_eq!(e.committed().players[1].battle[0].stack().len(), 2);
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Attack
        ));
        assert!(
            !crate::legal_actions(e.committed(), &r)
                .unwrap()
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 10, .. }))
        );
        act(&mut e, &r, Action::Pass);
        assert!(!crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Attack
        ));
    }
}
