//! BT23-097 Seventh Penetration（セブンス・ペネトレート） — Option / Purple / play cost 7 / [Seven Great Demon Lords].
//! [Effect]
//!   {Trash} [Your Turn] When any of your Digimon digivolve into [Belphemon (X Antibody)], by
//!     returning this card to the bottom of the deck, activate this card's [Main] effects.
//!   [Main] Delete 1 of your opponent's Digimon with a level as high or higher as the number of
//!     cards in your hand.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effects.
//! Q&A: Q5385 — a {Trash} effect can trigger/activate ONLY while its card is in the trash. Q5570 —
//!   the {Trash} [Your Turn] effect and the digivolve-into-[Belphemon (X Antibody)] triggers are
//!   simultaneous; the player chooses the activation order.
//!
//! References: Q2247, §15-4, §15-7, §15-7-5, §2-9.

use crate::card_query::catalog::bt23_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_097::DELETE_PICK;
use crate::decision::prompt::catalog::bt23_097::TRASH_GATE;

/// The controller's current hand count, clamped into the `Filter::min_level` domain.
fn hand_count(ctx: &Ctx) -> u8 {
    ctx.game.hand_len(ctx.controller).min(u8::MAX as usize) as u8
}

/// The opponent's Digimon whose level is at or above the controller's current hand count.
fn delete_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::opponent_digimon().min_level(hand_count(ctx)))
}

