//! EX8-072 Seventh Jewelrize（セブンス・ジュエライズ） — Purple Option, play cost 7, [Seven Great Demon Lords].
//! [Effect]
//!   [Trash] [Your Turn] When any of your Digimon digivolve into [Barbamon (X Antibody)], by
//!     returning this card to the bottom of the deck, activate this card's [Main] effects.
//!   [Main] If your opponent has 5 or more cards in their hand, they trash 1 card in their hand.
//!     Then, delete 1 of your opponent's level 7 or lower Digimon. For every 3 cards in their hand,
//!     remove 1 from this effect's level maximum.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effects.
//! Q&A:
//!   Q4740 — the part after "Then," STILL runs even when the "if opponent has 5+ cards" condition is
//!     not met: the delete happens regardless (the "if ≥5" gates ONLY the discard). The delete's
//!     level maximum is computed from the CURRENT (post-discard) hand size.
//!   Q5730 — a {Trash} effect can only be triggered/activated while its card sits in the trash.
//!   Q5731 — the {Trash}[Your Turn] reactor and the digivolve-into-[Barbamon (X Antibody)] triggers
//!     are SIMULTANEOUS; the player chooses the activation order.
//!
//! Whole-card ownership (the EX7-072 shape, retargeted to Barbamon (X Antibody) = EX8-063). Boxes:
//!
//! - effect[2] `[Security]`: run the same [Main] body (§13 "activate the [Main] effects").

use crate::card_query::catalog::ex8_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_072::DELETE_PICK;
use crate::decision::prompt::catalog::ex8_072::OPP_DISCARD;
use crate::decision::prompt::catalog::ex8_072::TRASH_RETURN_GATE;

/// The shared [Main] payload. First (if opp hand ≥5) the opponent discards 1; then delete 1 opponent
/// Digimon of level ≤ (7 − ⌊opp_hand/3⌋) — the cap read from the CURRENT hand size (Q4740).
fn main_body(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let opp_hand = ctx.game.hand_len(opp);
    // "If your opponent has 5 or more cards in their hand, they trash 1 card in their hand."
    if opp_hand >= 5 {
        let picked = ctx.pick_zone_cards_for_prompt(
            opp,
            opp,
            CardZone::Hand,
            CardFilter::any(),
            1,
            1,
            &OPP_DISCARD,
        )?;
        if !picked.is_empty() {
            return Ok(Outcome::then_sequence(
                vec![Op::TrashFromHand {
                    player: opp,
                    indices: picked,
                }],
                move |ctx, _| delete_with_current_hand_cap(ctx),
            ));
        }
    }
    delete_with_current_hand_cap(ctx)
}

fn delete_with_current_hand_cap(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // "Then, delete 1 of your opponent's level 7 or lower Digimon. For every 3 cards in their hand,
    // remove 1 from this effect's level maximum." Recompute the hand size AFTER the possible discard,
    // so the cap reflects the current hand (Q4740: the delete runs regardless of the ≥5 gate).
    let level_max = 7i32.saturating_sub((ctx.game.hand_len(opp) / 3) as i32);
    // A non-positive cap deletes nothing (no Digimon is Lv.≤0). `u8::try_from` is the level_max ≥ 1 gate.
    if let Ok(l) = u8::try_from(level_max)
        && l >= 1
        && let Some(iid) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(l), false, &DELETE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid }]));
    }
    Ok(Outcome::Nothing)
}

