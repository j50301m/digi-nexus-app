//! P-056 Rosemon（ロゼモン） — Digimon, green, Lv.6, DP 12000, play 12.
//! Mega / Data / 妖精型.
//! Digivolve: green Lv.5: Cost 4.
//! Effect: ≪吸収進化-2≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-2する） 【進化時】自分のテイマーがいるとき、次の相手のターン終了時まで、相手のデジモン1体はアタックとブロックができない。
//! Inherited: none
//! Security: none

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_056::*;
fn own_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}
fn lock(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK)? else {
        return Ok(Outcome::Nothing);
    };
    let duration = Duration::UntilEndOfOpponentsNextTurn;
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::Attack,
            duration: duration.clone(),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::Block,
            duration,
        },
    ]))
}
pub static CARD: CardDef = CardDef {
    number: "P-056",
    name: "ロゼモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Mega,
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[TypeTrait::FAIRY],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
            heading: None,
            text: PromptText::new(
                "＜Digisorption -2＞ (When one of your Digimon digivolves into this card from your hand, you may suspend 1 of your Digimon to reduce the memory cost of the digivolution by 2.)",
                "≪吸収進化-2≫（自分のデジモンが手札のこのカードに進化するとき、自分のデジモン1体をレストさせることで、支払う進化コストを-2する）",
                "《吸收進化-2》（將我方的數碼寶貝進化為手牌中這張卡片時，使我方1隻數碼寶貝休息，並耗費進化消耗值-2）",
                "《吸收进化-2》（当我方数码宝贝将要进化成手牌中的此卡牌时，可将我方的1只数码宝贝转换为休息状态，并使需支付的进化费用-2）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have a Tamer in play, 1 of your opponent's Digimon can't attack or block until the end of their next turn.",
                "【進化時】自分のテイマーがいるとき、次の相手のターン終了時まで、相手のデジモン1体はアタックとブロックができない。",
                "【進化時】場上存在我方馴獸師時，在下一個對方回合結束前，對方1隻數碼寶貝不能攻擊和格擋。",
                "【进化时】当我方的场上存在驯兽师时，直到下个对方的回合结束时为止，对方的1只数码宝贝无法进行攻击与阻挡。",
            ),
        },
    ],
    properties: &[Property::Digisorption(-2)],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digisorption(ctx, 2, &SUSPEND_GATE, &SUSPEND_PICK),
        }),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(own_tamer)),
                run: |ctx| lock(ctx),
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

    #[test]
    fn successful_digisorption_pays_suspension_and_applies_both_restrictions() {
        let r = registry();
        for accept in [true, false] {
            let mut g = game();
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle = vec![
                inst(1, &[HOST.number]),
                inst(2, &["BT1-085"]),
                inst(3, &[FILL.number]),
            ];
            g.players[1].battle = vec![inst(10, &["ST5-08"])];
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
            let mut s = e.act(a);
            while s == StepResult::AwaitDecision {
                let raw = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        if !accept
                            && matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. })
                        {
                            Answer::Optional(None)
                        } else {
                            Answer::Bool(accept)
                        }
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        Answer::Iids(vec![if options.contains(&3) { 3 } else { 10 }])
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseMode { .. } => Answer::Number(0),
                    other => panic!("unexpected {other:?}"),
                };
                s = answer(&mut e, &r, raw);
            }
            assert_eq!(s, StepResult::Idle);
            assert_eq!(e.committed().memory, if accept { 8 } else { 6 });
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .unwrap()
                    .suspended,
                accept
            );
            assert!(crate::restriction_active(
                e.committed(),
                &r,
                10,
                Restriction::Attack
            ));
            assert!(crate::restriction_active(
                e.committed(),
                &r,
                10,
                Restriction::Block
            ));
        }
    }
    #[test]
    fn without_tamer_the_paid_evolution_has_no_restrictions() {
        let r = registry();
        let mut g = game();
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle = vec![inst(1, &[HOST.number])];
        g.players[1].battle = vec![inst(10, &[HOST.number])];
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
        let mut s = e.act(a);
        while s == StepResult::AwaitDecision {
            let raw = if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                Answer::Bool(false)
            };
            s = answer(&mut e, &r, raw);
        }
        assert_eq!(s, StepResult::Idle);
        assert_eq!(e.committed().memory, 6);
        assert!(!crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Attack
        ));
        assert!(!crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Block
        ));
    }

    #[test]
    fn no_payable_suspension_means_full_digivolution_cost_and_both_locks_expire_together() {
        let r = registry();
        let mut g = game();
        g.players[0].battle = vec![
            inst(1, &[HOST.number]).with_suspended(true),
            inst(2, &["BT1-085"]),
        ];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(10, &["ST5-08"])];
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
        let mut s = e.act(a);
        while s == StepResult::AwaitDecision {
            let a = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![10]),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected {other:?}"),
            };
            s = answer(&mut e, &r, a);
        }
        assert_eq!(s, StepResult::Idle);
        assert_eq!(e.committed().memory, 6);
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Attack
        ));
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Block
        ));
        act(&mut e, &r, Action::Pass);
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Attack
        ));
        assert!(crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Block
        ));
        for _ in 0..5 {
            if e.committed().phase == Phase::Main {
                break;
            }
            act(&mut e, &r, Action::AdvancePhase);
        }
        act(&mut e, &r, Action::Pass);
        assert!(!crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Attack
        ));
        assert!(!crate::restriction_active(
            e.committed(),
            &r,
            10,
            Restriction::Block
        ));
    }
}
