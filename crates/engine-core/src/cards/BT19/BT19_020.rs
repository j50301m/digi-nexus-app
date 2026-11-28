//! BT19-020 Greymon（グレイモン） — Digimon / Blue·Black / Lv.4 / DP 5000 / play cost 5 / Champion / Virus /
//!   [Dinosaur]/[Blue Flare].
//! Digivolve: Blue·Black Lv.3: Cost 3.
//! [Effect]
//!   ＜Rush＞ (This Digimon can attack the turn it comes into play.)
//!   [On Deletion] If you have 1 or fewer Tamers, you may play 1 [Kiriha Aonuma] from your hand
//!     without paying the cost. Then, ＜Save＞.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)
//! Q&A: Q3076 — you MAY then place this card under the [Kiriha Aonuma] you just played with the
//!   "then" ＜Save＞ part. Q4714 — the "then" part processes even if the "if" condition (1 or fewer
//!   Tamers) isn't met — i.e. ＜Save＞ always happens on this [On Deletion].

use crate::card_query::catalog::bt19_020 as query;
use crate::cards::prelude::*;

/// "[Kiriha Aonuma]" — the named Tamer card (alias-aware exact name).
fn is_kiriha(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// How many Tamers the controller has in play — battle-area instances whose TOP card is a Tamer.
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count()
}

/// effect[0]: "If you have 1 or fewer Tamers, you may play 1 [Kiriha Aonuma] from your hand free."
fn on_deletion_play_kiriha(ctx: &Ctx) -> RunResult {
    let play = if tamer_count(ctx) <= 1 {
        pick_free_play_from_zones_step(ctx, &[Zone::Hand], is_kiriha)?
    } else {
        None
    };
    match play {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _| {
            Ok(ops_or_nothing(
                save_on_deletion_step(ctx)?.into_iter().collect(),
            ))
        })),
        None => Ok(ops_or_nothing(
            save_on_deletion_step(ctx)?.into_iter().collect(),
        )),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT19-020",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::BLUE_FLARE],
    properties: &[Property::Rush],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If you have 1 or fewer Tamers, you may play 1 [Kiriha Aonuma] from your hand without paying the cost. Then, ＜Save＞.",
            "【消滅時】自分のテイマーが1体以下なら、自分の手札から、「蒼沼キリハ」1枚をコストを支払わずに登場できる。その後、≪セーブ≫。",
            "【消滅時】若我方馴獸師在1隻以下，從我方手牌中，1張「蒼沼桐葉」不需耗費消耗值即可登場。之後，《儲存》。",
            "【消灭时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“苍沼切羽”。此后，《保存》。",
        ),
    }],
    effects: &[
        // effect[0]: the conditional optional play.
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_kiriha(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KIRIHA: CardDef = CardDef {
        number: "T-KIR",
        name: "蒼沼キリハ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p1 [Main] effect that deletes iid 1 (drives the [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_colour_or_lines_and_rush() {
        assert_eq!(CARD.digivolve.len(), 2, "two single-colour OR lines");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Rush));
    }

    // Q3076 / 0-Tamer case: deleting Greymon with 0 Tamers + [Kiriha] in hand → play [Kiriha], THEN
    // ＜Save＞ Greymon under that very [Kiriha]. The Save question follows the actual play.
    #[test]
    fn on_deletion_plays_kiriha_then_saves_under_it() {
        let reg = Registry::new(vec![&CARD, &KIRIHA, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50; // the free-played Kiriha gets a fresh iid
        g.players[0].battle.push(inst(1, &["BT19-020"])); // Greymon, 0 Tamers in play
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[0].hand = vec!["T-KIR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { min: 0, .. }
            ) {
                assert!(
                    e.game().players[0].battle.iter().any(|inst| inst
                        .stack()
                        .last()
                        .map(String::as_str)
                        == Some("T-KIR"))
                );
            }
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } => e.answer_choice(Answer::Iids(vec![options[0]])),
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Greymon left the field"
        );
        // The just-played Kiriha is on the board AND Greymon is saved under it.
        let kiriha = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-KIR"))
            .expect("Kiriha played");
        assert!(
            kiriha.stack().iter().any(|x| x == "BT19-020"),
            "Greymon ＜Save＞d under the just-played [Kiriha] (Q3076)"
        );
    }

    // Q4714: with >1 Tamer the play is skipped, but ＜Save＞ still happens (the tail is independent).
    #[test]
    fn save_happens_even_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &KIRIHA, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-020"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].battle.push(inst(3, &["T-KIR"])); // Tamer #1
        g.players[0].battle.push(inst(4, &["T-KIR"])); // Tamer #2 → "1 or fewer" fails
        g.players[0].hand = vec!["T-KIR".into()]; // a hand Kiriha that must NOT be played
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])), // save under Tamer 3
                // Preserve the default order of unrelated pending effects.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-KIR"),
            "hand Kiriha not played (>1 Tamer)"
        );
        let t3 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("Tamer 3");
        assert!(
            t3.stack().iter().any(|x| x == "BT19-020"),
            "＜Save＞ still placed Greymon under a Tamer (Q4714)"
        );
    }

    // Inherited ＜Reboot＞ granted only as a digivolution card under a top.
    #[test]
    fn inherited_reboot() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-020", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["BT19-020"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inherited ＜Reboot＞ on the carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Reboot),
            "not printed on the top card"
        );
    }
}
