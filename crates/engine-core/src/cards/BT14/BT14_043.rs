//! BT14-043 KoDokugumon（コドクグモン） — Digimon / Green / Lv.3 / DP 2000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Virus
//! Traits: Insectoid
//! [Effect]
//!   [On Play] By suspending 1 of your Digimon, suspend 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2415 — the effect may suspend your Digimon (the "By suspending" cost) even when your opponent
//!   has no Digimon (so the cost is still paid; the opponent-suspend half simply has no target).
//!
//! `[On Play]` (§15-7 cost-then-benefit): the cost is "suspend 1 of your Digimon" (any of your field
//! Digimon, including KoDokugumon itself, since the cost isn't self-excluded). The benefit is "suspend
//! 1 of your opponent's Digimon". Q2415: the cost is paid even with no opponent Digimon to suspend, so
//! the opponent half does nothing when the board is empty. The player may decline the By cost;
//! with no unsuspended own Digimon, no cost can be selected.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_043::SUSPEND_OPP;
use crate::decision::prompt::catalog::bt14_043::SUSPEND_OWN;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: true,
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        prompt: &SUSPEND_OWN,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // The benefit: suspend 1 opponent Digimon (Q2415: skipped with no opponent target, the
            // cost is paid either way).
            let Some(opp) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().suspended(false),
                false,
                &SUSPEND_OPP,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Suspend { iid: opp }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT14-043",
    name: "コドクグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By suspending 1 of your Digimon, suspend 1 of your opponent's Digimon.",
            "【登場時】自分のデジモン1体をレストさせることで、相手のデジモン1体をレストさせる。",
            "【登場時】使我方1隻數碼寶貝休息，並使對方1隻數碼寶貝休息。",
            "【登场时】可将我方的1只数码宝贝转换为休息状态，并将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play]: suspend your other Digimon (cost) → suspend an opponent Digimon.
    #[test]
    fn on_play_suspends_own_then_opponent() {
        let reg = Registry::new(vec![&CARD, &OTHER, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-OTH"], false)); // the cost target
        g.players[0].hand = vec!["BT14-043".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "own cost target suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent suspended"
        );
    }

    // Q2415: with no opponent Digimon, the cost is still paid (own Digimon suspends).
    #[test]
    fn on_play_pays_cost_even_with_no_opponent() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-OTH"], false));
        g.players[0].hand = vec!["BT14-043".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Q2415: the suspend cost is paid even with no opponent target"
        );
    }
}
