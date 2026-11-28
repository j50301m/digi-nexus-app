//! EX2-020 Lopmon（ロップモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Data.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect:
//!   [On Play] If you have 3 or fewer security cards and [Shu-Chong Wong] in play,
//!             ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)
//! Inherited: (none)
//! Security: (none)
//! (ja) 【登場時】自分のセキュリティが3枚以下のとき、自分の「李小春」がいるなら、≪リカバリー+1《デッキ》≫。
//!
//! - box0 `[On Play]`: a compound condition — the controller has ≤ 3 security cards AND a
//!   [Shu-Chong Wong] (a Tamer, `controls_field_card` + `name_is`) in play → ＜Recovery +1 (Deck)＞ =
//!   `Op::ToSecurityFromDeck { n: 1 }` (§16-6: top of deck → top of security). No candidate for a
//!   pick; fully conditional, so a failed condition silently does nothing.

use crate::card_query::catalog::ex2_020 as query;
use crate::cards::prelude::*;

fn is_shu_chong_wong(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && d.matches_name(&query::NAME_EXACT_1)
}

fn on_play_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    if !controls_field_card(ctx.game, ctx.registry, p, is_shu_chong_wong) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-020",
    name: "ロップモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::BEAST],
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
            "[On Play] If you have 3 or fewer security cards and [Shu-Chong Wong] in play, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【登場時】自分のセキュリティが3枚以下のとき、自分の「李小春」がいるなら、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
            "【登場時】我方的安全區卡片在3張以下時，若場上存在我方「李小春」，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
            "【登场时】当我方持有的安防卡牌不多于3张时，若我方的场上存在“李小春”，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_recovery(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHU: CardDef = CardDef {
        number: "T-SHU",
        name: "李小春",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play] with ≤3 security AND Shu-Chong Wong in play → the top of deck recovers to security.
    #[test]
    fn on_play_recovers_with_shu_and_few_security() {
        let reg = Registry::new(vec![&CARD, &SHU, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "T-SHU"));
        g.players[0].hand = vec!["EX2-020".into()];
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()]; // 2 ≤ 3
        g.players[0].deck = vec!["T-FILL".into(), "T-SHU".into()]; // top = tail = "T-SHU"
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 3, "security grew by 1");
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-SHU"),
            "top of deck moved to top of security"
        );
    }

    // [On Play] with Shu-Chong Wong but MORE than 3 security → no recovery.
    #[test]
    fn on_play_no_recovery_with_four_security() {
        let reg = Registry::new(vec![&CARD, &SHU, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, "T-SHU"));
        g.players[0].hand = vec!["EX2-020".into()];
        g.players[0].security = vec!["T-FILL".into(); 4]; // > 3
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            4,
            "no recovery over 3 security"
        );
    }

    // [On Play] with ≤3 security but NO Shu-Chong Wong → no recovery.
    #[test]
    fn on_play_no_recovery_without_shu() {
        let reg = Registry::new(vec![&CARD, &SHU, &FILLER]);
        let mut g = base();
        g.players[0].hand = vec!["EX2-020".into()];
        g.players[0].security = vec!["T-FILL".into()]; // 1 ≤ 3
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "no Shu-Chong Wong → no recovery"
        );
    }
}