/// effect[0] `[Trash][Your Turn]` reactor: when one of YOUR Digimon digivolves into
/// [Barbamon (X Antibody)], return THIS trash card to the deck bottom and run [Main].
const TRASH_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let into_barbamon_x = ctx
            .game
            .battle(ctx.controller)
            .find(|i| i.iid() == iid)
            .and_then(|i| top_card_def(ctx.game, ctx.registry, i.iid()))
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_BARBAMON_X_ANTIBODY));
        if !into_barbamon_x {
            return false;
        }
        // Confirm THIS copy is still in the controller's trash (Q5730 — it acts from the trash).
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };
        // §15-7-4: returning this card is an optional processing condition — the player chooses.

        // Cost: return THIS card to the deck bottom. Then run the [Main] body.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| main_body(ctx)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX8-072",
    name: "セブンス・ジュエライズ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If your opponent has 5 or more cards in their hand, they trash 1 card in their hand. Then, delete 1 of your opponent's level 7 or lower Digimon. For every 3 cards in their hand, remove 1 from this effect's level maximum.",
                "【メイン】相手の手札が5枚以上なら、相手は自身の手札1枚を破棄する。その後、Lv.7以下の相手のデジモン1体を消滅させる。相手の手札3枚ごとに、この効果のLv.上限-1。",
                "【主要】若對方手牌在5張以上，對方廢除自身手牌1張。之後，消滅對方1隻Lv.7以下的數碼寶貝。對方每有3張手牌，此效果的Lv.上限-1。",
                "【主要】若对方持有5张或更多手牌，则对方丢弃其1张手牌。此后，消灭对方1只等级不高于Lv.7的数码宝贝。对方每持有3张手牌，此效果的Lv.数值上限-1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [Your Turn]",
                "[トラッシュ]【自分のターン】",
                "［廢卡區］【我方回合】",
                "[废弃区]【我方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [Your Turn] When any of your Digimon digivolve into [Barbamon (X Antibody)], by returning this card to the bottom of the deck, activate this card's [Main] effects.",
                "[トラッシュ]【自分のターン】自分のデジモンが「バルバモンX抗体」に進化したとき、このカードをデッキの下に戻すことで、このカードの【メイン】効果を発揮する。",
                "［廢卡區］【我方回合】我方數碼寶貝進化成「巴爾巴獸X抗體」時，將這張卡片放回卡組下面，並發揮這張卡片的【主要】效果。",
                "[废弃区]【我方的回合】当我方的数码宝贝进化成“巴尔巴兽X抗体”时，可将此卡牌放回到卡组最下方，并发动此卡牌的【主要】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_REACTOR_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A low-level opponent Digimon (deletable under a small cap).
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.7 opponent Digimon (deletable only at cap 7).
    static LV7: CardDef = CardDef {
        number: "T-LV7",
        name: "Lv7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // The named digivolve result (EX8-063 Barbamon (X Antibody)).
    static BARBA_X: CardDef = CardDef {
        number: "EX8-063",
        name: "バルバモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        // A digivolve line so a real `Action::Digivolve` can reach it (the {Trash} reactor keys on
        // the resulting top card being [Barbamon (X Antibody)]).
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Purple Lv.5 base for that digivolve — also the §4-22 purple source for the [Main] use.
    static P5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [Main] with a big hand (≥5): the opponent discards 1, then the level cap is reduced. Here the
    // opponent has 6 hand → after the discard 5 → ⌊5/3⌋ = 1 → cap = 6, so a Lv.7 is NOT deletable but
    // a Lv.3 is. Drive via the [Security] entry so the opponent is the discarder.
    #[test]
    fn main_discards_then_deletes_within_reduced_cap() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV7, &HANDCARD]);
        let mut g = base_game();
        g.turn = 1; // p1 attacks p0's security
        // §6-1-4: memory must be on the TURN PLAYER's (p1's) side (negative from p0's perspective) or
        // the turn would already be ending, which makes an attack declaration illegal (§16-16).
        g.memory = -3;
        g.next_iid = 70;
        g.players[1].battle.push(inst(1, &["T-LV7"])); // a DP-bearing attacker
        g.players[0].security = vec!["EX8-072".into()];
        // p0's opponent is p1: 6 hand cards, a Lv.7 and a Lv.3 Digimon.
        g.players[1].hand = vec![
            "T-HAND".into(),
            "T-HAND".into(),
            "T-HAND".into(),
            "T-HAND".into(),
            "T-HAND".into(),
            "T-HAND".into(),
        ];
        g.players[1].battle.push(inst(20, &["T-LV7"])); // Lv.7 — above the reduced cap
        g.players[1].battle.push(inst(21, &["T-LV3"])); // Lv.3 — within the cap
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The opponent's own discard (chooser = p1).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // The delete pick over Lv.≤6 opponent Digimon — only the Lv.3 (iid 21) qualifies.
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&21) && !options.contains(&20),
                        "cap 6 excludes the Lv.7"
                    );
                    e.answer_choice(Answer::Iids(vec![21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            5,
            "the opponent trashed 1 hand card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.3 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.7 survives the reduced cap"
        );
    }

    // Q4740 REVERT-PROOF: with a small hand (<5) the discard is skipped, but the delete STILL runs.
    // 3 hand → ⌊3/3⌋ = 1 → cap 6; the Lv.3 is deletable.
    #[test]
    fn main_deletes_even_without_five_hand() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV7, &HANDCARD]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3; // memory on the turn player's (p1's) side — see the sibling test.
        g.next_iid = 70;
        g.players[1].battle.push(inst(1, &["T-LV7"]));
        g.players[0].security = vec!["EX8-072".into()];
        g.players[1].hand = vec!["T-HAND".into(), "T-HAND".into(), "T-HAND".into()]; // 3 < 5
        g.players[1].battle.push(inst(21, &["T-LV3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_discard = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    saw_discard = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![21])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!saw_discard, "no discard was requested with <5 hand");
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            3,
            "the hand was untouched (no discard)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the delete still ran (Q4740)"
        );
    }

    // The {Trash}[Your Turn] reactor: on your turn, your Digimon digivolving into [Barbamon (X
    // Antibody)] returns this trash card to the deck bottom and runs the [Main] body.
    #[test]
    fn trash_reactor_fires_on_digivolve_into_barbamon_x() {
        let reg = Registry::new(vec![&CARD, &BARBA_X, &LV3]);
        let mut g = base_game();
        g.turn = 0; // your turn
        g.players[0].battle.push(inst(1, &["EX8-063"])); // new top = Barbamon (X Antibody)
        g.players[0].trash = vec!["EX8-072".into()];
        g.players[1].battle.push(inst(20, &["T-LV3"])); // a delete target
        // The §15-7-4 gate, then the [Main] body's mandatory delete (it pauses to confirm even a
        // single target,) — the opponent has an empty hand here, so there is no discard step.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![20]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(9),
            Some("EX8-072".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        )
        .test_from_trash(0))
        .test_activation();
        let outcome = CARD.effects[0].test_run(&ctx).expect("no pause");
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) = outcome
        else {
            panic!("returning this card is a paid cost");
        };
        assert!(
            cost.iter().any(|o| matches!(
                o,
                crate::OpData::Simultaneous(crate::SimultaneousData::ReturnTrashToDeck { selections, bottom: true , .. }) if selections == &[(0, vec![0])]
            )),
            "returns this trash card to the deck bottom (the cost), got {cost:?}"
        );
    }

    // Box coverage: effect[1] `[Main]` driven through `Engine` — the siblings build a
    // `Ctx` by hand, so the box never executed inside a run.
    #[test]
    fn main_through_engine_discards_then_deletes() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV7, &HANDCARD, &P5]);
        let mut g = base_game();
        g.memory = 10; // use cost 7 → 3 left
        g.players[0].battle.push(inst(1, &["T-P5"])); // §4-22 purple source
        g.players[0].hand = vec!["EX8-072".into()];
        g.players[1].hand = vec!["T-HAND".into(); 5]; // ≥5 → they trash 1 (→ 4, cap 7 − 1 = 6)
        g.players[1].battle.push(inst(20, &["T-LV3"]));
        g.players[1].battle.push(inst(21, &["T-LV7"])); // Lv.7 > cap 6 → not a candidate
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[
                Answer::Indices(vec![0]), // the opponent trashes 1 of their own hand cards
                Answer::Iids(vec![20]),   // the only Digimon within the reduced level cap
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[1].hand.len(), 4, "the opponent trashed 1 card");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.3 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.7 Digimon was over the reduced cap and survived"
        );
    }

    // Box coverage: effect[0], the `{Trash}[Your Turn]` reactor, driven through `Engine`:
    // a real digivolve into [Barbamon (X Antibody)] pays the return-to-deck-bottom cost and runs
    // the [Main] body.
    #[test]
    fn trash_reactor_through_engine_returns_self_and_deletes() {
        let reg = Registry::new(vec![&CARD, &BARBA_X, &LV3, &P5]);
        let mut g = base_game();
        g.memory = 10; // digivolve cost 4 → 6 left
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["EX8-063".into()];
        g.players[0].deck = vec!["T-P5".into(); 2]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["EX8-072".into()];
        g.players[1].battle.push(inst(20, &["T-LV3"])); // the [Main] delete target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Bool(true),     // §15-7-4: accept the return-to-deck-bottom cost
                Answer::Iids(vec![20]), // the [Main] delete pick (the opponent's hand is empty)
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX8-072"),
            "this card left the trash as the cost"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("EX8-072"),
            "…and went to the BOTTOM of the deck"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the [Main] delete ran"
        );
    }

    // §15-7-4: returning this card from the trash is the player's choice — declining the labeled gate
    // leaves it in the trash and runs no [Main] effect.
    #[test]
    fn declining_the_trash_reactor_gate_keeps_the_card_in_the_trash() {
        let reg = Registry::new(vec![&CARD, &BARBA_X, &LV3, &P5]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-P5"]));
        g.players[0].hand = vec!["EX8-063".into()];
        g.players[0].deck = vec!["T-P5".into(); 2];
        g.players[0].trash = vec!["EX8-072".into()];
        g.players[1].battle.push(inst(20, &["T-LV3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH_RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the return-to-deck cost was offered as a gate");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX8-072"),
            "declined → this card stays in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "declined → no [Main] delete"
        );
    }

    // REVERT-PROOF: digivolving into a NON-Barbamon-X card does not fire the {Trash} reactor.
    #[test]
    fn trash_reactor_skips_wrong_digivolve() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = base_game();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["T-LV3"])); // NOT Barbamon (X Antibody)
        g.players[0].trash = vec!["EX8-072".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(9),
            Some("EX8-072".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no trigger when the digivolve target is not [Barbamon (X Antibody)]"
        );
    }
}
