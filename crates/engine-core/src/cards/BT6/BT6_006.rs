//! BT6-006 Tsunomon（ツノモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you trash a card in your hand using one of your
//!            effects, trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! References: Q1401, §15-5-2, §4-16-2.

use crate::cards::prelude::*;

fn on_hand_trashed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::HandTrashedByEffect { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player != ctx.controller {
        return Ok(Outcome::Nothing); // "YOU trash a card in YOUR hand"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-006",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you trash a card in your hand using one of your effects, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに1回］自分の効果で自分の手札を破棄したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］因我方的效果而廢除我方的手牌時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当因我方的效果丢弃我方的手牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::HandTrashedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_hand_trashed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 purple top sitting over Tsunomon (the inherited box is live). Its [Main] effect trashes
    // 1 card from its controller's hand — the §4-16-2 hand-trash that fires Tsunomon's draw.
    fn trash_one_hand(ctx: &Ctx) -> RunResult {
        // Trash hand index 0 (the test seeds a card there besides the draw).
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashFromHand {
                player: ctx.controller,
                indices: vec![0],
            },
        ]))
    }
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_one_hand(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_you_trash_a_hand_card_by_effect_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-006", "T-TOP"]));
        g.players[0].hand = vec!["T-TOP".into()]; // the card to be trashed
        g.players[0].deck = vec!["T-TOP".into(), "T-TOP".into()]; // ＜Draw 1＞ source
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        // Trashed 1 from hand, then drew 1 — hand size back to 1, trash gained the card, deck -1.
        assert_eq!(c.players[0].trash.len(), 1, "the hand card was trashed");
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 after trashing");
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the Draw consumed 1 from the deck"
        );
    }
}
