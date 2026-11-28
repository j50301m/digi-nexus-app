//! BT7-043 Gotsumon（ゴツモン） — Green Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Rock], Data.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Play] You may reveal 1 green Digimon card from your hand. If you do, place it on top
//!         of your deck.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_043::GATE;
use crate::decision::prompt::catalog::bt7_043::PICK;

fn green_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Green)
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // The hand's green Digimon cards as (hand index, card).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(green_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&picked) = ctx.pick_from_cards_prompt(opts, 1, 1, &PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some((idx, _)) = cands.get(picked).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // 「オープンできる。そうしたとき…戻す」: the chosen card is shown publicly, then returned.
        Ok(Outcome::Sequence(vec![
            Op::RevealHandCard {
                player: p,
                index: idx,
            },
            Op::ReturnHandToDeckTop {
                player: p,
                index: idx,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-043",
    name: "ゴツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ROCK],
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
            "[On Play] You may reveal 1 green Digimon card from your hand. If you do, place it on top of your deck.",
            "【登場時】自分の手札から、緑のデジモンカード1枚をオープンできる。そうしたとき、そのカードをデッキの上に戻す。",
            "【登場時】從我方手牌中，可以翻開1張綠色數碼寶貝卡。同時，將該卡片放回卡組上面。",
            "【登场时】可以从我方的手牌中，翻开1张绿色数码宝贝卡牌。那样做时，将该卡牌放回到卡组最上方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_D: CardDef = CardDef {
        number: "T-GRND",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_D: CardDef = CardDef {
        number: "T-REDD",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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

    fn game(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-FILL".into()];
        g
    }

    // [On Play] yes → the green Digimon moves from hand to the deck top.
    #[test]
    fn reveals_green_digimon_and_puts_on_deck_top() {
        let reg = Registry::new(vec![&CARD, &GREEN_D, &FILLER]);
        // hand: Gotsumon (played) leaves the hand; GREEN_D remains as the candidate.
        let mut e = Engine::new(game(&["BT7-043", "T-GRND"]), &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision // the yes/no gate
        );
        // pick (sole green → forced popup)
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.last().map(|card| card.number()),
            Some(&"T-GRND".to_string()),
            "green Digimon on deck top"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-GRND"),
            "left the hand"
        );
    }

    // Declining the gate leaves the hand untouched.
    #[test]
    fn declining_leaves_hand_untouched() {
        let reg = Registry::new(vec![&CARD, &GREEN_D, &FILLER]);
        let mut e = Engine::new(game(&["BT7-043", "T-GRND"]), &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GRND"),
            "still in hand"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-FILL".to_string()],
            "deck unchanged"
        );
    }

    // No green Digimon in hand → the whole [On Play] silently skips (no gate, no pause).
    #[test]
    fn no_green_digimon_skips_entirely() {
        let reg = Registry::new(vec![&CARD, &RED_D, &FILLER]);
        let mut e = Engine::new(game(&["BT7-043", "T-REDD"]), &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no candidate ⇒ no prompt"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-REDD"),
            "red Digimon untouched"
        );
    }
}
