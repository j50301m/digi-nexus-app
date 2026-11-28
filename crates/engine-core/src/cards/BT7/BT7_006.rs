//! BT7-006 Kokomon（チョコモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking] You may reveal the top 3 cards of your deck. Trash 1 Tamer card among
//!            them. Place the remaining cards at the bottom of your deck in any order.
//! Security: (none)
//!
//! References: Q1506.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_006::REVEAL_GATE;
use crate::decision::prompt::catalog::bt7_006::TRASH_PICK;

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing); // empty deck — nothing to reveal
    }
    // "You may reveal" — a labeled yes/no gate first (Q1506).
    ctx.activate_selection(&REVEAL_GATE, |_ctx| {
        Ok(Outcome::reveal(
            p,
            3,
            RevealRemainder::DeckBottom,
            move |ctx, batch| {
                let reveal = ctx.revealed(&batch);
                // Revealed Tamer offsets (offset 0 = deck top = last `Vec` element; o < look <= len ⇒ safe).
                // If a Tamer is revealed you MUST trash exactly 1 (forced when only one). No Tamer ⇒ trash
                // nothing; all 3 go to the deck bottom.
                let trash_offsets = pick_cards_from_revealed_where(
                    ctx,
                    &reveal,
                    |d| d.card_type() == CardType::Tamer,
                    1,
                    1,
                    &TRASH_PICK,
                )?;
                Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Trash(trash_offsets)],
                    rest: RevealRemainder::DeckBottom,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-006",
    name: "チョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may reveal the top 3 cards of your deck. Trash 1 Tamer card among them. Place the remaining cards at the bottom of your deck in any order.",
            "【アタック時】自分のデッキの上から3枚オープンできる。その中のテイマーカード1枚を破棄する。残ったカードは好きな順番でデッキの下に戻す。",
            "【攻擊時】可以從我方卡組最上面翻開3張卡片。廢除其中1張馴獸師卡。其餘卡片依任意順序放回卡組下面。",
            "【攻击时】可以翻开我方卡组最上方的3张卡牌。丢弃其中的1张驯兽师卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static D1: CardDef = CardDef {
        number: "T-D1",
        name: "Donemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static D2: CardDef = CardDef {
        number: "T-D2",
        name: "Dtwomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-006", "T-ATK"], false));
        g.players[0].deck = deck.iter().map(|c| c.to_string()).map(Into::into).collect();
        g
    }

    // Q1506: a Tamer is among the revealed top 3 ⇒ the player MUST trash it; the rest go to bottom.
    #[test]
    fn reveals_and_trashes_a_tamer() {
        let reg = Registry::new(vec![&CARD, &ATK, &TAMER, &D1, &D2]);
        // Deck bottom→top: [D2, D1, TAMER]; revealed top 3 = TAMER(off0), D1(off1), D2(off2).
        let g = base_game(&["T-D2", "T-D1", "T-TMR"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // reveal
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only Tamer
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TMR"),
            "the revealed Tamer was trashed"
        );
        // The other 2 revealed (D1, D2) went to the deck bottom; deck now holds exactly those 2.
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "TAMER trashed, the 2 non-Tamers bottomed"
        );
        assert!(!c.players[0].deck.iter().any(|x| x == "T-TMR"));
    }

    // Declining the optional reveal does nothing (deck untouched).
    #[test]
    fn declining_reveal_is_noop() {
        let reg = Registry::new(vec![&CARD, &ATK, &TAMER, &D1, &D2]);
        let mut g = base_game(&["T-D2", "T-D1", "T-TMR"]);
        g.ensure_card_ids();
        let deck_before = g.players[0].deck.clone();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline reveal
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].deck,
            deck_before,
            "deck untouched on decline"
        );
        assert!(e.committed().players[0].trash.is_empty());
    }

    // No Tamer among the revealed 3: reveal happens, nothing trashed, all 3 to the deck bottom.
    #[test]
    fn reveal_with_no_tamer_bottoms_all() {
        let reg = Registry::new(vec![&CARD, &ATK, &TAMER, &D1, &D2]);
        // Deck top 3 are all Digimon (no Tamer).
        let g = base_game(&["T-D2", "T-D1", "T-D2"]);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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
                DecisionKind::ChooseCards { .. } => panic!("no Tamer ⇒ no trash pick"),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "all 3 revealed went to the bottom"
        );
    }
}
