//! BT11-098 Maelstrom（メイルシュトローム） — Blue Option, play cost 5.
//! Effect: [Main] You may play 1 blue Digimon card from one of your blue Digimon's digivolution cards
//!           without paying the cost. Then, if you have a Digimon with [Seadramon] in its name in play,
//!           return 1 of your opponent's level 4 or lower Digimon to the bottom of its owner's deck.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q2130.

use crate::card_query::catalog::bt11_098 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_098::PLAY_PICK;
use crate::decision::prompt::catalog::bt11_098::RETURN_PICK;

/// "a blue Digimon card" — the card category is Digimon and it has the Blue colour.
fn blue_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Blue)
}

fn main_maelstrom(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // 1. Gather blue-Digimon digivolution cards under the controller's BLUE field Digimon.
    let mut cands: Vec<(Iid, usize)> = Vec::new();

    for inst in ctx.game.battle(me) {
        // The host must itself be a BLUE Digimon ("one of YOUR blue Digimon's digivolution cards").
        let host_is_blue_digimon = top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() && d.has_color(Color::Blue));
        if !host_is_blue_digimon {
            continue;
        }
        for (pos, d) in inst.under_cards(ctx.registry) {
            if blue_digimon(d) {
                cands.push((inst.iid(), pos));
            }
        }
    }
    if !cands.is_empty() {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(&cands, (0, 1), &PLAY_PICK),
        )?;
        if let Some(selected) = picked.first().cloned() {
            ops.push(Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            });
        }
    }
    if ops.is_empty() {
        return return_after_play(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| return_after_play(ctx)))
}

fn return_after_play(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let field_seadramon = ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() && d.matches_name(&query::NAME_CONTAINS_SEADRAMON))
    });
    if field_seadramon
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &RETURN_PICK)?
    {
        ops.push(Op::ReturnToDeckBottom { iid, top: false });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT11-098",
    name: "メイルシュトローム",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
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
                "[Main] You may play 1 blue Digimon card from one of your blue Digimon's digivolution cards without paying the cost. Then, if you have a Digimon with [Seadramon] in its name in play, return 1 of your opponent's level 4 or lower Digimon to the bottom of its owner's deck.",
                "【メイン】青の自分のデジモンの進化元から、青のデジモンカード1枚をコストを支払わずに登場できる。その後、名称に「シードラモン」を含む自分のデジモンがいるとき、Lv.4以下の相手のデジモン1体をデッキの下に戻す。",
                "【主要】從我方藍色數碼寶貝的進化元中，1張藍色數碼寶貝卡不需耗費消耗值即可登場。之後，場上存在我方名稱包含「海龍獸」的數碼寶貝時，將對方1隻Lv.4以下的數碼寶貝放回卡組下面。",
                "【主要】可以从我方蓝色数码宝贝的进化源中，不支付费用登场1张蓝色数码宝贝卡牌。此后，当我方场上存在名称中包含“海龙兽”的数码宝贝时，将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_maelstrom(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_maelstrom(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A blue host Digimon (Lv.4) holding blue digivolution cards.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain blue Digimon digivolution card (not a Seadramon).
    static UNDER_BLUE: CardDef = CardDef {
        number: "T-UB",
        name: "Underbluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue [Seadramon]-name Digimon digivolution card.
    static UNDER_SEA: CardDef = CardDef {
        number: "T-SEA",
        name: "シードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [Main]: play a blue [Seadramon] under-card → it counts (Q2130) → return clause fires (≤Lv4 only).
    #[test]
    fn main_plays_seadramon_then_returns_le4() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER_SEA, &OPP4, &OPP5]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-098".into()];
        // host (blue Lv.4) holding a Seadramon digivolution card (no field Seadramon yet).
        g.players[0].battle.push(inst(1, &["T-SEA", "T-HOST"]));
        g.players[1].battle.push(inst(10, &["T-O4"])); // Lv4 → returnable
        g.players[1].battle.push(inst(11, &["T-O5"])); // Lv5 → NOT returnable
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the under-card
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Seadramon
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-SEA")),
                        "the Seadramon must enter before the return question"
                    );
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv≤4 is returnable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Seadramon was played as a new Digimon (host kept only its top).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SEA")),
            "the Seadramon was played from under the host"
        );
        // Q2130: the just-played Seadramon counted → the Lv4 opponent returned to deck bottom.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv4 returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv5 survives"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "returned to deck bottom"
        );
    }

    // [Main]: play a NON-Seadramon under-card with no field Seadramon → return clause does NOT fire.
    #[test]
    fn main_no_seadramon_skips_return() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER_BLUE, &OPP4]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-098".into()];
        g.players[0].battle.push(inst(1, &["T-UB", "T-HOST"]));
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_return_pick = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => {
                    saw_return_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !saw_return_pick,
            "no [Seadramon] in play → no return clause"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "Lv4 untouched"
        );
    }

    // Regression: "one of your blue Digimon's digivolution cards" — the HOST's colour is
    // its CURRENT colour. A printed-red host an effect made blue (§2-2 gained colour, Q1728) IS a
    // blue Digimon, so its blue under-card is offered and played. (The printed read answered "red"
    // and offered nothing.)
    #[test]
    fn main_offers_under_card_of_a_host_that_is_blue_only_by_effect() {
        let reg = Registry::new(vec![&CARD, &OPP4, &UNDER_BLUE]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-098".into()];
        let mut host = inst(1, &["T-UB", "T-O4"]); // host printed RED (also the §4-22 source)
        host.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Blue),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(host);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UB".to_string()]),
            "the host is blue NOW ⇒ its blue under-card was played as a new Digimon"
        );
    }

    // [Main]: a pre-existing field [Seadramon] makes the return fire even when no under-card is played.
    #[test]
    fn main_field_seadramon_returns_even_without_play() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER_SEA, &OPP4]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-098".into()];
        // a field Seadramon (the §4-22 blue colour source too) — but NO under-cards to play.
        g.players[0].battle.push(inst(1, &["T-SEA"]));
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "field Seadramon → return fired (no play needed)"
        );
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER_SEA, &OPP4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-HOST"])); // p1 attacker
        g.players[0].security = vec!["BT11-098".into()];
        // p0 (defender / security owner) has a field Seadramon so the return clause can fire.
        g.players[0].battle.push(inst(2, &["T-SEA"]));
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional play
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] ran the [Main] return (security owner's field Seadramon)"
        );
    }
}
