//! BT6-065 Gundramon（ガンドラモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Machine]/[Three
//! Musketeers], Virus.
//! Digivolve: Black Lv.5: Cost 4.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [When Digivolving] Reveal the top 5 cards of your deck. You may use 1 Option card with a
//!         memory cost of 7 among them without paying its memory cost. Trash the remaining cards. If
//!         you don't use an Option card with this effect, delete 1 of your opponent's Digimon with a
//!         play cost of 4 or less.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1458, Q1459.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_065::DELETE_LE4;
use crate::decision::prompt::catalog::bt6_065::USE_PICK;

fn cost7_option(ctx: &Ctx, d: &impl CardFacts) -> bool {
    d.is_option_card()
        && ctx
            .option_use_cost(ctx.controller, CardZone::Deck, d)
            .equal_to(7)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let player = ctx.controller;
    Ok(Outcome::reveal(
        player,
        5,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let chosen = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |d| cost7_option(ctx, d),
                0,
                1,
                &USE_PICK,
            )?
            .first()
            .copied();
            let Some(offset) = chosen else {
                return trash_rest_then_fallback(batch, false);
            };
            Ok(Outcome::then_sequence(
                vec![Op::UseOptionFree {
                    player,
                    source: OptionUseSource::Revealed {
                        batch: batch.clone(),
                        offset,
                    },
                    payment: Payment::WithoutPaying,
                    used_to_security: false,
                    waive_color: false,
                }],
                move |_, applied| trash_rest_then_fallback(batch, applied.took_effect(0)),
            ))
        },
    ))
}

fn trash_rest_then_fallback(batch: RevealBatch, used: bool) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashRevealed { batch }],
        move |ctx, _| {
            if used {
                Ok(Outcome::Nothing)
            } else {
                Ok(ops_or_nothing(delete_one_cheap_opponent(ctx)?))
            }
        },
    ))
}

/// "delete 1 of your opponent's Digimon with a play cost of 4 or less".
fn delete_one_cheap_opponent(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon().max_play_cost(4),
            false,
            &DELETE_LE4,
        )?
        .map(|victim| Op::Delete { iid: victim })
        .into_iter()
        .collect())
}

