//! Atho, René & Por / アト＆ルネ＆ポル Token — Digimon; white; DP 6000.
//! No printed level, play cost, form, attribute, traits or evolution requirements.
//! Keywords: ＜Reboot＞ ＜Blocker＞ ＜Decoy(Red)/(Black)＞.
//! Keywords (ja): ≪再起動≫ ≪ブロッカー≫ ≪デコイ《赤》/《黒》≫.
//! Keywords (zh-Hant): 《再起動》《格擋》《誘餌《紅》/《黑》》.
//! Keywords (zh-Hans): 《重启》《阻挡者》《诱饵<红色>/<黑色>》.
//! Inherited: none. Security: none.
//! Official Token 15; §4-21; Q7244.
use crate::cards::prelude::*;
pub static CARD: CardDef = CardDef {
    number: "EX13-AthoRenePorToken",
    name: "アト＆ルネ＆ポル",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    dp: CardNumber::new(6000),
    token: true,
    properties: &[
        Property::Reboot,
        Property::Blocker,
        Property::Decoy {
            colors: &[Color::Red, Color::Black],
            traits: &[],
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T540-TOKEN-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T540-TOKEN-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T540-TOKEN-RED",
        name: "Red",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T540-TOKEN-ATTACKER",
        name: "Attacker",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        ..CardDef::EMPTY
    };
    static DRIVER: CardDef = CardDef {
        number: "T540-TOKEN-DRIVER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(ctx
                        .all_digimons(Filter::opponent_digimon())
                        .first()
                        .cloned()
                        .map_or(Outcome::Nothing, |iid| {
                            Outcome::Sequence(vec![Op::Delete { iid }])
                        }))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut g = Game::new();
        g.turn = actor;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 100;
        g.memory = 8 * if actor == 0 { 1 } else { -1 };
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        mut s: StepResult,
        accept: bool,
        block: bool,
    ) {
        for _ in 0..64 {
            if s != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if d.prompt.intent == PickIntent::Block {
                Answer::Iids(if block { vec![2] } else { vec![] })
            } else if let DecisionKind::ChoosePendingEffect { options } = &d.kind {
                Answer::Number(if accept { 0 } else { options.len() as i32 })
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else if !accept && matches!(d.kind, DecisionKind::YesNo) {
                Answer::Bool(false)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            s = answer(e, r, a);
        }
        assert_eq!(s, StepResult::Idle, "{:?}", e.decision());
    }
    #[test]
    fn real_block_protects_security_and_a_deleted_token_leaves_the_game() {
        let r = Registry::new(vec![&CARD, &ATTACKER, &FILL, &SEC]);
        for seat in 0..2 {
            for block in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![Instance::new(2, vec![CARD.number.into()])];
                g.players[1 - seat].battle = vec![Instance::new(20, vec![ATTACKER.number.into()])];
                let mut e = Engine::new(g, &r);
                let s = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                finish(&mut e, &r, s, true, block);
                assert_eq!(
                    e.committed().players[seat].security.len(),
                    if block { 5 } else { 4 }
                );
                assert_eq!(e.committed().players[seat].battle.is_empty(), block);
                assert!(
                    !e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == CARD.number)
                );
            }
        }
    }
    #[test]
    fn reboot_actually_unsuspends_at_the_opponents_turn_opening() {
        let r = Registry::new(vec![&CARD, &RED, &FILL, &SEC]);
        for seat in 0..2 {
            for token in [false, true] {
                let mut g = setup(seat);
                g.players[seat].battle = vec![
                    Instance::new(2, vec![if token { CARD.number } else { RED.number }.into()])
                        .with_suspended(true),
                ];
                let mut e = Engine::new(g, &r);
                let s = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, s, false, false);
                assert_eq!(e.committed().turn, 1 - seat);
                assert_eq!(e.committed().players[seat].battle[0].suspended, !token);
            }
        }
    }
    #[test]
    fn decoy_can_sacrifice_the_token_to_save_a_red_digimon_from_an_opponents_effect() {
        let r = Registry::new(vec![&CARD, &RED, &DRIVER, &FILL, &SEC]);
        for seat in 0..2 {
            for accept in [false, true] {
                let mut g = setup(1 - seat);
                g.players[seat].battle = vec![
                    Instance::new(1, vec![RED.number.into()]),
                    Instance::new(2, vec![CARD.number.into()]),
                ];
                g.players[1 - seat].battle = vec![Instance::new(9, vec![DRIVER.number.into()])];
                let mut e = Engine::new(g, &r);
                let s = input(&mut e, &r, Ok(Action::ActivateMain { iid: 9 }));
                finish(&mut e, &r, s, accept, false);
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1),
                    accept
                );
                assert_eq!(
                    e.committed().players[seat]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2),
                    !accept
                );
                assert!(
                    !e.committed().players[seat]
                        .trash
                        .iter()
                        .any(|c| c == CARD.number)
                );
            }
        }
    }
    #[test]
    fn official_token_has_missing_level_and_cost() {
        assert!(CARD.token);
        assert_eq!(CARD.dp, 6000);
        assert!(!CARD.level.exists());
        assert!(!CARD.play_cost.exists());
        assert!(CARD.traits.is_empty() && CARD.digivolve.is_empty());
    }
}
