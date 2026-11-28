//! BT16-082 Ukkomon（ウッコモン） — Digimon / White / Lv.3 / DP 2000 / play 3 / Rookie / Free / [Ancient Fairy].
//! Digivolve: (colorless) Lv.2: Cost 1.
//! Effect: [Your Turn] [Once Per Turn] When one of your Digimon moves from the breeding area to the
//!           battle area, reveal the top 3 cards of your deck. Add 1 Digimon card or Tamer card among
//!           them to the hand. Return the rest to the bottom of the deck. Then, you may hatch in your
//!           breeding area.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2668, Q2669, Q2670, Q2671.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_082::ADD_PICK;
use crate::decision::prompt::catalog::bt16_082::HATCH_GATE;

fn on_your_digimon_moves(ctx: &Ctx) -> RunResult {
    let Event::MovedToBattle { owner, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] + "one of YOUR Digimon" (Q2668: includes this Ukkomon itself moving).
    if ctx.game.turn() != ctx.controller || owner != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let mut ops: Vec<Op> = Vec::new();
            if !revealed.is_empty() {
                // "Add 1 Digimon card or Tamer card among them" — mandatory pick if any.
                let chosen = pick_one_revealed_where(
                    ctx,
                    &revealed,
                    |r| matches!(r.card_type(), CardType::Digimon | CardType::Tamer),
                    &ADD_PICK,
                )?;
                let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
                ops.push(Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                });
            }
            if ops.is_empty() {
                return may_hatch(ctx);
            }
            Ok(Outcome::then_sequence(ops, |ctx, _applied| may_hatch(ctx)))
        },
    ))
}

