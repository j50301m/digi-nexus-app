//! BT6-022 Strabimon（ストラビモン） — Blue Digimon, Lv.3, DP 3000, play cost 4, Hybrid, [Beastkin], Variable.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Hybrid] or [Ten Warriors] in its
//!            form or type, gain 1 memory.
//! Security: (none)

use crate::card_query::catalog::bt6_022 as query;
use crate::cards::prelude::*;

/// "[Hybrid] in its form or [Ten Warriors] in its type" — the same gate as BT6-010.
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    d.matches_trait(&query::TRAIT_EXACT_1)
        || crate::card_query::catalog::bt6_022::TRAIT_EXACT_2.matches(&d)
}

fn when_attacking_gain(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if top_card_def(ctx.game, ctx.registry, me).is_some_and(|d| hybrid_or_ten_warriors(&d)) {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT6-022",
    name: "ストラビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    // Printed attribute is "Variable"; engine has no such variant and no card filters by it,
    // so it defaults to Attribute::Absent (matches the BT4 Hybrid precedent, e.g. BT6-049/050).
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEASTKIN],
    attribute: Attribute::Variable,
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
            "[When Attacking][Once Per Turn] If this Digimon has [Hybrid] or [Ten Warriors] in its form or type, gain 1 memory.",
            "【アタック時】［ターンに1回］このデジモンが特徴に「ハイブリッド体」か「十闘士」を持つとき、メモリーを+1する。",
            "【攻擊時】［每回合1次］此數碼寶貝擁有「混合體」或「十闘士」特徵時，記憶體+1。",
            "【攻击时】[每回合1次]当此数码宝贝拥有“混合体”或“十斗士”特征时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_gain(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_TOP: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Champion,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn memory_p0(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }

    #[test]
    fn gains_memory_with_hybrid_top() {
        let reg = Registry::new(vec![&CARD, &HYBRID_TOP, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-022", "T-HYB"], false));
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let before = memory_p0(&g);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(
            memory_p0(e.committed()),
            before + 1,
            "+1 memory with Hybrid top"
        );
    }

    #[test]
    fn no_gain_with_plain_top() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-022", "T-PLN"], false));
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let before = memory_p0(&g);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(
            memory_p0(e.committed()),
            before,
            "no gain with a non-Hybrid plain top"
        );
    }
}
