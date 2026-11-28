//! EX2-051 ADR-07 Palates Head（ADR-07=パラティスヘッド） — Digimon / White / Level none / DP 3000 / play 6.
//! Traits: [D-Reaper] / [Reconnaissance Agent].
//! [Effect]
//!   [Main] If you have a [Mother D-Reaper] in play, you may suspend this Digimon to delete 1 of your
//!     opponent's Digimon with DP less than or equal to this Digimon's DP.
//! [Inherited] (none) · [Security] (none)
//!
//! - `[Main]`: gated on a [Mother D-Reaper] in play; the "you may suspend this Digimon" is the
//!   optional §15-7 cost → a labeled yes/no gate (offered whenever this Digimon can suspend; §15-7-5
//!   leaves the target pool to the continuation). The cap is exactly this Digimon's EFFECTIVE DP — NOT raised by any
//!   DP-deletion-cap bonus (this is a DP compare, not a "DP N or less" numeric cap; the +cap providers
//!   don't apply). Then delete 1 opponent Digimon with effective DP ≤ this Digimon's effective DP.

use crate::card_query::catalog::ex2_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_051::DELETE_PROMPT;
use crate::decision::prompt::catalog::ex2_051::GATE_PROMPT;

const MAIN_DELETE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "If you have a [Mother D-Reaper] in play".
        if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
            d.matches_name(&query::NAME_EXACT_1)
        }) {
            return false;
        }
        // The §15-7 cost needs this Digimon unsuspended.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether an eligible delete target exists is read after the suspend is paid.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GATE_PROMPT),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // Q3292: the cap is this Digimon's EFFECTIVE DP, re-read on the post-cost board.
            let cap = ctx.dp(&me);
            let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(cap),
                false,
                &DELETE_PROMPT,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX2-051",
    name: "ADR-07=パラティスヘッド",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::RECONNAISSANCE_AGENT],
    effect_texts: &[EffectText {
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
            "[Main] If you have a [Mother D-Reaper] in play, you may suspend this Digimon to delete 1 of your opponent's Digimon with DP less than or equal to this Digimon's DP.",
            "【メイン】自分の「マザー デ・リーパー」がいるとき、このデジモンをレストさせることで、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
            "【主要】場上存在我方的「母型數碼死神」時，使此數碼寶貝休息，並消滅對方1隻DP值低於此數碼寶貝的數碼寶貝。",
            "【主要】当我方的场上存在“母型数码死神”时，可将此数码宝贝转换为休息状态，并消灭对方1只DP不高于此数码宝贝的数码宝贝。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
            // performed — an already-suspended or suspend-locked source cannot pay.
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid.clone().is_some_and(|me| {
                    !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                })
            })),
            stages: &MAIN_DELETE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOTHER: CardDef = CardDef {
        number: "EX2-007",
        name: "マザー デ・リーパー",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        dp: CardNumber::new(15000),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // With a Mother in play: suspend to delete a ≤3000 opponent; an 8000 opponent isn't eligible.
    #[test]
    fn main_deletes_le_self_dp_with_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-051"])); // 3000 DP
        g.players[0].battle.push(inst(2, &["EX2-007"])); // Mother in play
        g.players[1].battle.push(inst(10, &["T-SM"])); // 3000 ≤ 3000 → eligible
        g.players[1].battle.push(inst(11, &["T-BIG"])); // 8000 → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(!options.contains(&11), "8000 DP is not an eligible target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤3000 opponent deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "self suspended"
        );
    }

    // Without a Mother: the [Main] does nothing.
    #[test]
    fn no_mother_no_effect() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-051"]));
        g.players[1].battle.push(inst(10, &["T-SM"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        // No Mother → the effect produces nothing; the action resolves without deleting.
        assert!(r == StepResult::Idle || r == StepResult::AwaitDecision);
        // Drive any stray decisions to completion, then assert the target survived.
        let mut e2 = e;
        let mut rr = r;
        let mut guard = 0;
        while rr == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            rr = e2.answer_choice(Answer::Bool(false));
        }
        assert!(
            e2.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "target survives"
        );
    }

    // §15-7-5 (裁決 99): the delete target is the BENEFIT, so an out-of-range opponent board does
    // not close the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_eligible_target() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-051"])); // 3000 DP
        g.players[0].battle.push(inst(2, &["EX2-007"])); // Mother in play
        g.players[1].battle.push(inst(11, &["T-BIG"])); // 8000 — out of range
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&GATE_PROMPT)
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
                        == Some(&GATE_PROMPT)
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
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend really was paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000-DP Digimon was never a candidate"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: a suspend LOCK bars the cost just as being suspended does.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["EX2-051"])));
        g.players[0].battle.push(inst(2, &["EX2-007"]));
        g.players[1].battle.push(inst(10, &["T-SM"]));
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked ADR-01 cannot declare the [Main]: {legal:?}"
        );
    }
}
