//! BT13-045 KingChessmon（キングチェスモン） — Yellow/Black Digimon / Lv.6 / DP 11000 / play 13 / digivolve Yellow/Black
//!   Lv.5 cost 4.
//! Traits: Puppet · Form Mega · Attribute Virus.
//! [Special Digivolution Condition] [Digivolve] 3 from Lv.5 w/[Chessmon] in name
//! [Effect] When you would play this card from the hand, if you have 8 or more Digimon cards with
//!   [Chessmon] in their names in your trash, reduce the play cost by 8. [On Play][When Digivolving]
//!   By deleting 1 of your other Digimon, you may play 1 Digimon card with [Chessmon] in its name,
//!   other than [KingChessmon], from your hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - digivolve: the printed Yellow/Black Lv.5 cost-4 line PLUS the special line `[Digivolve] 3 from
//!   Lv.5 w/[Chessmon] in name` (`name: Some("チェスモン")` contains/alias-aware, level 5, cost 3, no
//!   colour).
//!
//! - `[On Play][When Digivolving]` (two effects, shared body, §15-7-2 optional cost): "by deleting 1
//!   of your OTHER Digimon, you may play 1 [Chessmon] Digimon (≠KingChessmon) from hand free." A
//!   labeled yes/no gate first (offered whenever a deletable other Digimon exists — §15-7-5: an
//!   empty [Chessmon] hand does not withhold the offer), then the delete-cost pick + the play pick.

use crate::card_query::catalog::bt13_045 as query;
use crate::cards::card_bt13_035::chessmon_digimon;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_045::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_045::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_045::PLAY_PICK;

/// −8 when ≥8 [Chessmon] Digimon in the controller's trash.
fn chessmon_trash_discount(pctx: &PersistentCtx) -> i32 {
    let me = pctx.controller;
    let count = pctx
        .game
        .trash(me)
        .iter()
        .filter(|c| pctx.registry.get(c).is_some_and(chessmon_digimon))
        .count();
    if count >= 8 { 8 } else { 0 }
}

/// A [Chessmon] Digimon other than [KingChessmon].
fn chessmon_not_king(d: LiveCard<'_>) -> bool {
    chessmon_digimon(d) && !query::NAME_EXACT_1.matches(&d)
}