/// effect[1] `[Main]` / effect[2] `[Security]`: delete 1 opponent Digimon with level ≥ hand count.
fn main_delete(ctx: &Ctx) -> RunResult {
    let n = hand_count(ctx);
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_level(n),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// effect[0] `{Trash}[Your Turn]` reactor: your Digimon digivolved into [Belphemon (X Antibody)] →
/// optionally return this card to the deck bottom and delete 1 qualifying opponent Digimon.
const TRASH_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        // "any of YOUR Digimon digivolve into [Belphemon (X Antibody)]" — the digivolving instance is
        // controller-owned and its NEW top is that card (alias-aware).
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let into_belphemon_x = ctx
            .game
            .battle(ctx.controller)
            .find(|i| i.iid() == iid)
            .and_then(|i| top_card_def(ctx.game, ctx.registry, i.iid()))
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_BELPHEMON_X_ANTIBODY));
        if !into_belphemon_x {
            return false;
        }
        // Confirm THIS copy is still in the controller's trash (Q5385 — it acts from the trash).
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };
        // "by returning this card to the bottom of the deck" is optional (§15-7). §15-7-5: the delete
        // candidates are read in the continuation, so only the cost's payability gates the offer.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-7-2 / §15-8-3-7: the hand count and the pool are read, and chosen from, on the
            // post-cost board.
            let mut ops: Vec<Op> = Vec::new();
            let cands = delete_targets(ctx);
            if !cands.is_empty()
                && let Some(target) = ctx
                    .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::Delete { iid: target });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-097",
    name: "セブンス・ペネトレート",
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
                "[Main] Delete 1 of your opponent's Digimon with a level as high or higher as the number of cards in your hand.",
                "【メイン】自分の手札枚数以上のLv.の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.在我方手牌張數以上的數碼寶貝。",
                "【主要】消灭对方1只Lv.数值为我方手牌张数或更高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [Your Turn]",
                "{トラッシュ}【自分のターン】",
                "｛廢卡區｝【我方回合】",
                "{废弃区}【我方的回合】",
            )),
            text: PromptText::new(
                "{Trash} [Your Turn] When any of your Digimon digivolve into [Belphemon (X Antibody)], by returning this card to the bottom of the deck, activate this card's [Main] effects.",
                "{トラッシュ}【自分のターン】自分のデジモンが「ベルフェモンX抗体」に進化したとき、このカードをデッキの下に戻すことで、このカードの【メイン】効果を発揮する。",
                "｛廢卡區｝【我方回合】我方數碼寶貝進化成「貝爾菲獸X抗體」時，將這張卡片放回卡組下面，並發揮這張卡片的【主要】效果。",
                "{废弃区}【我方的回合】当我方的数码宝贝进化成“贝尔菲兽X抗体”时，可将此卡牌放回到卡组最下方，并发动此卡牌的【主要】效果。",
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
            run: |ctx| main_delete(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The named digivolve result.
    static BELPHE_X: CardDef = CardDef {
        number: "T-BX",
        name: "ベルフェモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_L3: CardDef = CardDef {
        number: "T-FL3",
        name: "FoeL3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_L6: CardDef = CardDef {
        number: "T-FL6",
        name: "FoeL6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: with 4 cards left in hand after use, only the Lv.6 (≥ 4) is a delete candidate.
    #[test]
    fn main_deletes_level_at_or_above_hand_count() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &FOE_L3, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PUR"])); // §4-22 purple field card
        // 5 cards: using the Option leaves 4 in hand → level ≥ 4 required.
        g.players[0].hand = vec![
            "BT23-097".into(),
            "T-PUR".into(),
            "T-PUR".into(),
            "T-PUR".into(),
            "T-PUR".into(),
        ];
        g.players[1].battle.push(inst(10, &["T-FL3"])); // Lv.3 < 4 — not a candidate
        g.players[1].battle.push(inst(11, &["T-FL6"])); // Lv.6 ≥ 4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&11) && !options.contains(&10),
                        "only levels ≥ hand count (4) qualify"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 survives"
        );
    }

    // {Trash}[Your Turn]: digivolving into [Belphemon (X Antibody)] returns this card to the deck
    // bottom and deletes a qualifying opponent Digimon.
    #[test]
    fn trash_reactor_on_belphemon_x_returns_self_and_deletes() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &BELPHE_X, &LV5, &FOE_L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-L5"])); // the Lv.5 to digivolve
        g.players[0].hand = vec!["T-BX".into()];
        g.players[0].deck = vec!["T-PUR".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].trash = vec!["BT23-097".into()];
        // After the digivolve + bonus draw the hand holds 1 card → level ≥ 1 → the Lv.3 qualifies.
        g.players[1].battle.push(inst(10, &["T-FL3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT23-097".to_string()),
            "the reactor left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT23-097"),
            "…to the deck bottom"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon was deleted"
        );
    }

    // [Security]: delete 1 opponent Digimon with level ≥ hand count (0 with an empty hand — every
    // levelled Digimon qualifies).
    #[test]
    fn security_deletes_level_at_or_above_hand_count() {
        let reg = Registry::new(vec![&CARD, &FOE_L3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FL3"]));
        g.players[0].security = vec!["BT23-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the Lv.3 Digimon was deleted (hand count 0 ≤ 3)"
        );
    }

    // §15-7-4/-5: the opponent has no Digimon → the gate is still offered; answering yes really
    // returns this card to the deck bottom and the delete is simply skipped.
    #[test]
    fn the_trash_gate_is_offered_with_no_delete_candidate() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &BELPHE_X, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["T-BX".into()];
        g.players[0].deck = vec!["T-PUR".into(); 3];
        g.players[0].trash = vec!["BT23-097".into()];
        // p1 fields nothing — the delete clause has no candidate at all.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&TRASH_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to delete");
        let c = e.committed();
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT23-097".to_string()),
            "the cost was really paid — the card left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT23-097"),
            "…to the deck bottom"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Declining the optional "by returning this card" gate leaves everything untouched.
    #[test]
    fn trash_reactor_gate_declined_stays_in_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &BELPHE_X, &LV5, &FOE_L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-L5"]));
        g.players[0].hand = vec!["T-BX".into()];
        g.players[0].deck = vec!["T-PUR".into(); 3];
        g.players[0].trash = vec!["BT23-097".into()];
        g.players[1].battle.push(inst(10, &["T-FL3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT23-097".to_string()),
            "declined → stays in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion"
        );
    }
}
