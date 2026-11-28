//! BT15-009 Meramon（メラモン） — Digimon / Red / Lv.4 / DP 4000 / play 3 / digivolve Red 2 from Lv.3 /
//!   Champion / Data / [Flame].
//! Effect: [Main][Once Per Turn] By paying 2 cost, delete 1 of your opponent's Digimon with DP less
//!   than or equal to this Digimon's DP.
//! Inherited: (none)
//! Security: (none)
//!
//! - §15-7-4: paying the "by paying 2 cost" is the player's choice, so a labeled gate opens the run.
//!
//! References: §15-7, §15-7-5, §15-8-4-4-1, §4-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_009::DELETE_PICK;
use crate::decision::prompt::catalog::bt15_009::MAIN_GATE;

/// "1 of your opponent's Digimon with DP ≤ this Digimon's DP" — the cap is THIS Digimon's live
/// effective DP, read at resolution (so a +DP buff on Meramon widens the reach, a -DP one narrows it).
fn deletable(ctx: &Ctx) -> Vec<Iid> {
    let Some(me) = ctx.self_iid.clone() else {
        return Vec::new();
    };
    let cap = ctx.dp(&me);
    ctx.all_digimons(Filter::opponent_digimon().max_dp(cap))
}

const MAIN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PayMemory { amount: 2 }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-8-3-7: the DP cap and the candidates are read on the post-payment board.
        let cands = deletable(ctx);
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-009",
    name: "メラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main] [Once Per Turn]",
            "【メイン】［ターンに1回］",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main] [Once Per Turn] By paying 2 cost, delete 1 of your opponent's Digimon with DP less than or equal to this Digimon’s DP.",
            "【メイン】［ターンに1回］2コスト支払うことで、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
            "【主要】［每回合1次］耗費2消耗值，並消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
            "【主要】[每回合1次]可支付2费用，并消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &MAIN_DELETE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP4K: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6K: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] pay 2: delete the ≤4000 opponent; the 6000 (> 4000 DP) is not a candidate.
    #[test]
    fn pays_two_and_deletes_le_self_dp() {
        let reg = Registry::new(vec![&CARD, &OPP4K, &OPP6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-009"])); // 4000 DP
        g.players[1].battle.push(inst(10, &["T-O4"])); // 4000 → deletable (≤ 4000)
        g.players[1].battle.push(inst(11, &["T-O6"])); // 6000 → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤4000 opponent is offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤4000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "6000 opponent survives"
        );
        assert_eq!(c.memory, 3, "paid 2 cost (5 → 3)");
    }

    // §15-7-5 / §15-8-4-4-1: paying 2 memory is always possible, so the [Main] is declarable and
    // really paid with no deletable opponent Digimon — the delete half then finds nothing.
    #[test]
    fn the_main_is_declarable_with_no_deletable_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-009"])); // 4000 DP
        g.players[1].battle.push(inst(10, &["T-O6"])); // 6000 DP — above the cap
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "the memory cost is payable, so the [Main] is declarable"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&MAIN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&MAIN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate was offered with nothing to delete");
        let c = e.committed();
        assert_eq!(c.memory, 3, "the 2 cost really was paid (5 → 3)");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the over-cap opponent was not deleted"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // §15-7-4: declining the gate pays no memory, deletes nothing, and leaves the
    // [Once Per Turn] use unspent (the [Main] is still declarable afterwards).
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP4K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-009"]));
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5, "no cost was paid");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "nothing was deleted"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "§15-14-1: declining spent no [Once Per Turn] use"
        );
    }

    // A +DP buff on Meramon widens the cap so a 6000-DP opponent becomes deletable.
    #[test]
    fn buffed_dp_widens_reach() {
        let reg = Registry::new(vec![&CARD, &OPP6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        let mut me = inst(1, &["BT15-009"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Dp(3000),
            crate::DurationData::ThisTurn, // 4000 + 3000 = 7000 ≥ 6000
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "6000 opponent now deletable"
        );
    }
}
