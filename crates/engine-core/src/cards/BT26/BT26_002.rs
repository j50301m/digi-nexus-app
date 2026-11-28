//! BT26-002 Budmon / バドモン — digi-egg; green; Lv.2; DP None; play cost None.
//! Form: 幼年期; Attribute: None; Traits: 植物型 / セイバーズ.
//! Digivolve: [].
//! effect (en): none
//! inherited_effect (en): [Your Turn] [Once Per Turn] When effects trash cards from under your Tamers, ＜Draw 1＞.
//! security_effect (en): none
//! effect (ja): none
//! inherited_effect (ja): 【自分のターン】[ターン1回]自分のテイマーの下のカードが効果で破棄されたとき、≪1ドロー≫。
//! security_effect (ja): none
//! effect (zh-Hant): -
//! inherited_effect (zh-Hant): 【我方回合】［每回合1次］我方馴獸師下面的卡片因效果被廢除時，《1抽》。
//! security_effect (zh-Hant): none
//! effect (zh-Hans): none
//! inherited_effect (zh-Hans): 【我方的回合】[每回合1次]当我方驯兽师下方的卡牌因效果被丢弃时，《抽1张卡》。
//! security_effect (zh-Hans): none
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT26-002",
    name: "バドモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    form: Form::InTraining,
    traits: &[TypeTrait::VEGETATION, TypeTrait::DATA_SQUAD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターン1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When effects trash cards from under your Tamers, ＜Draw 1＞.",
            "【自分のターン】[ターン1回]自分のテイマーの下のカードが効果で破棄されたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方馴獸師下面的卡片因效果被廢除時，《1抽》。",
            "【我方的回合】[每回合1次]当我方驯兽师下方的卡牌因效果被丢弃时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::AnyUnderTamerTrashed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                ctx.event
                    .tamer_stored_trashes()
                    .any(|(_, owner)| owner == ctx.controller)
            })),
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-BUD-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T538-BUD-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T538-BUD-DRIVER",
        name: "Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    Ok(Outcome::Sequence(vec![Op::TrashUnderTamerFacedownBottom {
                        tamer: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid, turn: Pid, own_tamer: bool, inherited: bool) -> (Game, Registry) {
        let r = Registry::new(vec![&CARD, &FILL, &TAMER, &DRIVER]);
        let mut g = Game::new();
        g.turn = turn;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = if turn == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g.players[seat].battle.push(Instance::new(
            1,
            if inherited {
                vec![CARD.number.into(), FILL.number.into()]
            } else {
                vec![CARD.number.into()]
            },
        ));
        g.players[turn]
            .battle
            .push(Instance::new(2, vec![DRIVER.number.into()]));
        let mut t = Instance::new(10, vec![TAMER.number.into()]);
        t.stack_mut().insert(0, StackCard::down(FILL.number.into()));
        t.stack_mut().insert(0, StackCard::down(FILL.number.into()));
        t.stack_mut().insert(0, StackCard::down(FILL.number.into()));
        g.players[if own_tamer { seat } else { 1 - seat }]
            .battle
            .push(t);
        (g, r)
    }
    fn trash<'r>(e: &mut Engine<'r>, r: &'r Registry) {
        let mut step = input(e, r, Ok(Action::ActivateMain { iid: 2 }));
        for _ in 0..16 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let choice =
                crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind);
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn own_turn_inherited_observer_draws_only_for_own_tamer_and_only_once() {
        for seat in 0..2 {
            for own_tamer in [false, true] {
                for inherited in [false, true] {
                    let (g, r) = setup(seat, seat, own_tamer, inherited);
                    let mut e = Engine::new(g, &r);
                    trash(&mut e, &r);
                    let draws = usize::from(own_tamer && inherited);
                    assert_eq!(e.committed().players[seat].hand.len(), draws);
                    assert_eq!(e.committed().players[seat].deck.len(), 12 - draws);
                    trash(&mut e, &r);
                    assert_eq!(e.committed().players[seat].hand.len(), draws);
                    assert_eq!(e.committed().players[seat].deck.len(), 12 - draws);
                    assert_eq!(
                        e.committed().players[if own_tamer { seat } else { 1 - seat }]
                            .trash
                            .iter()
                            .filter(|card| card.as_str() == FILL.number)
                            .count(),
                        2
                    );
                }
            }
        }
    }
    #[test]
    fn opponent_turn_trash_does_not_draw_or_spend_the_next_own_turn_use() {
        for seat in 0..2 {
            let (g, r) = setup(seat, 1 - seat, true, true);
            let mut e = Engine::new(g, &r);
            trash(&mut e, &r);
            assert!(e.committed().players[seat].hand.is_empty());
            input(&mut e, &r, Ok(Action::Pass));
            let mut g = e.committed().clone();
            g.players[1 - seat].battle.retain(|i| i.iid != 2);
            g.players[seat]
                .battle
                .push(Instance::new(2, vec![DRIVER.number.into()]));
            let mut e = Engine::new(g, &r);
            let before = e.committed().players[seat].hand.len();
            trash(&mut e, &r);
            assert_eq!(e.committed().players[seat].hand.len(), before + 1);
        }
    }
}
