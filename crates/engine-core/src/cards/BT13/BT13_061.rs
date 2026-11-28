//! BT13-061 Gotsumon（ゴツモン） — Black Digimon / Lv.3 / DP 1000 / play 3 / digivolve Black Lv.2 cost 0.
//! Traits: Rock · Form Rookie · Attribute Data.
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.) [On Deletion] If it's your opponent's turn, reveal the top 3
//!   cards of your deck. Add 1 black card among them to the hand. Place the rest at the bottom of the
//!   deck in any order.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - `[On Deletion]` on the OPPONENT'S turn: reveal top 3, add 1 black card (mandatory when a black
//!   card is revealed — no "you may"), rest to deck bottom (the owned reveal batch, single-group pick).

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_061::GROUP_BLACK_CARD;

use crate::decision::prompt::catalog::bt13_061::ADD_BLACK_PROMPT;

/// `[On Deletion]` on the opponent's turn: reveal top 3, add 1 black, rest → deck bottom.
fn on_deletion(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your OPPONENT's turn" only
    }
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let black_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, |d| d.has_color(Color::Black));
            // Mandatory add when a black card is present (no "you may"); otherwise the whole reveal still
            // places the cards at the bottom.
            let to_hand_offsets = if black_offsets.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_BLACK_CARD.clone()),
                        eligible: black_offsets,
                        min: 1,
                        max: 1,
                    }],
                    &ADD_BLACK_PROMPT,
                )?
            };
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-061",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ROCK],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If it's your opponent's turn, reveal the top 3 cards of your deck. Add 1 black card among them to the hand. Place the rest at the bottom of the deck in any order.",
            "【消滅時】相手のターンなら、自分のデッキの上から3枚オープンする。その中の黒のカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【消滅時】若是對方回合，從我方卡組最上面翻開3張卡片。將其中1張黑色卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【消灭时】若在对方的回合中，则翻开我方卡组最上方的3张卡牌。将其中的1张黑色卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An OPPONENT [Main] deleter (deletes p0's iid 1 on p1's turn).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT13-061"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [On Deletion] on the opponent's turn: add 1 black card, rest to deck bottom.
    #[test]
    fn on_deletion_adds_black_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &BLACK, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-061"])); // dying Gotsumon (controller p0)
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        // tail = top: BLACK (o0), FILLER (o1), FILLER (o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-BLK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BLK".to_string()),
            "black card added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "rest to deck bottom"
        );
    }

    // On YOUR turn → no reveal.
    #[test]
    fn on_deletion_inactive_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &BLACK, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-061"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].deck = vec!["T-BLK".into(), "T-BLK".into(), "T-BLK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].deck.len(),
            3,
            "deck untouched on your turn"
        );
        assert!(e.committed().players[0].hand.is_empty());
    }
}
