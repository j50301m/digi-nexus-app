//! BT3-084 Raremon（レアモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Undead], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Option card among them to your
//!         hand. Trash the remaining cards.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` reveal-add-trash-rest (`common::reveal_add_one_trash_rest`, the A0b
//! the owned reveal batch core): reveal the top 3, add 1 Option card (forced when exactly one,
//! mandatory when any present, skipped when none), trash the rest. The shared helper embeds its own
//! add prompt.

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, |r| r.is_option_card())
}

pub static CARD: CardDef = CardDef {
    number: "BT3-084",
    name: "レアモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::UNDEAD],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Option card among them to your hand. Trash the remaining cards.",
            "【登場時】自分のデッキの上から3枚オープンする。その中のオプションカード1枚を手札に加える。残ったカードは破棄する。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張行動卡加入手牌。廢除其餘卡片。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张选项卡牌加入手牌。剩余的卡牌丢弃。",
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

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: an Option among the top 3 is added to hand; the other 2 revealed cards are trashed.
    #[test]
    fn on_play_adds_option_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &OPT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT3-084".into()];
        // tail = top: revealed top 3 are T-OPT(o0), T-F(o1), T-F(o2).
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // Only one Option is eligible → forced single-card pick.
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPT".to_string()),
            "the Option was added to hand"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-F").count(),
            2,
            "the two non-Option revealed cards were trashed"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "all 3 top cards left the deck"
        );
    }

    // [On Play]: no Option among the top 3 → nothing added, all 3 trashed.
    #[test]
    fn on_play_no_option_trashes_all() {
        let reg = Registry::new(vec![&CARD, &OPT, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT3-084".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no Option to add → no decision"
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash.iter().filter(|x| *x == "T-F").count(), 3);
        assert!(c.players[0].deck.is_empty());
    }
}