/// `[On Play][When Digivolving]`: by deleting 1 OTHER Digimon, you may play 1
/// [Chessmon]≠King from hand free.
const PLAY_CHESSMON_VIA_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLAY_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let me = ctx.self_iid.clone();

            // Unpayable cost (no other Digimon to delete): not asked — §15-7-4 lets the player declare it,
            // but the declaration buys nothing, so the board ends the same. A saved prompt, not a rule.
            let delete_targets = ctx.all_digimons(Filter::your_digimon().exclude(me));
            if delete_targets.is_empty() {
                return Vec::new();
            }
            delete_targets
        },
        prompt: &DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        let play_cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(chessmon_not_king))
            .map(|(i, c)| (i, c.clone()))
            .collect::<Vec<_>>();
        if play_cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| play_cands.get(j))
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT13-045",
    name: "キングチェスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.5 w/[Chessmon] in name
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("チェスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    play_cost_mods: &[PlayCostMod {
        reduction: chessmon_trash_discount,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] By deleting 1 of your other Digimon, you may play 1 Digimon card with [Chessmon] in its name, other than [KingChessmon], from your hand without paying the cost.",
            "【登場時】【進化時】他の自分のデジモン1体を消滅させることで、自分の手札から、「キングチェスモン」以外の名称に「チェスモン」を含むデジモンカード1枚をコストを支払わずに登場できる。",
            "【登場時】【進化時】消滅我方1隻其他的數碼寶貝，從我方手牌中，1張「王棋獸」以外名稱包含「棋獸」的數碼寶貝卡不需耗費消耗值即可登場。",
            "【登场时】【进化时】可消灭我方的另1只数码宝贝，并可以从我方的手牌中，不支付费用登场1张“王棋兽”以外的名称中包含“棋兽”的数码宝贝卡牌。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_CHESSMON_VIA_DELETE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_CHESSMON_VIA_DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PAWN: CardDef = CardDef {
        number: "T-PAWN",
        name: "ポーンチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play_cost_mods: ≥8 [Chessmon] Digimon in trash → play cost 13 − 8 = 5.
    #[test]
    fn play_cost_reduced_by_eight_with_eight_chessmon_in_trash() {
        let reg = Registry::new(vec![&CARD, &PAWN, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5; // 5 memory: 13 − 8 = 5 affordable
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-045".into(), "T-PAWN".into()];
        g.players[0].trash = vec!["T-PAWN".into(); 8]; // 8 [Chessmon] Digimon in trash
        g.players[0].battle.push(inst(1, &["T-ALLY"])); // an other Digimon to delete for the OnPlay
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the OnPlay sub-effect
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-045")),
            "KingChessmon was played"
        );
        assert_eq!(c.memory, 0, "play cost 5 paid (13 − 8 = 5)");
    }

    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your other Digimon" cost was
    // not executed ⇒ NO [Chessmon] is played from the hand.
    #[test]
    fn evaded_sacrifice_withholds_the_free_play() {
        let reg = Registry::new(vec![&CARD, &PAWN, &EVADER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-045".into(), "T-PAWN".into()];
        g.players[0].battle.push(inst(1, &["T-EVA"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => {
                    panic!("no play pick may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PAWN".to_string()),
            "§15-7-2: the cost was not executed ⇒ nothing was played from the hand"
        );
    }

    // [On Play]: by deleting an other Digimon, play a [Chessmon] (≠King) from hand free.
    #[test]
    fn on_play_deletes_other_to_play_chessmon_free() {
        let reg = Registry::new(vec![&CARD, &PAWN, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-045".into(), "T-PAWN".into()];
        g.players[0].battle.push(inst(1, &["T-ALLY"])); // the other Digimon to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the other Digimon was deleted as cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PAWN")),
            "a [Chessmon] (PawnChessmon) was played for free"
        );
    }

    // §15-7-5: the cost (delete 1 of your other Digimon) is payable, so the gate is offered with no
    // [Chessmon] in hand — the sacrifice really dies and nothing is played.
    #[test]
    fn the_delete_gate_is_offered_with_no_chessmon_in_hand() {
        let reg = Registry::new(vec![&CARD, &PAWN, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-045".into()]; // no [Chessmon] left to play
        g.players[0].battle.push(inst(1, &["T-ALLY"])); // the sacrifice
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "a sacrifice exists, so the cost is payable and the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the sacrifice really was deleted"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // No other Digimon → the [On Play] is a no-op (cost unpayable).
    #[test]
    fn on_play_noop_without_other_digimon() {
        let reg = Registry::new(vec![&CARD, &PAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-045".into(), "T-PAWN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PAWN".to_string()),
            "no other Digimon → PawnChessmon stays in hand"
        );
    }

    // box1 [When Digivolving]: digivolving into BT13-045 also fires the shared handler
    // (box #1, not [On Play]'s #0).
    #[test]
    fn when_digivolving_deletes_other_to_play_chessmon_free() {
        static HOST5: CardDef = CardDef {
            number: "T-HOST5",
            name: "T-HOST5",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PAWN, &ALLY, &HOST5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4; // 4 memory for the digivolve cost
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-045".into(), "T-PAWN".into()];
        g.players[0].battle.push(inst(1, &["T-HOST5"])); // digivolve target
        g.players[0].battle.push(inst(2, &["T-ALLY"])); // the other Digimon to delete
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon was deleted as cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PAWN")),
            "a [Chessmon] (PawnChessmon) was played for free"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("BT13-045"));
    }
    #[test]
    fn declining_the_paid_benefit_keeps_the_delete_paid() {
        let reg = Registry::new(vec![&CARD, &PAWN, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ALLY"]));
        g.players[0].hand = vec!["BT13-045".into(), "T-PAWN".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind
            )),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        );
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert!(matches!(
            e.decision().expect("benefit").kind,
            DecisionKind::ChooseCards { min: 0, max: 1, .. }
        ));
        let mut r = e.answer_choice(Answer::Indices(vec![]));
        for _ in 0..8 {
            if r == StepResult::Idle {
                break;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.game().players[0].hand, ["T-PAWN"]);
        assert!(
            e.game().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "T-ALLY")
        );
        assert_eq!(e.game().memory, -3);
    }
}
