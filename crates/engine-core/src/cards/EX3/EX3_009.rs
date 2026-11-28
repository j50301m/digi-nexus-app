//! EX3-009 Volcdramon（ヴォルクドラモン） — Digimon / Red / Lv.5 / DP 7000 / play 6 / Ultimate / Data / [Dragon].
//! Digivolve: Red Lv.4: Cost 3.
//! [Effect] (none)
//! [Inherited]
//!   [When Attacking][Once Per Turn] If this Digimon has [Dragon], [saur], or [Ceratopsian] in one of
//!     its traits, ＜Draw 1＞. (Draw 1 card from your deck.)
//! [Security] (none)
//! Q&A: Q3376 — "[Dragon], [saur] or [Ceratopsian] in one of its traits" INCLUDES [Dragonkin] (a
//!   substring test, same as EX3-003 Q3370 / EX3-006 Q3371).
//!
//! - inherited `[When Attacking][Once Per Turn]`: the identical box printed on EX3-006 Flarerizamon —
//!   owned once in `card_ex3_006::inherited_trait_gated_draw`, reused here (the BT24-009/042 "owned
//!   there, reused here" pattern).

use crate::card_query::catalog::ex3_009 as query;
use crate::cards::card_ex3_006::inherited_trait_gated_draw;
use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX3-009",
    name: "ヴォルクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has [Dragon], [saur], or [Ceratopsian] in one of its traits, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】［ターンに1回］このデジモンが特徴に「竜」を含むとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］此數碼寶貝含有「龍」特徵時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当此数码宝贝的特征中包含“龙”时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_trait_gated_draw(ctx, &query::DRAGON),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dragon] host (the inherited gate passes).
    static DRAGON_HOST: CardDef = CardDef {
        number: "T-DH",
        name: "Dragonhost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DRAGON],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The shared inherited [When Attacking] draws 1 when the carrier's host has a dragon trait.
    #[test]
    fn inherited_draws_when_host_has_dragon_trait() {
        let reg = Registry::new(vec![&CARD, &DRAGON_HOST, &SEC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-009", "T-DH"]));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].deck.len(),
            1,
            "＜Draw 1＞ from the dragon host"
        );
    }

    // As the ACTIVE top, Volcdramon (a [Dragon] Digimon) does NOT fire its own inherited box (an
    // inherited effect is only live while the card is a digivolution card).
    #[test]
    fn inherited_inactive_as_top() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-009"]));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].deck.len(),
            2,
            "inherited box inactive as the active top"
        );
    }
}