fn may_hatch(ctx: &Ctx) -> RunResult {
    let player = ctx.controller;
    let can_hatch = ctx.game.breeding(player).next().is_none() && ctx.game.egg_deck_len(player) > 0;
    Ok(if can_hatch && ctx.pick_yesno_prompt(&HATCH_GATE)? {
        Outcome::Sequence(vec![Op::HatchDigiEgg { player }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT16-082",
    name: "ウッコモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[], // colorless: any-colour Lv.2 source
        level: Some(2),
        cost: 1,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANCIENT_FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your Digimon moves from the breeding area to the battle area, reveal the top 3 cards of your deck. Add 1 Digimon card or Tamer card among them to the hand. Return the rest to the bottom of the deck. Then, you may hatch in your breeding area.",
            "【自分のターン】[ターンに1回]自分のデジモンが育成エリアからバトルエリアに移動したとき、自分のデッキの上から3枚オープンする。その中のデジモンカード/テイマーカード1枚を手札に加える。残りはデッキの下に戻す。その後、自分の育成エリアに孵化できる。",
            "【我方回合】［每回合1次］我方數碼寶貝從育成區移動到戰鬥區時，從我方卡組最上面翻開3張卡片。將其中1張數碼寶貝卡/馴獸師卡加入手牌。其餘卡片放回卡組下面。之後，可以在我方育成區進行孵化。",
            "【我方的回合】[每回合1次]当我方的数码宝贝从养成区移动到战斗区时，翻开我方卡组最上方的3张卡牌。将其中的1张数码宝贝卡牌/驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，可以在我方的养成区中孵化。",
        ),
    }],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_your_digimon_moves(ctx),
        };
        &[
            // The broadcast half: ANOTHER of your Digimon moves breeding→battle (this Ukkomon sits in the
            // battle area and observes). `enqueue_moved_observers` SKIPS the mover, so this never reaches
            // Ukkomon's own move — Q2668 needs the self-trigger half below.
            BOX_0.at(When::WhenDigimonMovesToBattle),
            // Q2668: the box ALSO fires when Ukkomon ITSELF moves breeding→battle. That move rides the
            // `When::WhenMoving` self-trigger (subject == the mover) — the broadcast above excludes the
            // mover — so the same body is registered on the self half too.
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
        colors: &[Color::Red],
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
    static MOVER: CardDef = CardDef {
        number: "T-MOV",
        name: "Movmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DIGI: CardDef = CardDef {
        number: "T-DG",
        name: "Digimon4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OP",
        name: "Optionmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: your breeding Digimon moves to battle → reveal top 3, add the Digimon, rest to deck
    // bottom. (No hatch: egg deck empty.)
    #[test]
    fn move_triggers_reveal_add() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &MOVER, &DIGI, &OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 60;
        // Ukkomon on the field (top so its [Your Turn] box is live).
        g.players[0].battle.push(inst(1, &["BT16-082"]));
        g.players[0].battle.push(inst(2, &["T-TRIG"])); // the move trigger
        g.players[0].breeding.push(inst(50, &["T-MOV"])); // a breeding Digimon to move
        // top 3 (offset 0..2): DIGI, OPTION, OPTION → only DIGI is addable.
        g.players[0].deck = vec!["T-OP".into(), "T-OP".into(), "T-DG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // no hatch
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DG".to_string()),
            "the Digimon was added to the hand"
        );
        // The two Options went to the deck bottom (not the hand).
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OP"),
            "the Options returned to the deck"
        );
    }

    // §15-14-1: Ukkomon's own move spent the [Once Per Turn]; another Digimon moving the same turn
    // does not fire the broadcast half a second time.
    #[test]
    fn the_two_halves_share_one_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &MOVER, &DIGI, &OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT16-082"]));
        g.players[0].battle.push(inst(2, &["T-TRIG"]));
        g.players[0].breeding.push(inst(50, &["T-MOV"]));
        g.players[0].deck = vec!["T-OP".into(), "T-OP".into(), "T-DG".into()];
        // The self-move half (entry 1) already fired this turn.
        g.set_top_use_count(1, 1, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseCards { .. } => panic!("the box fired a second time this turn"),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "no reveal-add: the shared use was spent"
        );
        assert_eq!(c.players[0].deck.len(), 3, "the deck was not touched");
    }

    // Q2668: the effect ALSO fires when Ukkomon ITSELF moves from breeding to battle.
    #[test]
    fn fires_when_ukkomon_itself_moves() {
        let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &DIGI, &OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 60;
        // Ukkomon is IN the breeding area (Lv.3 ≥ 3 → movable); a trigger moves it.
        g.players[0].battle.push(inst(2, &["T-TRIG"]));
        g.players[0].breeding.push(inst(50, &["BT16-082"]));
        g.players[0].deck = vec!["T-OP".into(), "T-OP".into(), "T-DG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Ukkomon moved to the battle area AND fired its own box (added the Digimon).
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 50),
            "Ukkomon moved to battle"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DG".to_string()),
            "Q2668: fired on its own move"
        );
    }
    #[test]
    fn hatch_question_follows_completed_reveal_and_empty_deck_still_allows_hatching() {
        static EGG: CardDef = CardDef {
            number: "T-EGG",
            name: "Egg",
            card_type: CardType::DigiEgg,
            colors: &[Color::Blue],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        for empty in [false, true] {
            for hatch in [false, true] {
                let reg = Registry::new(vec![&CARD, &MOVE_TRIGGER, &MOVER, &DIGI, &OPTION, &EGG]);
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 4;
                g.memory = 5;
                g.next_iid = 60;
                g.players[0].battle =
                    vec![inst(1, &[CARD.number]), inst(2, &[MOVE_TRIGGER.number])];
                g.players[0].breeding = vec![inst(50, &[MOVER.number])];
                g.players[0].egg_deck = vec![EGG.number.into()];
                if !empty {
                    g.players[0].deck = vec![
                        OPTION.number.into(),
                        OPTION.number.into(),
                        DIGI.number.into(),
                    ];
                }
                let mut e = Engine::new(g, &reg);
                let mut result = e.act(Action::ActivateMain { iid: 2 });
                let mut saw_hatch = false;
                for _ in 0..16 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap().clone();
                    result = match d.kind.selection_kind().clone() {
                        DecisionKind::OrderCards {
                            constraints,
                            selected,
                            ..
                        } => e.answer_choice(Answer::Indices(
                            constraints
                                .complete_order(&selected, &selected)
                                .expect("valid default order"),
                        )),
                        DecisionKind::ChooseCards { .. } => {
                            e.answer_choice(Answer::Indices(vec![0]))
                        }
                        DecisionKind::YesNo if d.prompt.label.as_ref() == Some(&HATCH_GATE) => {
                            saw_hatch = true;
                            assert_eq!(
                                e.game().players[0]
                                    .hand
                                    .iter()
                                    .any(|card| card.number() == &DIGI.number.to_string()),
                                !empty
                            );
                            assert_eq!(
                                e.game().players[0].deck,
                                if empty {
                                    vec![]
                                } else {
                                    vec![OPTION.number.to_string(); 2]
                                }
                            );
                            e.answer_choice(Answer::Bool(hatch))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        other => panic!("unexpected question: {other:?}"),
                    };
                }
                assert_eq!(result, StepResult::Idle);
                assert!(saw_hatch);
                assert_eq!(e.committed().players[0].breeding.len(), usize::from(hatch));
                assert_eq!(e.committed().players[0].egg_deck.len(), usize::from(!hatch));
            }
        }
    }
}
