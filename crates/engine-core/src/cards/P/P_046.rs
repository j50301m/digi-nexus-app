//! P-046 Wizardmon（ウィザーモン） — Digimon, purple, Lv.4, DP 5000, play 5.
//! Champion / Data / 魔人型.
//! Digivolve: purple Lv.3: Cost 2.
//! Effect: none
//! Inherited: 【自分のターン】[ターンに1回]自分がオプションカードを使用したとき、メモリーを+1する。
//! Security: none

use crate::cards::prelude::*;

fn option_used(ctx: &Ctx) -> bool {
    matches!(&ctx.event,Event::OptionUsed{player,..} if *player==ctx.controller)
}
pub static CARD: CardDef = CardDef {
    number: "P-046",
    name: "ウィザーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Champion,
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::WIZARD],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you use an Option card, gain 1 memory.",
            "【自分のターン】[ターンに1回]自分がオプションカードを使用したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］我方使用行動卡時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方使用选项卡牌时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOptionUsed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(option_used)),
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
    fn real_option_use_resolves_main_before_the_once_per_turn_memory() {
        let r = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &[CARD.number, HOST.number])];
        g.players[0].hand = vec!["ST2-13".into(), "ST2-13".into()];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        assert_eq!(e.committed().memory, 7);
        let gains: Vec<_> = e
            .events()
            .iter()
            .enumerate()
            .filter_map(|(i, v)| matches!(v, ClientEvent::EffectActivated { .. }).then_some(i))
            .collect();
        assert!(gains.len() >= 2);
        act(
            &mut e,
            &r,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        assert_eq!(e.committed().memory, 8);
    }
    #[test]
    fn top_role_or_opponents_use_do_not_gain_memory() {
        let r = registry();
        for opponent in [false, true] {
            let mut g = game();
            g.turn = if opponent { 1 } else { 0 };
            g.memory = if opponent { -5 } else { 5 };
            g.players[0].battle = vec![inst(1, &[CARD.number])];
            if !opponent {
                g.players[0].battle.push(inst(2, &[FILL.number]));
            }
            if opponent {
                g.players[0].battle[0] = inst(1, &[CARD.number, HOST.number]);
                g.players[1].battle = vec![inst(10, &[FILL.number])];
            }
            g.players[usize::from(opponent)].hand = vec!["ST2-13".into()];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::UseOption {
                    player: usize::from(opponent),
                    hand_idx: 0,
                },
            );
            assert_eq!(e.committed().memory, if opponent { -6 } else { 6 });
        }
    }

    #[test]
    fn activating_a_real_delay_is_not_using_an_option() {
        let r = registry();
        let mut g = game();
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &[CARD.number, HOST.number]),
            inst(2, &["BT6-100"]).with_effect_placement(),
        ];
        let mut e = Engine::new(g, &r);
        let a = Action::ActivateMain { iid: 2 };
        assert!(
            crate::legal_actions(e.committed(), &r)
                .unwrap()
                .contains(&a)
        );
        assert_eq!(e.act(a), StepResult::AwaitDecision);
        let s = answer(&mut e, &r, Answer::Bool(true));
        finish(&mut e, &r, s);
        assert_eq!(e.committed().memory, 8);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert!(!e.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated{inherited_from:Some(card),..} if card.card.as_deref()==Some(CARD.number))));
    }
}
