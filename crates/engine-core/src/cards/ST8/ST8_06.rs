//! ST8-06 Coredramon（コアドラモン） — Blue Digimon, Lv.4, DP 5000, play cost 6, Champion, [Dragon].
//! Digivolve: cost 2 from a Lv.3 Blue.
//! Effect: [Security] At the end of the battle, play this card without paying its memory cost.
//!         [On Play] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! The `[Security]` box is the O3 mechanism (`Op::PlayThisSecurityCardEndOfBattle`): the
//! revealed Coredramon FIRST fights its §13-1-8-3 Security-Digimon battle (5000 DP, never
//! itself deleted §14-2-3), and only at the end of that battle is it played to the field for
//! free — firing its `[On Play]` ＜Draw 2＞ (template ST7-06). From hand, `[On Play]` simply
//! draws 2.

use crate::cards::prelude::*;

fn play_at_end_of_battle(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

fn on_play_draw_2(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST8-06",
    name: "コアドラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Blue],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Trigger ＜Draw 2＞. (Draw 2 cards from your deck.)",
                "【登場時】≪2ドロー≫（自分のデッキからカードを2枚引く）",
                "【登場時】《2抽》（從我方的卡組中抽取2張卡片）",
                "【登场时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying its memory cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，此卡不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_at_end_of_battle(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_draw_2(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_play_from_hand_draws_2() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].hand = vec!["ST8-06".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 2); // drew 2
        assert_eq!(c.players[0].deck.len(), 1);
    }

    /// O3 discriminator: the Security Digimon FIGHTS first (deleting the ≤5000 checker), THEN
    /// Coredramon is played and its [On Play] ＜Draw 2＞ fires.
    #[test]
    fn security_battle_then_play_then_draw_2() {
        let reg = Registry::new(vec![&CARD, &SMALL, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["T-SM"])); // attacker, 3000 (≤5000)
        g.players[1].security = vec!["ST8-06".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()]; // the [On Play] draw source
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // Attacker (3000) lost the §13-1-8-3 battle to Coredramon (5000) — battle before play.
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        // Coredramon was then played to p1's field (not trashed) …
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST8-06"))
        );
        // … and its [On Play] drew 2 (deck 2 → 0).
        assert_eq!(c.players[1].deck.len(), 0);
        assert_eq!(c.players[1].hand.len(), 2);
        assert_eq!(c.players[1].security.len(), 0); // the security card consumed
    }
}
