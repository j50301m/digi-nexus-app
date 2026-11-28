//! BT14-051 Okuwamon（オオクワモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / digivolve Green 3 from Lv.4
//!   / Ultimate / Virus
//! Traits: Insectoid
//! [Effect]
//!   [End of Opponent's Turn][Once Per Turn] By suspending 1 of your Digimon, reveal the top 5 cards
//!     of your deck. Add 2 green Digimon cards among them to the hand. Return the rest to the bottom
//!     of deck.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2419 — if fewer than 2 green Digimon are revealed, add as many as possible (so 1 / 0 is fine).
//!
//! References: §15-7, §15-7-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt14_051::GROUP_GREEN_DIGIMON;

use crate::decision::prompt::catalog::bt14_051::ADD_PICK;
use crate::decision::prompt::catalog::bt14_051::GATE;
use crate::decision::prompt::catalog::bt14_051::SUSPEND_PICK;

const END_OF_OPPONENT_TURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&GATE),
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: false,
        candidates: |ctx| {
            // §15-7 cost candidates: the controller's UNSUSPENDED field Digimon (incl. Okuwamon itself).
            let cost_cands = ctx.all_digimons(Filter::your_digimon().suspended(false));
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let p = ctx.controller;

        // §15-7-2: reveal and choose only once the cost was actually paid.
        Ok(Outcome::reveal(
            p,
            5,
            RevealRemainder::DeckBottom,
            move |ctx, batch| {
                let reveal = ctx.revealed(&batch);
                // "2 green Digimon cards among them" (Q2419: as many as possible → min 0, max 2).
                let green_digimon_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |d| {
                    d.card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Green)
                });
                let groups = vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_GREEN_DIGIMON.clone()),
                    eligible: green_digimon_offsets,
                    min: 2,
                    max: 2,
                }];
                let to_hand_offsets =
                    ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?;
                Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                }]))
            },
        ))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT14-051",
    name: "オオクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[End of Opponent's Turn][Once Per Turn]",
            "【相手のターン終了時】［ターンに1回］",
            "【對方回合結束時】［每回合1次］",
            "【对方的回合结束时】[每回合1次]",
        )),
        text: PromptText::new(
            "[End of Opponent's Turn][Once Per Turn] By suspending 1 of your Digimon, reveal the top 5 cards of your deck. Add 2 green Digimon cards among them to the hand. Return the rest to the bottom of deck.",
            "【相手のターン終了時】［ターンに1回］自分のデジモン1体をレストさせることで、自分のデッキの上から5枚オープンする。その中の緑のデジモンカード2枚を手札に加える。残りはデッキの下に戻す。",
            "【對方回合結束時】［每回合1次］使我方1隻數碼寶貝休息，並從我方卡組最上面翻開5張卡片。將其中2張綠色數碼寶貝卡加入手牌。其餘卡片放回卡組下面。",
            "【对方的回合结束时】[每回合1次]可将我方的1只数码宝贝转换为休息状态，并翻开我方卡组最上方的5张卡牌。将其中的2张绿色数码宝贝卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::EndOfOpponentTurn,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &END_OF_OPPONENT_TURN_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_OPT: CardDef = CardDef {
        number: "T-GOP",
        name: "Green Option",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [End of Opponent's Turn]: on the opponent's turn ending, suspend Okuwamon → reveal top 5 →
    // add the 2 green Digimon (an Option / red are not eligible), rest to the deck bottom.
    #[test]
    fn end_of_opp_turn_suspends_and_adds_two_green_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN, &GREEN_OPT, &RED]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (p1); Okuwamon's controller is p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-051"], false));
        // deck top (Vec tail) → bottom: GREEN, GREEN, RED, GREEN_OPT, RED.
        g.players[0].deck = vec![
            "T-RED".into(),
            "T-GOP".into(),
            "T-RED".into(),
            "T-GRN".into(),
            "T-GRN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        // End the opponent's (p1's) Main phase → handover triggers the [End of Opponent's Turn] box.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])), // the 2 green
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        let green_in_hand = c.players[0].hand.iter().filter(|x| *x == "T-GRN").count();
        assert_eq!(green_in_hand, 2, "added the 2 green Digimon");
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-GOP"),
            "the green Option is not a green Digimon"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-RED"),
            "the red Digimon is not green"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a suspend lock (§15-1-3) leaves the cost unpaid, so the reveal never happens and the
    // player is never asked which revealed cards to add.
    #[test]
    fn a_locked_suspend_never_asks_which_cards_to_add() {
        let reg = Registry::new(vec![&CARD, &GREEN, &GREEN_OPT, &RED]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — its end triggers the box
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT14-051"], false)));
        g.players[0].deck = vec![
            "T-RED".into(),
            "T-GOP".into(),
            "T-RED".into(),
            "T-GRN".into(),
            "T-GRN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut labels: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.as_ref().map(|l| l.en.to_string());
            let kind = d.kind.selection_kind().clone();
            if let Some(l) = label {
                labels.push(l);
            }
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            !labels.iter().any(|l| l == ADD_PICK.en.as_ref()),
            "no add-to-hand pick when the suspend cost cannot be paid: {labels:?}"
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 5, "the deck was never revealed");
        assert!(c.players[0].hand.is_empty(), "nothing reached the hand");
    }

    #[test]
    fn paid_reveal_rejects_under_adding() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &GREEN, &GREEN_OPT, &RED]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 0;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT14-051"], false));
            g.players[0].deck = vec![
                "T-RED".into(),
                "T-GOP".into(),
                "T-RED".into(),
                "T-GRN".into(),
                "T-GRN".into(),
            ];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            assert_eq!(
                crate::cards::common::act_with_placement_order(&mut e, Action::Pass),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().map(|d| d.kind.selection_kind()),
                Some(DecisionKind::ChooseGrouped { .. })
            ));
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Indices(vec![0, 1])
                ),
                StepResult::Idle
            );
            assert_eq!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .filter(|c| c.number() == "T-GRN")
                    .count(),
                2
            );
        }
    }
}
