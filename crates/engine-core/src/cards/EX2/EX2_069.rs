//! EX2-069 Fist of the Beast King（獣王拳） — Option / Blue / play 2.
//! [Effect]
//!   While you have a Digimon with [Beelzemon] in its name in play, you may use this card without
//!     meeting its color requirements.
//!   [Main] Unsuspend 1 of your Digimon with [Leomon] or [Beelzemon] in its name.
//! [Inherited] (none)
//! [Security] [Security] Activate this card's [Main] effect.
//!
//! References: §4-22.

use crate::card_query::catalog::ex2_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_069::UNSUSPEND_PICK;

/// "a Digimon with [Beelzemon] in its name in play" — the bespoke colour-requirement waiver.
fn beelzemon_color_waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.is_digimon() && d.matches_name(&query::NAME_CONTAINS_BEELZEMON)
    })
}

fn main_unsuspend(ctx: &Ctx) -> RunResult {
    // The printed name condition applies regardless of orientation (§1-3-3).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            ctx.matches_name(iid, &query::NAME_CONTAINS_LEOMON)
                || ctx.matches_name(iid, &query::NAME_CONTAINS_BEELZEMON)
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let picked = ctx.pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::Unsuspend { targets: picked }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-069",
    name: "獣王拳",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    color_waiver: Some(beelzemon_color_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Unsuspend 1 of your Digimon with [Leomon] or [Beelzemon] in its name.",
                "【メイン】名称に「レオモン」か「ベルゼブモン」を含む自分のデジモン1体をアクティブにする。",
                "【主要】將我方1隻名稱包含「獅子獸」或「墮天地獄獸」的數碼寶貝置為活動狀態。",
                "【主要】将我方1只名称中包含“狮子兽”或“别西卜兽”的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_unsuspend(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEOMON: CardDef = CardDef {
        number: "T-LEO",
        name: "レオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BEELZE: CardDef = CardDef {
        number: "T-BEELZE",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &LEOMON, &BEELZE, &OTHER, &FILL])
    }

    // [Main]: unsuspend a suspended [Leomon]; a non-named Digimon is not a legal target.
    #[test]
    fn main_unsuspends_named_digimon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX2-069".into()];
        g.players[0].battle.push(inst(1, &["T-LEO"], true)); // blue → satisfies §4-22; suspended target
        g.players[0].battle.push(inst(3, &["T-OTH"], true)); // suspended but not named
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&1) && !options.contains(&3),
                        "only [Leomon] offered"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(!is_suspended(c, 1), "Leomon unsuspended");
        assert!(is_suspended(c, 3), "the non-named Digimon stays suspended");
    }

    // Colour-requirement waiver: with only a (purple) [Beelzemon] Digimon in play and no blue
    // source, the blue option is still usable — and unsuspends that Beelzemon.
    #[test]
    fn beelzemon_waives_colour_requirement() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX2-069".into()];
        g.players[0].battle.push(inst(1, &["T-BEELZE"], true)); // purple waiver source + target
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "the [Beelzemon] Digimon waives the blue colour requirement"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!is_suspended(e.committed(), 1), "Beelzemon unsuspended");
    }

    // [Security]: flipping this card in security activates its [Main] — unsuspend a named Digimon.
    #[test]
    fn security_activates_main() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; p0 is defending
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OTH"], false)); // attacker
        g.players[0].battle.push(inst(2, &["T-BEELZE"], true)); // p0's suspended [Beelzemon]
        g.players[0].security = vec!["EX2-069".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !is_suspended(e.committed(), 2),
            "[Security] unsuspended p0's Beelzemon"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    #[test]
    fn selection_b_main_and_security_keep_active_named_targets() {
        let leo = &crate::cards::card_bt1_035::CARD;
        let plain = &crate::cards::card_st1_03::CARD;
        assert_eq!(
            (leo.name, leo.colors, leo.dp),
            ("レオモン", &[Color::Blue][..], CardNumber::new(5000))
        );
        let registry = Registry::new(vec![&CARD, leo, plain]);
        for security in [false, true] {
            for chosen in [1, 2] {
                let mut game = selection_b_game();
                game.players[0].battle = vec![
                    selection_b_instance(1, &[leo.number], false),
                    selection_b_instance(2, &[leo.number], true),
                    selection_b_instance(3, &[plain.number], true),
                ];
                let action = if security {
                    game.turn = 1;
                    game.memory = -10;
                    game.players[1].battle = vec![selection_b_instance(10, &[plain.number], false)];
                    game.players[0].security = vec![SecCard::down(CARD.number.into())];
                    Action::Attack {
                        attacker: 10,
                        target: crate::AttackTargetData::Player,
                    }
                } else {
                    game.players[0].hand = vec![CARD.number.into()];
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    }
                };
                let mut engine = Engine::new(game, &registry);
                let mut saw = false;
                selection_b_drive(&mut engine, &registry, action, |d, _| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[1, 2]);
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                });
                assert!(saw);
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 2 && i.suspended == (chosen != 2))
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 3 && i.suspended),
                    "wrong-name card remains unchosen"
                );
            }
        }
    }
}
