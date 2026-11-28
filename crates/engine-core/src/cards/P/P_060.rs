//! P-060 Angoramon（アンゴラモン） — Digimon, green, Lv.3, DP 3000, play 3.
//! Rookie / Vaccine / 獣型.
//! Digivolve: green Lv.2: Cost 0.
//! Effect: none
//! Inherited: 【アタック時】[ターンに1回]自分の「月夜野瑠璃」がいるとき、メモリー+1。
//! Security: none

use crate::card_query::catalog::p_060 as query;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "P-060",
    name: "アンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::BEAST],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】[每回合1次]",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If you have a [Ruli Tsukiyono] in play, gain 1 memory.",
            "【アタック時】[ターンに1回]自分の「月夜野瑠璃」がいるとき、メモリー+1。",
            "【攻擊時】[每回合1次]場上存在我方的「月夜野瑠璃」時，記憶體+1。",
            "【攻击时】[每回合1次]当我方的场上存在“月夜野瑠璃”时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.game.battle(ctx.controller).any(|i| {
                    ctx.game
                        .live_field_top(ctx.registry, &i.iid())
                        .is_some_and(|card| query::RULI.matches(&card))
                })
            })),
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                }]))
            },
        },
    )],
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
                    DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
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
    fn exact_own_ruli_and_inherited_role_are_required() {
        let r = registry();
        for (owner, tamer, buried, expected) in [
            (0, "BT10-091", true, 6),
            (1, "BT10-091", true, 5),
            (0, "BT1-089", true, 5),
            (0, "BT10-091", false, 5),
        ] {
            let mut g = game();
            g.memory = 5;
            g.players[0].battle = vec![if buried {
                inst(1, &[CARD.number, HOST.number])
            } else {
                inst(1, &[CARD.number])
            }];
            g.players[owner].battle.push(inst(2, &[tamer]));
            let mut e = Engine::new(g, &r);
            attack(&mut e, &r, 1);
            assert_eq!(e.committed().memory, expected);
        }
    }
    #[test]
    fn once_per_turn_is_owned_by_each_physical_copy() {
        let r = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, HOST.number]),
            inst(2, &[CARD.number, HOST.number]),
            inst(3, &["BT10-091"]),
        ];
        let mut e = Engine::new(g, &r);
        attack(&mut e, &r, 1);
        attack(&mut e, &r, 2);
        assert_eq!(e.committed().memory, 7);
    }
    #[test]
    fn the_same_copy_does_not_gain_again_after_real_unsuspension_and_second_attack() {
        let r = registry();
        let mut g = game();
        g.memory = 8;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, "BT1-081"]),
            inst(2, &["BT10-091"]).with_suspended(true),
        ];
        let mut e = Engine::new(g, &r);
        let a = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        let mut s = e.act(a);
        while s == StepResult::AwaitDecision {
            let a = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected {other:?}"),
            };
            s = answer(&mut e, &r, a);
        }
        assert_eq!(s, StepResult::Idle);
        assert_eq!(e.committed().memory, 6);
        assert!(!e.committed().players[0].battle[0].suspended);
        attack(&mut e, &r, 1);
        assert_eq!(e.committed().memory, 6);
    }
}
