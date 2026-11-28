//! BT6-005 Pagumon（パグモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [On Deletion] Reveal the top card of your deck. Add it to your hand if it's a black
//!            Digimon card. Otherwise, place it at the bottom of your deck.
//! Security: (none)

use crate::cards::prelude::*;

fn on_deletion_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing); // empty deck — nothing to reveal
    }
    Ok(Outcome::reveal(
        p,
        1,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let to_hand_offsets = revealed_offsets_where(&reveal, |d| {
                d.is_digimon_card() && d.has_color(Color::Black)
            });
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-005",
    name: "パグモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Reveal the top card of your deck. Add it to your hand if it's a black Digimon card. Otherwise, place it at the bottom of your deck.",
            "【消滅時】自分のデッキの上から1枚オープンする。そのカードが黒のデジモンカードなら手札に加える。残ったカードはデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開1張卡片。若是黑色的數碼寶貝卡則將其加入手牌。其餘卡片放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的1张卡牌。若翻开的卡牌为黑色数码宝贝卡牌时将其加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 black top sitting over Pagumon — when it is deleted, Pagumon's inherited box fires.
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLACK_DIGI: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_DIGI: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue field Digimon for the option user (p1), so the blue KILLER option meets its §4-22
    // colour requirement (without a blue card in play the use would be an illegal no-op, and
    // Pagumon's [On Deletion] would never fire).
    static BLUE_FIELD: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option whose [Main] deletes 1 opponent Digimon (to trigger Pagumon's [On Deletion]).
    fn kill(ctx: &Ctx) -> RunResult {
        let opp = 1 - ctx.controller;
        let iid = ctx
            .game
            .battle(opp)
            .next()
            .map(|i| i.iid())
            .unwrap_or(ctx.game.test_reference(0));
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid,
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| kill(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn adds_black_digimon_top_to_hand_on_deletion() {
        let reg = Registry::new(vec![
            &CARD,
            &TOP,
            &BLACK_DIGI,
            &RED_DIGI,
            &KILLER,
            &BLUE_FIELD,
        ]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn: p1 uses the killer on p0's Digimon (so it is p0's [On Deletion])
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[1].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(20, &["T-BLU"])); // blue → meets the option's §4-22 colour
        // p0's Digimon carries Pagumon underneath; its deck top is a black Digimon.
        g.players[0]
            .battle
            .push(stack_of(10, &["BT6-005", "T-TOP"]));
        g.players[0].deck = vec!["T-RED".into(), "T-BLK".into()]; // top = T-BLK (Vec tail)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BLK".to_string()),
            "black Digimon added to hand"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-RED".to_string()],
            "rest untouched"
        );
    }

    #[test]
    fn non_black_digimon_top_goes_to_deck_bottom() {
        let reg = Registry::new(vec![
            &CARD,
            &TOP,
            &BLACK_DIGI,
            &RED_DIGI,
            &KILLER,
            &BLUE_FIELD,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[1].hand = vec!["T-KILL".into()];
        g.players[1].battle.push(stack_of(20, &["T-BLU"])); // blue → meets the option's §4-22 colour
        g.players[0]
            .battle
            .push(stack_of(10, &["BT6-005", "T-TOP"]));
        // top = T-RED (a red Digimon — not black ⇒ to deck bottom).
        g.players[0].deck = vec!["T-BLK".into(), "T-RED".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RED".to_string()),
            "red top NOT added"
        );
        // T-RED moved to the bottom (index 0); T-BLK is now the only one above it.
        assert_eq!(
            c.players[0].deck,
            vec!["T-RED".to_string(), "T-BLK".to_string()],
            "red top placed at deck bottom",
        );
    }
}
