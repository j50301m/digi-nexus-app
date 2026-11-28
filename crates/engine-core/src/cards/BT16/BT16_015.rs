//! BT16-015 Phoenixmon (X Antibody)（ホウオウモンX抗体） — Digimon / Red / Lv.6 / DP 13000 / play 13 / Mega / Vaccine /
//!   [Holy Beast]/[X-Antibody].
//! Digivolve: Red Lv.5: Cost 5.
//! Effect: [Special Digivolution Condition] [Digivolve] [Phoenixmon]: Cost 2
//!         [When Digivolving] ＜Blitz＞
//!         [Your Turn] While [Phoenixmon] or [X Antibody] is in this Digimon's digivolution cards,
//!           attach [End of Attack] to all of this Digimon's [On Deletion] effects.
//!         [On Deletion] You may play 1 11000 DP or lower red Digimon card with [Avian], [Bird],
//!           [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits from your
//!           hand without paying the cost. Delete 1 of your opponent's Digimon with as much or less DP
//!           as the Digimon this effect played.
//! Inherited: (none)
//! Security: (none)
//! Q2614: added timing does not satisfy a deletion-cause condition.
//! Q2615: a pending effect cannot activate after losing its added timing.

use crate::card_query::catalog::bt16_015 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_015::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_015::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_015::PLAY_PICK;

/// 「特徴に「鳥」/「獣」を含む赤のDP11000以下のデジモンカード」 — Q3377: 「鳥」 covers 鳥型/
/// ヒナ鳥型/巨鳥型/鳥竜型…, 「獣」 covers 獣型/獣人型/海獣型/聖獣型/四聖獣…
fn playable_red_bird_beast(d: LiveCard<'_>) -> bool {
    if d.printed_card_type() != CardType::Digimon || !d.printed_colors().contains(&Color::Red) {
        return false;
    }
    // "11000 DP or less" — ruling 57 invariant A: a DP-less card satisfies no DP bound at all
    // (§2-5-3 / Q6267), so it fails this gate rather than passing it as "not more than 11000".
    if !d.is_dp_at_most(11000) {
        return false;
    }
    crate::card_query::catalog::bt16_015::TRAIT_CONTAINS_1.matches(&d)
        || crate::card_query::catalog::bt16_015::TRAIT_CONTAINS_2.matches(&d)
}

fn added_end_of_attack_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance().is_some_and(|inst| {
        inst.under_cards(pctx.registry).any(|(_, card)| {
            card.matches_name(&query::PRINTED_1) || card.matches_name(&query::PRINTED_2)
        })
    })
}

fn when_digivolving_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

