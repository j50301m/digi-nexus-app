//! EX4-015 Gaomon（ガオモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Beast].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Both players draw the top card of their decks.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When an effect adds cards to your opponent's hand, gain 1 memory.
//! [Security] (none)

use crate::cards::prelude::*;

fn on_play_both_draw(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    Ok(Outcome::Sequence(vec![
        Op::Draw { player: me, n: 1 },
        Op::Draw { player: opp, n: 1 },
    ]))
}

/// inherited `[Your Turn][Once Per Turn]` `When::OpponentCardAddedToHand`: an effect grew the
/// opponent's hand on your turn → gain 1 memory.
fn inherited_opp_hand_grew(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player == ctx.controller {
        return Ok(Outcome::Nothing); // "your OPPONENT's hand"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-015",
    name: "ガオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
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
                "[On Play] Both players draw the top card of their decks.",
                "【登場時】お互いは、デッキの上からカードを1枚引く。",
                "【登場時】雙方從卡組最上面抽1張卡片。",
                "【登场时】双方各从卡组上方抽取1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect adds cards to your opponent's hand, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手の手札が効果で増えたとき、メモリー+1。",
                "【我方回合】［每回合1次］對方的手牌因效果增加時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的手牌因效果而增加时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_both_draw(ctx),
            },
        ),
        Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_hand_grew(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DECKCARD: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // A Lv.4 body to wear the buried Gaomon, and a Tamer whose [Main] makes the OPPONENT draw — the
    // only kind of hand growth the inherited box answers (an EFFECT add, not the rule draw).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GIVER: CardDef = CardDef {
        number: "T-GIVER",
        name: "Givermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [Your Turn][OPT] (effect index 1): an effect growing the opponent's hand on your
    // turn gains you 1 memory.
    #[test]
    fn inherited_opponent_hand_growth_gains_memory() {
        let reg = Registry::new(vec![&CARD, &DECKCARD, &TOP, &GIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-015", "T-TOP"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-GIVER"]));
        g.players[1].deck = vec!["T-DECK".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "the opponent's hand grew by effect"
        );
        assert_eq!(c.memory, 6, "…so the inherited box gained 1 memory");
    }

    #[test]
    fn on_play_both_players_draw() {
        let reg = Registry::new(vec![&CARD, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].hand = vec!["EX4-015".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        g.players[1].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let p1_hand_before = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // p0 started with only Gaomon: play it (hand → 0), then the [On Play] draws 1 (hand → 1).
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "p0 drew 1 after playing its only hand card"
        );
        assert_eq!(c.players[1].hand.len(), p1_hand_before + 1, "p1 drew 1");
    }
}
