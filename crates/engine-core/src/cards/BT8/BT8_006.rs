//! BT8-006 DemiMeramon（プチメラモン） — Purple Digi-Egg, Lv.2, In-Training, [Flame].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When a card is trashed from your deck, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//!
//! References: Q1696, Q1697.

use crate::cards::prelude::*;

fn on_deck_trash(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When a card is trashed from YOUR deck" — scope to the controller's own deck.
    let Event::DeckTrashed { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-006",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When a card is trashed from your deck, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】[ターンに1回]自分のデッキが破棄されたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方卡組被廢除時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方的卡组被丢弃时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTrashedFromDeck,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_deck_trash(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST_TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // An actor whose [Main] trashes 1 card from the controller's deck (a self-mill).
    fn mill_one(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static MILLER: CardDef = CardDef {
        number: "T-MILLER",
        name: "Millermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1696: your own effect mills 1 from your deck ⇒ DemiMeramon's inherited box draws 1.
    #[test]
    fn draws_on_your_own_deck_trash() {
        let reg = Registry::new(vec![&CARD, &HOST_TOP, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // iid 10: HOST_TOP over DemiMeramon (the inherited box rides here).
        g.players[0]
            .battle
            .push(stack_of(10, &["BT8-006", "T-TOP"]));
        g.players[0].battle.push(stack_of(20, &["T-MILLER"]));
        // Deck: 1 milled (top) + 1 drawn = need ≥2 to observe a net hand change.
        g.players[0].deck = vec!["T-TOP".into(), "T-TOP".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TOP"),
            "one card milled to trash"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "DemiMeramon drew exactly 1 (Q1696)"
        );
    }

    // [Your Turn] gate: a deck-trash on the OPPONENT's turn does not draw. Player 0 owns the host,
    // but it is player 1's turn and player 1's effect mills player 1's own deck — player 0's box
    // does not react (wrong deck AND not player 0's turn).
    #[test]
    fn no_draw_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST_TOP, &MILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (player 1's) turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(10, &["BT8-006", "T-TOP"])); // player 0's host
        g.players[1].battle.push(stack_of(20, &["T-MILLER"])); // player 1's miller
        g.players[1].deck = vec!["T-TOP".into(), "T-TOP".into()];
        let p0_hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            p0_hand_before,
            "[Your Turn] gate: player 0 does not draw on player 1's turn"
        );
    }
}