/// The printed play-then-delete program, including any added timings.
fn on_deletion_box(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "you may play 1 …" — labeled yes/no gate, then a labeled pick (skip if no candidate).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(playable_red_bird_beast))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&choice) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, _)) = cands.get(choice) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index: hand_index,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            |ctx, applied| {
                let Some(played) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing);
                };
                let cap = ctx.dp(&played);
                if !cap.exists() {
                    return Ok(Outcome::Nothing);
                }
                Ok(
                    match ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().max_dp(cap),
                        false,
                        &DELETE_PICK,
                    )? {
                        Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                        None => Outcome::Nothing,
                    },
                )
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT16-015",
    name: "ホウオウモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Phoenixmon]: Cost 2 — bare name.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ホウオウモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: added_end_of_attack_condition,
            grants: &[Modifier::AddTiming {
                from: When::OnDeletion,
                added: When::EndOfAttack,
            }],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Blitz＞",
                "【進化時】≪進撃≫",
                "【進化時】《進擊》",
                "【进化时】《进击》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 11000 DP or lower red Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits from your hand without paying the cost. Delete 1 of your opponent's Digimon with as much or less DP as the Digimon this effect played.",
                "【消滅時】自分の手札から、特徴に「鳥」/「獣」を含む赤のDP11000以下のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【消滅時】從我方手牌中，1張含有「鳥」/「獸」特徵紅色DP值11000以下的數碼寶貝卡不需耗費消耗值即可登場。消滅對方1隻DP值低於等於以此效果登場的數碼寶貝的數碼寶貝。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张特征中包含“鸟”/“兽”且DP不高于11000的红色数码宝贝卡牌。消灭对方1只DP不高于通过此效果登场的数码宝贝DP的数码宝贝。",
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
                condition: None,
                run: |ctx| when_digivolving_blitz(ctx),
            },
        ),
        // The printed [On Deletion] box (always runs at deletion).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_box(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A red [Bird] Digimon (DP 6000) to play from hand free.
    static RED_BIRD: CardDef = CardDef {
        number: "T-RBIRD",
        name: "RedBirdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    // A red Digimon whose traits contain neither 「鳥」 nor 「獣」.
    static RED_SEA: CardDef = CardDef {
        number: "T-RSEA",
        name: "RedSeamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC], // no trait contains 「鳥」 or 「獣」
        ..CardDef::EMPTY
    };
    // A [Phoenixmon]-named Lv.5 digivolution source (the bracket's first half).
    static PHOENIX5: CardDef = CardDef {
        number: "T-PHX5",
        name: "ホウオウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // BT9-109's shape: an Option NAMED [X Antibody] with no [X-Antibody] trait (Q1827).
    static XAB_OPTION: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // The inverse fixture: the [X-Antibody] TRAIT under a name matching NEITHER bracket.
    static XTRAIT5: CardDef = CardDef {
        number: "T-XT5",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static OPP_5K: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤ 6000 → deletable
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_8K: CardDef = CardDef {
        number: "T-O8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // > 6000 → NOT deletable by a 6000 played Digimon
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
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

    // [On Deletion]: Phoenixmon X is deleted → play a red [Bird] (6000) from hand free, then delete
    // an opponent ≤6000 (the 5000 one; the 8000 is too big).
    #[test]
    fn on_deletion_plays_red_bird_then_deletes_le_played_dp() {
        let reg = Registry::new(vec![&CARD, &RED_BIRD, &OPP_5K, &OPP_8K, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — Phoenixmon (p0) is deleted by p1's effect
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-015"])); // Phoenixmon X (to be deleted)
        g.players[0].hand = vec!["T-RBIRD".into()];
        g.players[1].battle.push(inst(2, &["T-DEL"])); // p1's deleter (deletes iid 1)
        g.players[1].battle.push(inst(10, &["T-O5"])); // 5000 opp (≤ 6000 → deletable)
        g.players[1].battle.push(inst(11, &["T-O8"])); // 8000 opp (> 6000 → safe)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the bird
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-RBIRD")),
                        "the played bird is already on the field before the delete question"
                    );
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤6000 opp offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Phoenixmon X was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RBIRD")),
            "the red [Bird] was played from hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >6000 opponent survives"
        );
    }

    // The play candidate filter reads 「鳥」/「獣」 as a fragment of the trait.
    #[test]
    fn a_trait_without_the_fragment_is_not_a_play_candidate() {
        assert!(
            playable_red_bird_beast(LiveCard::loose(&RED_BIRD)),
            "ヒナ鳥型 contains 「鳥」"
        );
        assert!(
            !playable_red_bird_beast(LiveCard::loose(&RED_SEA)),
            "水棲型 has no 「鳥」/「獣」"
        );
    }

    // [When Digivolving] grants self ＜Blitz＞.
    #[test]
    fn when_digivolving_grants_blitz() {
        let reg = Registry::new(vec![&CARD, &RED5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"]));
        g.players[0].hand = vec!["BT16-015".into()];
        g.players[0].deck = vec!["T-R5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "self gained ＜Blitz＞"
        );
    }

    /// Attack with a Phoenixmon X whose stack is `base` (bottom-up, top = BT16-015) and report
    /// whether the re-timed [End of Attack] copy of the [On Deletion] box fired — observed the only
    /// way a player could: the red [Bird] left the hand and hit the board.
    ///
    /// Deliberately drives `Action::Attack` rather than calling the gate predicate directly: a pure
    /// handler answering correctly in isolation proves nothing about whether the ENGINE reaches it
    /// (the [Your Turn] half, the [End of Attack] window, `self_iid` binding all sit in between).
    fn end_of_attack_box_fired(reg: &Registry, base: &[&str]) -> bool {
        let mut g = Game::new();
        g.turn = 0; // [Your Turn] half of the gate
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, base));
        g.players[0].hand = vec!["T-RBIRD".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        g.players[1].security = vec!["T-O5".into()]; // survive the attack past [End of Attack]
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some("T-RBIRD")),
                        "the EOA play finishes before its delete question"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the attack resolved");
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the security attack resolved — the [End of Attack] window really opened"
        );
        !c.players[0].hand.iter().any(|x| x == "T-RBIRD")
    }

    // The [End of Attack] gate reads the DIGIVOLUTION CARDS by NAME: a [Phoenixmon]-named card or a
    // card NAMED [X Antibody] under the top holds it; the [X-Antibody] TRAIT does not (Q1827/Q1834),
    // and neither does this card's own top (§4-3-2). Driven through the engine, one attack per case.
    #[test]
    fn retimed_inherited_effects_read_the_live_host_and_survive_every_pause() {
        let reg = Registry::new(vec![
            &CARD,
            &OPP_5K,
            crate::cards::card("BT9-109").unwrap(),
            crate::cards::card("BT9-074").unwrap(),
            crate::cards::card("EX4-001").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 0;
        game.next_iid = 20;
        let mut host = inst(1, &["EX4-001", "BT9-074", "BT9-109", "BT16-015"]);
        host.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        game.players[0].battle.push(host);
        game.players[0].deck = vec!["T-O5".into(), "T-O5".into()];
        game.players[1].security.push("T-O5".into());
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut pauses = 0;
        for _ in 0..16 {
            if result != StepResult::AwaitDecision {
                break;
            }
            pauses += 1;
            let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                _ => Answer::Bool(true),
            };
            result = engine.answer_choice(answer);
        }
        assert!(pauses > 0);
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            engine.committed().memory,
            2,
            "two current colors satisfy Meicoomon"
        );
        assert_eq!(
            engine.committed().players[0].hand.len(),
            1,
            "Missimon counts its still-standing host"
        );
        assert_eq!(engine.committed().players[0].battle[0].stack().len(), 4);
    }

    #[test]
    fn end_of_attack_gate_reads_digivolution_cards() {
        let reg = Registry::new(vec![
            &CARD,
            &RED5,
            &PHOENIX5,
            &XAB_OPTION,
            &XTRAIT5,
            &RED_BIRD,
            &OPP_5K,
        ]);
        for (base, expect_fired, why) in [
            (
                &["T-PHX5", "BT16-015"][..],
                true,
                "[Phoenixmon] under the top → gate holds",
            ),
            (
                &["T-XAB", "BT16-015"][..],
                true,
                "a card NAMED [X Antibody] under the top → gate holds (§2-3-1-2, Q1827)",
            ),
            (
                &["T-XT5", "BT16-015"][..],
                false,
                "the [X-Antibody] TRAIT alone → gate fails (Q1827/Q1834)",
            ),
            (
                // Phoenixmon X alone: its own top is not one of its digivolution cards (§4-3-2).
                &["BT16-015"][..],
                false,
                "no digivolution cards at all → gate fails",
            ),
            (
                &["T-R5", "BT16-015"][..],
                false,
                "no [Phoenixmon]/[X Antibody] in the stack → gate fails",
            ),
        ] {
            assert_eq!(end_of_attack_box_fired(&reg, base), expect_fired, "{why}");
        }
    }

    // box2 [End of Attack] (gated re-timed copy): on your own turn, with a card NAMED [X Antibody]
    // among the digivolution cards, attacking also plays a red [Bird] and deletes a ≤DP opp — driven
    // through Action::Attack, not the [On Deletion] path.
    #[test]
    fn end_of_attack_plays_red_bird_then_deletes_le_played_dp() {
        let reg = Registry::new(vec![&CARD, &RED_BIRD, &XAB_OPTION, &OPP_5K, &OPP_8K]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn] gate
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XAB", "BT16-015"])); // unsuspended attacker
        g.players[0].hand = vec!["T-RBIRD".into()];
        g.players[1].battle.push(inst(10, &["T-O5"])); // 5000 opp (≤ 6000 → deletable)
        g.players[1].battle.push(inst(11, &["T-O8"])); // 8000 opp (> 6000 → safe)
        g.players[1].security = vec!["T-O5".into()]; // survive the attack past [End of Attack]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the bird
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RBIRD")),
            "the red [Bird] was played from hand at [End of Attack]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >6000 opponent survives"
        );
    }

    // Q1827/Q1834: with only the [X-Antibody] TRAIT among the digivolution cards the [Your Turn]
    // passive never attaches [End of Attack], so attacking plays and deletes nothing.
    #[test]
    fn end_of_attack_inert_for_x_antibody_trait_only_under() {
        let reg = Registry::new(vec![&CARD, &RED_BIRD, &XTRAIT5, &OPP_5K, &OPP_8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-XT5", "BT16-015"])); // TRAIT only, name "Traitmon"
        g.players[0].hand = vec!["T-RBIRD".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        g.players[1].battle.push(inst(11, &["T-O8"]));
        g.players[1].security = vec!["T-O5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The attack itself resolved (the security card was checked) — the window really opened.
        assert!(
            c.players[1].security.is_empty(),
            "the security attack resolved"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RBIRD"),
            "the [X-Antibody] TRAIT is not the NAME [X Antibody] → nothing played at [End of Attack]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "and no delete"
        );
    }

    // Own-name half: "[Phoenixmon]" is printed BARE, so it is a §2-3-1-2 EXACT name too.
    // A name that merely CONTAINS [Phoenixmon] does not satisfy it — the legacy
    // `name_contains` read accepted such a card.
    #[test]
    fn end_of_attack_inert_for_a_buried_lookalike_name() {
        static LOOKALIKE: CardDef = CardDef {
            number: "T-PHXX",
            name: "ホウオウモン X",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_BIRD, &LOOKALIKE, &OPP_5K, &OPP_8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-PHXX", "BT16-015"]));
        g.players[0].hand = vec!["T-RBIRD".into()];
        g.players[1].battle.push(inst(10, &["T-O5"]));
        g.players[1].battle.push(inst(11, &["T-O8"]));
        g.players[1].security = vec!["T-O5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the security attack resolved — the window really opened"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RBIRD"),
            "a name that merely CONTAINS [Phoenixmon] is not named it → nothing played"
        );
    }
    #[test]
    fn the_played_birds_effective_dp_sets_the_cap_and_a_blocked_play_has_none() {
        static PLUS: CardDef = CardDef {
            number: "T-PLUS",
            name: "BirdSupport",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(3000)]),
            }],
            ..CardDef::EMPTY
        };
        for blocked in [false, true] {
            let reg = Registry::new(vec![&CARD, &RED_BIRD, &OPP_8K, &DELETER, &PLUS]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 0;
            g.next_iid = 30;
            if blocked {
                g.cant_play_digimon_by_effect = Some(0);
            }
            g.players[0].battle = vec![inst(1, &[CARD.number]), inst(3, &[PLUS.number])];
            g.players[0].hand = vec![RED_BIRD.number.into()];
            g.players[1].battle = vec![inst(2, &[DELETER.number]), inst(11, &[OPP_8K.number])];
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::ActivateMain { iid: 2 });
            let mut saw_delete = false;
            for _ in 0..16 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                result = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseDigimon { options, .. } => {
                        saw_delete = true;
                        assert!(!blocked);
                        assert!(
                            options.contains(&11),
                            "6000 printed DP became 9000 on the field"
                        );
                        let bird = e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.stack_top().map(String::as_str) == Some(RED_BIRD.number))
                            .unwrap();
                        assert_eq!(crate::effective_dp(e.game(), &reg, bird.iid), 9000);
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(saw_delete, !blocked);
            assert_eq!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &RED_BIRD.number.to_string()),
                blocked
            );
            assert_eq!(
                e.committed().players[1].battle.iter().any(|i| i.iid == 11),
                blocked
            );
        }
    }
}
