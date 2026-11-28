//! BT14-077 SkullSatamon（スカルサタモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Undead].
//!   digivolve Purple 3 from Lv.4.
//! [Effect] [On Play][When Digivolving] Trash the top 2 cards of both players' decks.
//!   [Your Turn][Once Per Turn] When a card in your opponent's deck is trashed, gain 1 memory.
//! [Inherited] (none)
//! [Security] (none)

use crate::cards::prelude::*;

fn mill_both_decks(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck { player: p, n: 2 },
        Op::TrashTopDeck { player: opp, n: 2 },
    ]))
}

/// "[Your Turn] when a card in your OPPONENT's deck is trashed" → +1 memory.
fn opponent_deck_trash_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::DeckTrashed { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "your OPPONENT's deck" — the trashed deck belongs to the controller's opponent.
    if player == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-077",
    name: "スカルサタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Trash the top 2 cards of both players' decks.",
                "【登場時】【進化時】お互いのデッキの上から2枚破棄する。",
                "【登場時】【進化時】從雙方卡組最上面廢除2張卡片。",
                "【登场时】【进化时】丢弃双方卡组最上方的2张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card in your opponent's deck is trashed, gain 1 memory.",
                "【自分のターン】［ターンに1回］相手のデッキが破棄されたとき、メモリー+1。",
                "【我方回合】［每回合1次］對方卡組被廢除時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方卡组中的卡牌被丢弃时，内存值+1。",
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
                run: |ctx| mill_both_decks(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_both_decks(ctx),
            },
        ),
        Effect::new(
            When::OpponentDeckTrashed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_deck_trash_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: mill the top 2 of BOTH decks.
    #[test]
    fn on_play_mills_both_decks() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // High enough that paying the 7-cost play keeps memory on p0's side (no turn flip → the
        // opponent does NOT draw, so the opp deck mill stays isolated for the assertions).
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT14-077".into()];
        g.players[0].deck = vec!["A".into(), "B".into(), "C".into(), "D".into()];
        g.players[1].deck = vec!["W".into(), "X".into(), "Y".into(), "Z".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "own deck milled by 2");
        assert_eq!(c.players[1].deck.len(), 2, "opponent's deck milled by 2");
        assert_eq!(c.players[0].trash.len(), 2, "own milled cards in trash");
        assert_eq!(
            c.players[1].trash.len(),
            2,
            "opponent milled cards in trash"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon77",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same mill-both effect, fired via digivolving into SkullSatamon.
    #[test]
    fn when_digivolving_mills_both_decks() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT14-077".into()];
        // §8-1-3 draw eats the tail; keep the mill deck separate & padded.
        g.players[0].deck = vec!["A".into(), "B".into(), "C".into(), "D".into()];
        g.players[1].deck = vec!["W".into(), "X".into(), "Y".into(), "Z".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "own deck milled by 2 (+1 drawn)"
        );
        assert_eq!(c.players[1].deck.len(), 2, "opponent's deck milled by 2");
        assert_eq!(
            c.players[1].trash.len(),
            2,
            "opponent milled cards in trash"
        );
    }

    // G4: [Your Turn] reactor — when the OPPONENT's deck is trashed, SkullSatamon gains 1 memory.
    // A separate [Main] effect mills ONLY the opponent's deck so the gain is isolated from the mill.
    #[test]
    fn opponent_deck_mill_gains_memory() {
        // A [Main] Digimon that mills the top 1 of the OPPONENT's deck only.
        static OPP_MILL: CardDef = CardDef {
            number: "T-OMILL",
            name: "OppMillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopDeck {
                                player: 1 - ctx.controller,
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_MILL]);
        let mut g = Game::new();
        g.turn = 0; // controller's turn ([Your Turn])
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-077"])); // SkullSatamon (the reactor)
        g.players[0].battle.push(inst(2, &["T-OMILL"])); // the mill source
        g.players[1].deck = vec!["W".into(), "X".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[1].deck.len(), 1, "opponent's deck milled by 1");
        assert_eq!(
            c.memory, 6,
            "G4: SkullSatamon's [Your Turn] opponent-deck-trash reactor gained 1"
        );
    }

    // G4: on the OPPONENT's turn the [Your Turn] reactor stays dormant.
    #[test]
    fn opponent_turn_no_gain() {
        static OPP_MILL: CardDef = CardDef {
            number: "T-OMILL2",
            name: "OppMill2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopDeck {
                                player: ctx.controller, // player 1 (turn player) mills their OWN deck
                                n: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_MILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn → SkullSatamon's [Your Turn] reactor must NOT fire
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-077"])); // SkullSatamon (player 0)
        g.players[1].battle.push(inst(2, &["T-OMILL2"])); // the mill source (player 1, the turn player)
        g.players[1].deck = vec!["W".into(), "X".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // The deck owner (player 1) is the TURN player here, and SkullSatamon (player 0) is its
        // opponent — but it's the opponent's turn, so the [Your Turn] gate keeps it dormant.
        assert_eq!(
            c.memory, 5,
            "[Your Turn] gate: no gain on the opponent's turn"
        );
    }
}
