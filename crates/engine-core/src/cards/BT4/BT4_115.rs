//! BT4-115 Lucemon（ルーチェモン） — Yellow Digimon, Lv.3 (Rookie), DP 10000, play cost 13.
//! Digivolve: (none — a Lv.3 played from hand).
//! Form: Rookie · Attribute: Vaccine · Type: Angel.
//! Effect: While you have 10 or more cards in your trash, when playing this card from your hand,
//!         reduce its play cost by 8.
//!         [On Play] ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security
//!         stack.)
//!         [All Turns] This Digimon can only digivolve into Digimon with [Lucemon] in their names.
//! Inherited: (none)
//! Security: (none)
//!
//! - `play_cost_mods` (§7-1-3): while the controller has ≥10 cards in their trash, subtract 8 from
//!   this card's play cost when played from hand (13 → 5). A board-conditional reduction read on the
//!   in-hand card (no field instance; `PersistentCtx` asks about the controller's board).
//! - effect[0] `[On Play]` (`When::OnPlay`): ＜Recovery +1 (Deck)＞ → `Op::ToSecurityFromDeck { n: 1 }`.
//! - `digivolve_into` (M10, `[All Turns]`): a SOURCE-side restriction — Lucemon may only digivolve
//!   INTO a Digimon with [Lucemon] in its name. Consumed in `Sim::digivolve_costs` (so
//!   `can_digivolve` / `legal_actions` / the actual digivolve all agree): a candidate hand card whose
//!   name lacks "Lucemon" contributes NO lines while Lucemon is the source's top.

use crate::card_query::catalog::bt4_115 as query;
use crate::cards::prelude::*;

fn into_lucemon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT4-115",
    name: "ルーチェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(13),
    traits: &[crate::TypeTrait::ANGEL],
    play_cost_mods: &[PlayCostMod {
        reduction: |pctx| {
            let trash = pctx.game.trash_len(pctx.controller);
            if trash >= 10 { 8 } else { 0 }
        },
    }],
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
            "[On Play] ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【登場時】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
            "【登場時】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）",
            "【登场时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    digivolve_into: Some(DigivolveIntoRestriction {
        turn: TurnScope::Always,
        accept: into_lucemon,
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 with [Lucemon] in its name (a legal digivolve target).
    static LUCE_NEXT: CardDef = CardDef {
        number: "T-LUCEX",
        name: "ルーチェモン Falldown Mode",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 NOT named Lucemon that would otherwise be a legal digivolve target.
    static NOT_LUCE: CardDef = CardDef {
        number: "T-NOTL",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // M10: Lucemon may digivolve INTO a [Lucemon]-named card, but NOT a non-Lucemon one.
    #[test]
    fn only_digivolves_into_lucemon() {
        let reg = Registry::new(vec![&CARD, &LUCE_NEXT, &NOT_LUCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT4-115"));
        g.players[0].hand = vec!["T-NOTL".into(), "T-LUCEX".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            !sim.can_digivolve(0, 0, 1),
            "Lucemon can't digivolve into a non-[Lucemon] card"
        );
        assert!(
            sim.can_digivolve(0, 1, 1),
            "Lucemon CAN digivolve into a [Lucemon]-named card"
        );
    }

    // play_cost_mods: with ≥10 trash the play cost drops 13 → 5; below 10 it stays 13.
    #[test]
    fn trash_reduces_play_cost() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 13;
        g.players[0].hand = vec!["BT4-115".into()];
        g.players[0].trash = (0..10)
            .map(|_| "T-JUNK".to_string())
            .map(Into::into)
            .collect();
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        // Play Lucemon from hand: cost 13 - 8 = 5 (≥10 trash). [On Play] recovery needs a deck card.
        // Memory 13 → 13 - 5 = 8.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before - 5,
            "play cost reduced by 8 (13 → 5) with ≥10 trash"
        );
    }

    // Below 10 trash → full play cost 13.
    #[test]
    fn no_reduction_below_ten_trash() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 13;
        g.players[0].hand = vec!["BT4-115".into()];
        g.players[0].trash = (0..9)
            .map(|_| "T-JUNK".to_string())
            .map(Into::into)
            .collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            0,
            "full cost 13 paid (13 - 13 = 0) with <10 trash"
        );
    }

    // [On Play] ＜Recovery +1 (Deck)＞ places the deck top onto the security stack.
    #[test]
    fn on_play_recovery_adds_security() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 13;
        g.players[0].hand = vec!["BT4-115".into()];
        g.players[0].deck = vec!["T-JUNK".into()]; // one card to recover
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            before_sec + 1,
            "[On Play] Recovery +1 added a security card"
        );
    }
}
