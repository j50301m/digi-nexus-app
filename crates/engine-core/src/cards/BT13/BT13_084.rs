//! BT13-084 Astamon（アスタモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / Wizard
//! Digivolve: Purple Lv.4 cost 3
//! [Effect]
//!   [On Play][When Digivolving] By deleting 1 of your other purple Digimon, this Digimon may
//!     digivolve into a Digimon card with [Belphemon] in its name in your hand without paying the
//!     cost.
//! [Inherited]
//!   [Opponent's Turn][Once Per Turn] When a card is trashed from your hand, you may play 1 level 4
//!     or lower purple Digimon card from your trash without paying the cost.
//! [Security] (none)
//! Q&A: none. The optional delete cost resolves before the optional digivolution. Q1740: the free
//!   digivolution still has to meet [Belphemon]'s printed requirements.

use crate::card_query::catalog::bt13_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_084::BELPHEMON_PICK;
use crate::decision::prompt::catalog::bt13_084::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_084::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt13_084::RECUR_GATE;

// [On Play][When Digivolving]: by deleting 1 OTHER purple Digimon, digivolve INTO a [Belphemon]
// in hand for free.
const PLAY_DIGIVOLVE_BELPHEMON_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DIGIVOLVE_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // The §15-7 cost: 1 of YOUR OTHER purple Digimon to delete. §15-7-5: only the cost decides
            // whether to offer — an empty [Belphemon] hand does not withhold the gate.
            let sac = ctx.all_digimons(
                Filter::your_digimon()
                    .color(Color::Purple)
                    .exclude(Some(me)),
            );
            if sac.is_empty() {
                // Unpayable cost: not asked — §15-7-4 lets the player declare it, but the declaration buys
                // nothing, so the board ends the same. A saved prompt, not a rule.
                return Vec::new();
            }
            sac
        },
        prompt: &DELETE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // The hand slots this Digimon may reach on the POST-cost board — the engine's own
        // enumeration, narrowed to the [Belphemon] name this effect prints.
        let belphemon: Vec<usize> = ctx.effect_digivolve_candidates(
            &me,
            CardZone::Hand,
            &crate::effect_evolution::catalog::bt13_084::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d),
        );
        if belphemon.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = belphemon
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &BELPHEMON_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = belphemon.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt13_084::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    }),
});

// [Inherited][Opponent's Turn][OPT] when a card is trashed from your hand, play 1 Lv≤4 purple
// Digimon from your trash for free.
fn inherited_hand_trashed_recur(ctx: &ActivationCtx) -> RunResult {
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Opponent's Turn]" + "your hand" — the carrier's controller's hand, on the opponent's turn.
    if player != ctx.controller || ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le4_digimon, &RECUR_GATE)
}

