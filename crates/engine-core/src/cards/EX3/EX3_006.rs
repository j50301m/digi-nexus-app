//! EX3-006 Flarerizamon（フレアリザモン） — Digimon / Red / Lv.4 / DP 5000 / play 4 / Champion / Data / [Fire Dragon].
//! Digivolve: Red Lv.3: Cost 2.
//! [Effect] (none)
//! [Inherited]
//!   [When Attacking][Once Per Turn] If this Digimon has [Dragon], [saur], or [Ceratopsian] in one of
//!     its traits, ＜Draw 1＞. (Draw 1 card from your deck.)
//! [Security] (none)
//!
//! References: Q3370, Q3371.

use crate::card_query::catalog::ex3_006 as query;
use crate::cards::prelude::*;

/// Inherited `[When Attacking][Once Per Turn]`: if the carrier's top has a [Dragon]/[saur]/
/// [Ceratopsian] trait, ＜Draw 1＞. Shared by EX3-006 and EX3-009.
pub fn inherited_trait_gated_draw(ctx: &Ctx, query: &crate::TraitRef) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| d.is_digimon() && d.matches_trait(query))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-006",
    name: "フレアリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FIRE_DRAGON],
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
            run: |ctx| {
                inherited_trait_gated_draw(ctx, &query::TRAIT_CONTAINS_DRAGON_SAUR_CERATOPSIAN)
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Fire Dragon] host (contains "Dragon" → the inherited trait gate passes).
    static DRAGON_HOST: CardDef = CardDef {
        number: "T-DH",
        name: "Dragonhost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::FIRE_DRAGON],
        ..CardDef::EMPTY
    };
    // A non-dragon host (the gate fails).
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PH",
        name: "Plainhost",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::BEAST],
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

    // Inherited [When Attacking]: a [Fire Dragon] host attacking draws 1 (Flarerizamon buried).
    #[test]
    fn inherited_draws_when_host_has_dragon_trait() {
        let reg = Registry::new(vec![&CARD, &DRAGON_HOST, &SEC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-006", "T-DH"]));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec!["T-SEC".into()];
        let before = 2;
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
            before - 1,
            "＜Draw 1＞ from the dragon host"
        );
    }

    // Inherited negative: a non-dragon host attacking draws nothing.
    #[test]
    fn inherited_no_draw_without_dragon_trait() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &SEC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-006", "T-PH"]));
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
            "no dragon trait → no draw"
        );
    }
}
