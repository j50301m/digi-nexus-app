//! BT7-077 Nidhoggmon（ニーズヘッグモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega, [Dark Dragon], Virus.
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: When you trash this card in your hand using one of your effects, gain 1 memory.
//!         [When Digivolving] You may trash 1 card in your hand to delete 1 of your opponent's level
//!         4 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] (A1 self-in-hand, BT6-078 idiom): a SELF reactor on `When::HandTrashedByEffect` with
//!   `ActiveAt::Hand` — when one of the controller's effects trashes THIS card from the hand, gain 1
//!   memory (unconditional, no gate; `Op::GainMemory`).
//! - effect[1] `[When Digivolving]`: a you-may "trash 1 card in your hand" §15-7 cost → delete 1
//!   opponent Lv.≤4 Digimon. ordering: a labeled yes/no gate FIRST (§15-7-5: offered
//!   whenever the hand has a card to pay with — a deletable target is not part of that), then trash
//!   the chosen hand card + delete the chosen target. The deletion is mandatory once the cost is paid.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_077::DELETE_PICK;
use crate::decision::prompt::catalog::bt7_077::TRASH_GATE;
use crate::decision::prompt::catalog::bt7_077::TRASH_PICK;

/// A1: when one of the controller's effects trashes THIS card from the hand, gain 1 memory.
fn self_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[When Digivolving]`: by trashing 1 hand card, delete 1 opponent Lv.≤4 Digimon.
const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // The deletion is mandatory once the cost is paid.
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-077",
    name: "ニーズヘッグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may trash 1 card in your hand to delete 1 of your opponent's level 4 or lower Digimon.",
                "【進化時】自分の手札を1枚破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【進化時】廢除我方手牌1張，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【进化时】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you trash this card in your hand using one of your effects, gain 1 memory.",
                "自分の効果でこのカードが手札から破棄されたとき、メモリーを+1する。",
                "因我方的效果而使這張卡片從手牌中被廢除時，記憶體+1。",
                "当此卡牌因我方的效果从手牌中被丢弃时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Basefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE4: CardDef = CardDef {
        number: "T-F4",
        name: "Foefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // A1: a friendly effect trashes Nidhoggmon from hand → gain 1 memory.
    #[test]
    fn self_trash_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TRASHER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-TRSH"]));
        g.players[0].hand = vec!["BT7-077".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT7-077".to_string()),
            "Nidhoggmon trashed"
        );
        assert_eq!(crate::memory_from(c, 0), mem_before + 1, "gained 1 memory");
    }

    // [When Digivolving]: trash a hand card → delete the Lv.4 foe (the Lv.5 foe is out of range).
    #[test]
    fn when_digivolving_trashes_to_delete_le4() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FILLER, &FOE4, &FOE5]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-B5"])); // Lv.5 purple source
        g.players[0].hand = vec!["BT7-077".into(), "T-FILL".into()]; // BT7-077 + a card to pay
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(on_field(10, &["T-F4"])); // Lv.4 — deletable
        g.players[1].battle.push(on_field(11, &["T-F5"])); // Lv.5 — out of range
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut answered_gate = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!answered_gate) {
                answered_gate = true;
            }
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo if !answered_gate => {
                    answered_gate = true;
                    e.answer_choice(Answer::Bool(true)) // pay the trash cost
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash the filler
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&11),
                        "the Lv.5 foe is out of the ≤Lv.4 scope"
                    );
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
            "Lv.4 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 foe survives"
        );
    }

    // §15-7-5 (ruling 99): with a hand card to trash the gate is offered even when every opponent
    // Digimon is out of range. Opting in really trashes the hand card, the delete half finds
    // nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_trash_gate_is_offered_with_only_out_of_range_targets() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FILLER, &FOE5]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-B5"]));
        g.players[0].hand = vec!["BT7-077".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(on_field(11, &["T-F5"])); // only a Lv.5 — never a target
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
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.intent == PickIntent::MayActivate)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo if d.prompt.intent == PickIntent::MayActivate => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the cost really was paid — the hand card is in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 foe is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
