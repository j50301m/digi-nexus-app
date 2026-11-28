//! EX10-004 Cupimon（キュピモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Mini Angel].
//! Number: EX10-004 · Name: Cupimon · Card Type: Digi-Egg · Colour: Purple · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Mini Angel].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When any of your Digimon with [Lucemon] in their names move from the
//!   breeding area to the battle area, by trashing 1 card in your hand, ＜Draw 1＞ and gain 1 memory.
//! [Security] (none)
//!
//! References: Q2668, Q5010, §15-14-1, §15-7, §15-7-4.

use crate::card_query::catalog::ex10_004 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_004::TRASH_GATE;
use crate::decision::prompt::catalog::ex10_004::TRASH_HAND_PICK;

/// Shared body for both Whens: on YOUR [Lucemon]-name Digimon moving breeding→battle, by trashing 1
/// hand card, ＜Draw 1＞ and gain 1 memory.
const ON_LUCEMON_MOVES_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::MovedToBattle { iid: moved, owner } = ctx.event.clone() else {
            return false;
        };

        if ctx.game.turn() != ctx.controller || owner != ctx.controller {
            return false;
        }

        if !ctx.matches_name(&moved, &query::NAME_CONTAINS_LUCEMON) {
            return false;
        }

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
            prompt: &TRASH_HAND_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![
                Op::Draw {
                    player: ctx.controller,
                    n: 1,
                },
                Op::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-004",
    name: "キュピモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINI_ANGEL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0, 1],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When any of your Digimon with [Lucemon] in their names move from the breeding area to the battle area, by trashing 1 card in your hand, ＜Draw 1＞ and gain 1 memory.",
            "【自分のターン】[ターンに1回]名称に「ルーチェモン」を含む自分のデジモンが育成エリアからバトルエリアに移動したとき、自分の手札1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
            "【我方回合】［每回合1次］我方名稱含有「光明獸」的數碼寶貝從育成區移動到戰鬥區時，廢除我方手牌1張，《1抽》、記憶體+1。",
            "【我方的回合】[每回合1次]当我方名称中包含“光明兽”的数码宝贝从养成区移动到战斗区时，可丢弃我方的1张手牌，并《抽1张卡》，且内存值+1。",
        ),
    }],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &ON_LUCEMON_MOVES_STAGES,
        };
        &[
            // The broadcast half: ANOTHER of your [Lucemon]-name Digimon moves (this egg buried elsewhere).
            BOX_0.at(When::WhenDigimonMovesToBattle),
            // Q5010: the box ALSO fires when the CARRIER itself is the moving [Lucemon] — the self-trigger
            // half (the broadcast excludes the mover). Same body.
            BOX_0.at(When::WhenMoving),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] card whose effect performs the breeding→battle move (the BT1-089 op choke).
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-TRIG",
        name: "Trigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A [Lucemon]-name Lv.3 host (movable; name contains "Lucemon").
    static LUCEMON: CardDef = CardDef {
        number: "T-LUC",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A NON-[Lucemon] Lv.3 host (the name gate fails).
    static NOTLUC: CardDef = CardDef {
        number: "T-NL",
        name: "Notmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 60;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-004");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "小天使型"));
        assert_eq!(CARD.effects.len(), 2, "broadcast + self-move halves");
        assert!(
            CARD.effects
                .iter()
                .all(|e| matches!(e.active_at, ActiveAt::Inherited))
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| matches!(e.when, When::WhenDigimonMovesToBattle))
        );
        assert!(
            CARD.effects
                .iter()
                .any(|e| matches!(e.when, When::WhenMoving))
        );
    }

    // Broadcast half: a DIFFERENT [Lucemon] of yours moves; Cupimon (buried under a non-moving host)
    // trashes 1 hand → draws 1 + gains 1 memory.
    #[test]
    fn broadcast_lucemon_move_trashes_draws_gains() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &LUCEMON, &NOTLUC, &FILLER]);
        let mut g = base_game();
        // Cupimon buried under a NON-moving host (so its inherited box observes the broadcast).
        g.players[0].battle.push(inst(1, &["EX10-004", "T-NL"]));
        g.players[0].battle.push(inst(2, &["T-TRIG"])); // the move trigger
        g.players[0].breeding.push(inst(50, &["T-LUC"])); // a [Lucemon] to move
        g.players[0].hand = vec!["T-FILL".into()]; // the cost card
        g.players[0].deck = vec!["T-FILL".into()]; // a card to draw
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "cost hand card trashed"
        );
        // net hand: -1 (trash) +1 (draw) = same count, but the drawn card is a new copy.
        assert_eq!(c.players[0].hand.len(), hand_before, "trash 1 then draw 1");
        assert_eq!(c.memory, 1, "gained 1 memory");
    }

    // Q5010 self half: the host CARRYING Cupimon is itself the moving [Lucemon] → still fires.
    #[test]
    fn self_move_of_carrier_lucemon_fires() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &LUCEMON, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(2, &["T-TRIG"]));
        // Cupimon sits UNDER a [Lucemon] host in the BREEDING area; the trigger moves that stack.
        g.players[0].breeding.push(inst(50, &["EX10-004", "T-LUC"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 50),
            "the carrier [Lucemon] moved to battle"
        );
        assert_eq!(
            c.memory, 1,
            "Q5010: fired on the carrier's own move → gained 1 memory"
        );
    }

    // §15-7-4: the "by trashing 1 card in your hand" cost is offered as a labeled gate, and
    // declining it trashes nothing, draws nothing and gains no memory.
    #[test]
    fn declining_the_cost_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &LUCEMON, &NOTLUC, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-004", "T-NL"]));
        g.players[0].battle.push(inst(2, &["T-TRIG"]));
        g.players[0].breeding.push(inst(50, &["T-LUC"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the trash cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "declined — nothing trashed and nothing drawn"
        );
        assert_eq!(c.memory, 0, "declined — no memory gained");
    }

    // Name gate: a NON-[Lucemon] move does not fire (revert-sensitive to the name gate).
    #[test]
    fn non_lucemon_move_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &NOTLUC, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-004", "T-NL"])); // Cupimon under a non-Lucemon host
        g.players[0].battle.push(inst(2, &["T-TRIG"]));
        g.players[0].breeding.push(inst(50, &["T-NL"])); // a NON-[Lucemon] mover
        g.players[0].hand = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "no [Lucemon] → cost not paid"
        );
        assert_eq!(c.memory, 0, "no [Lucemon] → no memory gain");
    }
}
