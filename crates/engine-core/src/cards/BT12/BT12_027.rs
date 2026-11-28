//! BT12-027 Mermaimon（マーメイモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Aquabeast], Data.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [On Play][When Digivolving] By placing 1 of your other blue Digimon as the bottom
//!         digivolution card of this Digimon, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! One body shared by `[On Play]` AND `[When Digivolving]` (§15-7-2 "By placing …, <benefit>"): the
//! COST is placing 1 of your OTHER blue Digimon (a field instance, not self) as the bottom
//! digivolution card of THIS Digimon (Q2166: the placed Digimon's own digivolution cards are
//! trashed; the engine owns that via `Op::PlaceUnderAsDigivolution`). §15-7-4 makes that an optional
//! processing condition, so a labeled yes/no gate comes first and the box is skipped only when the
//! cost is unpayable. On payment, +2 memory. The two timings are two `Effect`s pointing
//! at the same `run` (no shared OPT key — there is no [Once Per Turn]).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_027::PLACE_GATE;
use crate::decision::prompt::catalog::bt12_027::PLACE_PICK;

static PLACE_OTHER_BLUE_GAIN_MEMORY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
        prompt: &PLACE_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT12-027",
    name: "マーメイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUABEAST],
    effect_texts: &[EffectText {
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
            "[On Play][When Digivolving] By placing 1 of your other blue Digimon as the bottom digivolution card of this Digimon, gain 2 memory.",
            "【登場時】【進化時】他の青の自分のデジモン1体をこのデジモンの進化元の下に置くことで、メモリー+2。",
            "【登場時】【進化時】將我方1隻其他的藍色數碼寶貝放置到此數碼寶貝的進化元下面，記憶體+2。",
            "【登场时】【进化时】可将我方另1只蓝色数码宝贝置于此数码宝贝的进化源最下方，并使内存值+2。",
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
                stages: &PLACE_OTHER_BLUE_GAIN_MEMORY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_OTHER_BLUE_GAIN_MEMORY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_OTHER: CardDef = CardDef {
        number: "T-BO",
        name: "BlueOthermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_OTHER: CardDef = CardDef {
        number: "T-RO",
        name: "RedOthermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place another blue Digimon under self → +2 memory; the placed one leaves the field.
    #[test]
    fn on_play_places_other_blue_and_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE_OTHER, &RED_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-BO"])); // a blue other Digimon
        g.players[0].battle.push(inst(3, &["T-RO"])); // a RED other (not eligible)
        g.players[0].hand = vec!["BT12-027".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2) && !options.contains(&3),
                        "only the blue other is eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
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
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed blue Digimon left the field"
        );
        // Mermaimon now has T-BO at the bottom of its stack.
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT12-027"))
            .unwrap();
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-BO"),
            "placed at the bottom"
        );
        // Net memory = -play cost (7) +2 gain = -5 vs before; the effect's contribution is the +2.
        assert_eq!(
            crate::memory_from(c, 0) - before,
            -7 + 2,
            "play cost 7, then +2 from the effect"
        );
    }

    // effect[1] [When Digivolving]: same body, driven via digivolve instead of a direct play.
    #[test]
    fn when_digivolving_places_other_blue_and_gains_two_memory() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_OTHER, &RED_OTHER, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"])); // digivolve target (Lv.4 blue)
        g.players[0].battle.push(inst(2, &["T-BO"])); // a blue other Digimon
        g.players[0].battle.push(inst(3, &["T-RO"])); // a RED other (not eligible)
        g.players[0].hand = vec!["BT12-027".into()];
        g.players[0].deck = vec!["T-RO".into()]; // §8-1-3 draw
        let before = crate::memory_from(&g, 0);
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2) && !options.contains(&3),
                        "only the blue other is eligible"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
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
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the placed blue Digimon left the field"
        );
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            me.stack().iter().any(|x| x == "T-BO"),
            "T-BO placed as a digivolution card"
        );
        // Net memory = -digivolve cost (3) +2 gain = -1 vs before.
        assert_eq!(
            crate::memory_from(c, 0) - before,
            -3 + 2,
            "digivolve cost 3, then +2 from the effect"
        );
    }

    // No other blue Digimon → the cost is unpayable → no memory gain.
    #[test]
    fn no_other_blue_no_benefit() {
        let reg = Registry::new(vec![&CARD, &RED_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(3, &["T-RO"])); // only a RED other
        g.players[0].hand = vec!["BT12-027".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        // memory only changed by the play cost (7), not by +2.
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before - 7,
            "no +2 (cost unpayable)"
        );
    }

    // §15-7-4: the "by placing …" cost is offered as a labeled gate, and answering yes really pays
    // it. (The benefit here is +2 memory, which can never be empty.)
    #[test]
    fn the_place_gate_is_offered_before_the_cost_is_paid() {
        let reg = Registry::new(vec![&CARD, &BLUE_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-BO"]));
        g.players[0].hand = vec!["BT12-027".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                    == Some(&PLACE_GATE)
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
                        == Some(&PLACE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the place gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4: declining the gate pays nothing and gains nothing.
    #[test]
    fn declining_the_place_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE_OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-BO"]));
        g.players[0].hand = vec!["BT12-027".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other blue Digimon stayed on the field"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 7,
            "only the play cost moved memory — no +2"
        );
    }
}
