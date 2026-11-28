//! EX6-019 Angemon（エンジェモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Champion / Vaccine / [Angel].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Effect]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing the top card of your
//!     security stack, prevent that deletion.)
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If this Digimon has the [Angel], [Archangel] or [Three Great
//!     Angels] trait, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: §16.

use crate::cards::prelude::*;

/// Inherited `[When Attacking][OPT]`: while buried, if the carrier's top has [Angel]/[Archangel]/
/// [Three Great Angels], draw 1.
fn inherited_on_attacking_draw(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if top_card_def(ctx.game, ctx.registry, me).is_none_or(|d| {
        !(crate::card_query::catalog::ex6_019::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex6_019::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex6_019::TRAIT_EXACT_3.matches(&d))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-019",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANGEL],
    properties: &[Property::Barrier],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If this Digimon has the [Angel], [Archangel] or [Three Great Angels] trait,＜Draw1＞.",
            "【アタック時】[ターンに1回]このデジモンが特徴に「天使型」/「大天使型」/「三大天使」を持つなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝擁有「天使型」/「大天使型」/「三大天使」特徵，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝拥有“天使型”/“大天使型”/“三大天使”特征，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_attacking_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL_HOST: CardDef = CardDef {
        number: "T-ANGEL",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // Printed ＜Barrier＞ is present on the top card.
    #[test]
    fn has_barrier_property() {
        assert!(CARD.properties.contains(&Property::Barrier));
    }

    // Inherited [When Attacking][OPT]: buried under an [Archangel] host that attacks → draw 1.
    #[test]
    fn inherited_draws_under_angel_family_host() {
        let reg = Registry::new(vec![&CARD, &ANGEL_HOST, &FILL]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["EX6-019", "T-ANGEL"])); // Angemon buried
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 1,
            "Angel-family host → drew 1"
        );
    }

    // Inherited: a non-Angel host attacking → no draw.
    #[test]
    fn inherited_no_draw_under_plain_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &FILL]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["EX6-019", "T-PLAIN"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "non-Angel host → no draw"
        );
    }
}
