//! BT6-035 Baluchimon（バルキモン） — Yellow Digimon, Lv.4, DP 5000, play cost 4, Champion, [Holy Beast], Data.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Play] If you have 3 or fewer security cards, trigger ＜Draw 2＞. (Draw 2 cards from
//!         your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Play]` (`When::OnPlay`): a conditional ＜Draw 2＞ — gated on the controller having ≤ 3
//! security cards (`Op::Draw { n: 2 }`); no decision (a flat trigger).

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let sec = ctx.game.security_len(p);
    if sec > 3 {
        return Ok(Outcome::Nothing); // "If you have 3 or fewer security cards"
    }
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-035",
    name: "バルキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
            "[On Play] If you have 3 or fewer security cards, trigger ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分のセキュリティが3枚以下のとき、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】我方安全區有3張卡片以下時，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】当我方持有的安防卡牌不多于3张时，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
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

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play] with 3 security → draws 2.
    #[test]
    fn on_play_draws_two_at_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT6-035".into()];
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "drew 2 (hand had only Baluchimon, now played)"
        );
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // [On Play] with 4 security → no draw.
    #[test]
    fn on_play_no_draw_above_three_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT6-035".into()];
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].deck.len(),
            5,
            "no draw above 3 security"
        );
    }
}