fn purple_le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Purple)
        && d.printed_level().matches(|l| l <= 4)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-084",
    name: "アスタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::WIZARD],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By deleting 1 of your other purple Digimon, this Digimon may digivolve into a Digimon card with [Belphemon] in its name in your hand without paying the cost.",
                "【登場時】【進化時】他の紫の自分のデジモン1体を消滅させることで、このデジモンを自分の手札の名称に「ベルフェモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【進化時】消滅我方1隻其他的紫色數碼寶貝，此數碼寶貝不需耗費消耗值即可進化成我方手牌中名稱包含「貝爾菲獸」的數碼寶貝卡。",
                "【登场时】【进化时】可消灭我方的另1只紫色数码宝贝，并可以不支付费用将此数码宝贝进化成我方手牌中的名称中包含“贝尔菲兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r2",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When a card is trashed from your hand, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "【相手のターン】[ターンに1回]自分の手札が破棄されたとき、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【對方回合】［每回合1次］我方手牌被廢除時，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【对方的回合】[每回合1次]当我方的手牌被丢弃时，可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_DIGIVOLVE_BELPHEMON_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAY_DIGIVOLVE_BELPHEMON_STAGES,
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_hand_trashed_recur(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BELPHEMON: CardDef = CardDef {
        number: "T-BELPH",
        name: "ベルフェモン：レイジモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-PUR3",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_PURPLE: CardDef = CardDef {
        number: "T-OP",
        name: "Otherpurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // A purple ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_PURPLE: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2: the sacrifice evades ⇒ the "by deleting 1 of your other purple Digimon"
    // cost was not executed ⇒ NO free digivolve into [Belphemon].
    #[test]
    fn evaded_sacrifice_withholds_the_free_digivolve() {
        let reg = Registry::new(vec![&CARD, &BELPHEMON, &EVADE_PURPLE, &PURPLE3]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].hand = vec!["BT13-084".into(), "T-BELPH".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => {
                    panic!("no [Belphemon] pick may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BELPH".to_string()),
            "§15-7-2: the cost was not executed ⇒ [Belphemon] is still in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-084")),
            "Astamon stayed Astamon (no digivolve)"
        );
    }

    // §15-7-5: the cost (delete 1 other purple Digimon) is payable, so the gate is offered with no
    // [Belphemon] in hand — the sacrifice really dies and Astamon stays Astamon.
    #[test]
    fn the_delete_gate_is_offered_with_no_belphemon_in_hand() {
        let reg = Registry::new(vec![&CARD, &BELPHEMON, &OTHER_PURPLE, &PURPLE3]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-OP"])); // the sacrifice
        g.players[0].hand = vec!["BT13-084".into()]; // no [Belphemon] to digivolve into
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
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the sacrifice really was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-084")),
            "Astamon stayed Astamon"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [On Play]: Astamon enters, deletes another purple → digivolves into a [Belphemon] in hand free.
    #[test]
    fn on_play_deletes_purple_and_digivolves_into_belphemon() {
        let reg = Registry::new(vec![&CARD, &BELPHEMON, &OTHER_PURPLE, &PURPLE3]);
        let mut g = base();
        // Astamon already on field as iid 1 (simulate it just played: drive its OnPlay box directly
        // via a play of the card). Simpler: put it in hand and play it.
        g.players[0].battle.push(inst(2, &["T-OP"])); // the other purple to delete
        g.players[0].hand = vec!["BT13-084".into(), "T-BELPH".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3]; // §8-1-3 draw on the digivolve
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other purple was deleted"
        );
        // Astamon's instance now tops with Belphemon (digivolved onto self).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BELPH")),
            "Astamon digivolved into Belphemon"
        );
    }

    /// A [Belphemon]-name printing whose only line wants a BLUE Lv.5 — this purple Astamon never
    /// meets it.
    static BELPHEMON_BLUE: CardDef = CardDef {
        number: "T-BELPHB",
        name: "ベルフェモン：レイジモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". With only
    // the blue printing in hand there is no [Belphemon] to offer, so the pick is never raised —
    // the sacrifice was still paid (§15-7-2 executed).
    #[test]
    fn no_belphemon_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &BELPHEMON_BLUE, &OTHER_PURPLE, &PURPLE3]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-OP"]));
        g.players[0].hand = vec!["BT13-084".into(), "T-BELPHB".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut saw_pick = false;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&BELPHEMON_PICK) {
                saw_pick = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(!saw_pick, "no [Belphemon] it can reach → nothing to pick");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BELPHB".to_string()),
            "the blue line refuses the purple Astamon, so it stays in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-084")),
            "Astamon stayed Astamon"
        );
    }

    // With BOTH printings in hand only the one whose line accepts this Astamon is offered.
    #[test]
    fn the_target_pick_offers_only_the_belphemon_the_line_accepts() {
        let reg = Registry::new(vec![
            &CARD,
            &BELPHEMON,
            &BELPHEMON_BLUE,
            &OTHER_PURPLE,
            &PURPLE3,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(2, &["T-OP"]));
        g.players[0].hand = vec!["BT13-084".into(), "T-BELPHB".into(), "T-BELPH".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_target_pick = d.prompt.label.as_ref() == Some(&BELPHEMON_PICK);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { options, .. } => {
                    if is_target_pick {
                        offered = Some(options);
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            Some(vec!["T-BELPH".to_string()]),
            "the blue printing is not a legal destination"
        );
    }

    // Inherited [Opponent's Turn][OPT]: a hand-trash by effect → play a Lv≤4 purple from trash free.
    // On p1's turn, a p1 card trashes a card from p0's hand; Astamon (buried under a p0 Digimon) is
    // the live inherited carrier, so p0's [Opponent's Turn] recur fires.
    #[test]
    fn inherited_recur_on_hand_trash() {
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OPPTRASH",
            name: "Opptrashmon",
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
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashFromHand {
                                player: 0,
                                indices: vec![0],
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE3, &OPP_TRASH]);
        let mut g = base();
        g.turn = 1; // p1's turn = p0's [Opponent's Turn]
        // p0 has a field Digimon with Astamon buried (so its inherited box is live).
        g.players[0].battle.push(inst(1, &["BT13-084", "T-PUR3"]));
        g.players[0].hand = vec!["T-PUR3".into()]; // a card to be trashed
        g.players[0].trash = vec!["T-PUR3".into()]; // a Lv≤4 purple to recur
        g.players[1].battle.push(inst(20, &["T-OPPTRASH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        let mut played = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    played = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(played, "the inherited recur offered a trash play");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-PUR3")),
            "a Lv≤4 purple was played from trash"
        );
    }

    // box1 [When Digivolving]: digivolving into Astamon also deletes another purple and digivolves
    // Astamon on into a hand [Belphemon] for free.
    #[test]
    fn when_digivolving_deletes_purple_and_digivolves_into_belphemon() {
        static HOST4: CardDef = CardDef {
            number: "T-HOST4",
            name: "T-HOST4",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BELPHEMON, &OTHER_PURPLE, &PURPLE3, &HOST4]);
        let mut g = base();
        g.memory = 3; // digivolve cost 3
        g.players[0].battle.push(inst(1, &["T-HOST4"])); // digivolve target
        g.players[0].battle.push(inst(2, &["T-OP"])); // the other purple to delete
        g.players[0].hand = vec!["BT13-084".into(), "T-BELPH".into()];
        g.players[0].deck = vec!["T-PUR3".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other purple was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BELPH")),
            "Astamon digivolved on into Belphemon"
        );
    }
}