pub static CARD: CardDef = CardDef {
    number: "BT6-065",
    name: "ガンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::THREE_MUSKETEERS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Reveal the top 5 cards of your deck. You may use 1 Option card with a memory cost of 7 among them without paying its memory cost. Trash the remaining cards. If you don't use an Option card with this effect, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
            "【進化時】自分のデッキの上から5枚オープンする。その中の使用コスト7のオプションカード1枚をコストを支払わずに使用できる。残ったカードは破棄する。この効果でオプションカードを使用しなかったとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
            "【進化時】從我方卡組最上面翻開5張卡片。其中1張消耗值7的行動卡不需耗費消耗值即可使用。廢除其餘卡片。以此效果無法使用行動卡時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
            "【进化时】翻开我方卡组最上方的5张卡牌。可以不支付费用使用其中1张费用为7的选项卡牌。剩余的卡牌丢弃。当通过此效果没有使用选项卡牌时，消灭对方1只登场费用不高于4的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A cost-7 Option whose [Main] draws 1 — the use canary.
    static OPT7: CardDef = CardDef {
        number: "T-OPT7",
        name: "Opt7mon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(7),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LE4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-065"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [When Digivolving]: a cost-7 Option is revealed → opt in to use it (it draws 1); the rest are
    // trashed; the opponent is NOT deleted (an Option WAS used).
    #[test]
    fn reveal_use_option_no_delete() {
        let reg = Registry::new(vec![&CARD, &BASE5, &OPT7, &FILLER, &OPP_LE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"]));
        g.players[0].hand = vec!["BT6-065".into()];
        // Deck tail = top. The §8-1-3 digivolve draw fires BEFORE [When Digivolving] and takes the
        // current top (a T-F); the reveal then pops the next 5 (here 5 remain), whose window
        // top→down ends with T-OPT7 at the bottom offset. So the cost-7 Option survives the draw
        // and is among the revealed cards.
        g.players[0].deck = vec![
            "T-OPT7".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
        ];
        g.players[1].battle.push(stack_of(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // use the option
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // which option (forced)
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)), // digivolve line pick
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The cost-7 Option resolved its [Main] (drew 1) and went to the trash; opponent survives.
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT7"),
            "option used → trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent NOT deleted (option used)"
        );
    }

    // ja「この効果でオプションカードを使用しなかった場合」: an Option-use lock refuses the use, so
    // the unconsumed public slot is trashed with the rest and the delete branch runs.
    #[test]
    fn a_locked_option_use_still_takes_the_delete_branch() {
        let reg = Registry::new(vec![&CARD, &BASE5, &OPT7, &FILLER, &OPP_LE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.timed_option_locks.push(crate::state::TimedOptionLock(
            0,
            crate::DurationData::ThisTurn,
            None,
        )); // p0 can't use Option cards
        g.players[0].battle.push(stack_of(1, &["T-BASE5"]));
        g.players[0].hand = vec!["BT6-065".into()];
        g.players[0].deck = vec![
            "T-OPT7".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
        ];
        g.players[1].battle.push(stack_of(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OPT7"),
            "a refused use leaves no card in hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-OPT7"),
            "the lock refused the use, so the card is one of the trashed rest"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "and the effect didn't use, so the delete happened"
        );
    }

    // [When Digivolving]: no cost-7 Option revealed → trash all + delete 1 opponent ≤4.
    #[test]
    fn reveal_no_option_deletes_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FILLER, &OPP_LE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"]));
        g.players[0].hand = vec!["BT6-065".into()];
        // The §8-1-3 digivolve draw fires BEFORE [When Digivolving] and takes the current top
        // (1 T-F → hand); the reveal then pops the remaining 3, all trashed (none is a cost-7
        // Option). So the deck needs 4 to leave 3 revealed-and-trashed.
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into(), "T-F".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)), // digivolve line pick
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent ≤4 deleted (no option used)"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-F").count(),
            3,
            "all revealed trashed"
        );
    }
    #[test]
    fn owned_real_option_use_precedes_rest_without_hand_waypoint() {
        let reg = Registry::new(
            [
                "BT6-065", "BT6-105", "ST5-10", "ST1-02", "ST1-03", "ST1-04", "ST1-05", "ST1-06",
            ]
            .into_iter()
            .map(|card| crate::cards::card(card).unwrap())
            .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].battle = vec![stack_of(1, &["ST5-10"])];
        game.players[0].hand = vec!["BT6-065".into()];
        game.players[0].deck = (["ST1-02", "ST1-03", "ST1-04", "ST1-05", "BT6-105", "ST1-06"]
            .map(String::from)
            .to_vec())
        .into_iter()
        .map(Into::into)
        .collect();
        game.players[1].battle = vec![stack_of(2, &["ST1-03"])];
        let mut engine = Engine::new(game, &reg);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            legal_actions(engine.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut result = engine.act(action);
        for _ in 0..8 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match engine.decision().unwrap().kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                other => panic!("unexpected decision {other:?}"),
            };
            assert!(!engine.game().players[0].hand.iter().any(|c| c == "BT6-105"));
            result = engine.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        assert!(engine.committed().players[1].battle.is_empty());
        assert_eq!(engine.committed().players[0].hand, ["ST1-06"]);
        assert_eq!(engine.committed().players[0].trash.len(), 5);
        let events = engine.events();
        let activated = events.iter().position(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some("BT6-105"))).unwrap();
        let rest = events.iter().position(|event| matches!(event,
            ClientEvent::Moved { from: Zone::DeckTop, to: Zone::Trash, cards, .. } if cards.len() == 4)).unwrap();
        assert!(activated < rest);
        assert!(!events.iter().any(|event| matches!(event,
            ClientEvent::Moved { to: Zone::Hand, cards, .. } if cards.iter().flatten().any(|c| c == "BT6-105"))));
    }
}
