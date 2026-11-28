//! EX9-048 Eyesmon: Scatter Mode（アイズモン：スキャッターモード） — Black Digimon, Lv.4, DP 4000, play cost 5, Champion, Dark Dragon,
//!         Virus.
//! Digivolve: Black cost 2 from Lv.3.
//! Effect: [On Play] By trashing 1 card with [Negamon] in its text from your hand, ＜Draw 2＞.
//!         (Rule) You can include up to 50 copies of cards with this card's card number in your deck.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q4803.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_048::TRASH_GATE;
use crate::decision::prompt::catalog::ex9_048::TRASH_PICK;

pub static CARD: CardDef = CardDef {
    number: "EX9-048",
    name: "アイズモン：スキャッターモード",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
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
            "[On Play] By trashing 1 card with [Negamon] in its text from your hand, ＜Draw 2＞.",
            "【登場時】自分の手札から、「ネガーモン」の記述があるカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】從我方手牌中，廢除1張有記載「負面獸」的卡片，並《2抽》。",
            "【登场时】可从我方的手牌中，丢弃1张记述有“负面兽”的卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                |_, d| crate::card_query::catalog::ex9_048::TEXT_NEGAMON.matches(&d),
                &TRASH_GATE,
                &TRASH_PICK,
            )),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    // (Rule) "up to 50 copies of cards with this card's card number in your deck" — §2-3-4-6
    // (the deck-building copy limit BECOMES 50), escaping the §1-4-1-2 default of 4.
    deck_copy_limit: Some(50),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Negamon]-text card (uses EX9-054's number so `has_negamon_in_text` matches it).
    static NEGA: CardDef = CardDef {
        number: "EX9-054",
        name: "レアレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::UNDEAD],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn board(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8; // above the play cost of 5, so paying it doesn't end the turn
        g.next_iid = 30;
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g
    }

    // [On Play]: trash the [Negamon]-text hand card → ＜Draw 2＞.
    #[test]
    fn on_play_trashes_negamon_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &NEGA, &PLAIN]);
        let mut e = Engine::new(board(&["EX9-048", "T-PLAIN", "EX9-054"]), &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX9-054"),
            "the [Negamon]-text card was trashed as the cost"
        );
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 2＞ took two cards");
        assert_eq!(c.players[0].hand.len(), 3, "1 left + 2 drawn");
    }

    // No [Negamon]-text card in hand ⇒ the whole optional effect is skipped (no draw).
    #[test]
    fn no_negamon_card_skips_the_effect() {
        let reg = Registry::new(vec![&CARD, &NEGA, &PLAIN]);
        let mut e = Engine::new(board(&["EX9-048", "T-PLAIN"]), &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 3, "no draw");
        assert_eq!(c.players[0].hand, vec!["T-PLAIN".to_string()]);
        assert!(c.players[0].trash.is_empty());
    }

    // Inherited [All Turns] +1000 DP on the carrier.
    #[test]
    fn inherited_all_turns_dp_1000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-048", "T-HOST"]));
        g.turn = 0;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000 + 1000);
        g.turn = 1; // [All Turns] → still applies on the opponent's turn
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000 + 1000);
    }
}
