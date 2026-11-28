//! EX10-005 Pagumon（パグモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Lesser].
//! Number: EX10-005 · Name: Pagumon · Card Type: Digi-Egg · Colour: Purple · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Lesser].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your opponent's deck is trashed from, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: Q5011.

use crate::cards::prelude::*;

/// inherited `[Your Turn][OPT]`: when the OPPONENT's deck is trashed from, ＜Draw 1＞.
fn on_opponent_deck_trashed(ctx: &Ctx) -> RunResult {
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
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-005",
    name: "パグモン",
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
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When your opponent's deck is trashed from, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]相手のデッキが破棄されたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］對方卡組被廢除時，《1抽》。",
            "【我方的回合】[每回合1次]当对方卡组中的卡牌被丢弃时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::OpponentDeckTrashed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_opponent_deck_trashed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The host Pagumon sits under (its inherited box lives while buried).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    static DRAWCARD: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawcardmon",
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

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-005");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "レッサー型"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.effects[0].when, When::OpponentDeckTrashed));
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
    }

    // [Your Turn] inherited: the opponent's deck is milled → the host carrying Pagumon draws 1.
    #[test]
    fn opponent_deck_mill_draws() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP_MILL, &DRAWCARD]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        // Pagumon buried under a host → its inherited box observes the opponent-deck-mill.
        g.players[0].battle.push(inst(1, &["EX10-005", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-OMILL"])); // the mill source
        g.players[0].deck = vec!["T-DRAW".into()]; // a card to draw
        g.players[1].deck = vec!["W".into(), "X".into()]; // opponent's deck to mill
        let hand_before = g.players[0].hand.len();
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
            c.players[0].hand.len(),
            hand_before + 1,
            "the host drew 1 off the opponent-deck mill"
        );
    }

    // [Your Turn] gate: on the OPPONENT's turn the inherited box stays dormant (direct-body proof,
    // revert-sensitive to the turn gate).
    #[test]
    fn no_draw_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (controller = 0)
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-005", "T-HOST"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-005".into()),
            0,
            crate::LiveEvent::DeckTrashed {
                player: 1,
                by: None,
            }, // opponent's deck trashed
            When::OpponentDeckTrashed,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                on_opponent_deck_trashed(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no draw on the opponent's turn"
        );
    }

    // Own-deck mill does not fire ("your OPPONENT's deck" only) — direct-body proof.
    #[test]
    fn own_deck_mill_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-005", "T-HOST"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-005".into()),
            0,
            crate::LiveEvent::DeckTrashed {
                player: 0,
                by: None,
            }, // OWN deck trashed
            When::OpponentDeckTrashed,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                on_opponent_deck_trashed(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "your own deck being trashed is not 'your opponent's deck' → no draw"
        );
    }
}
