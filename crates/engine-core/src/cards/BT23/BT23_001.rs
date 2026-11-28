//! BT23-001 Flickmon（フリックモン） — Digi-Egg / Blue / Lv.2 / Appmon / Game attr / [Flick].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has the [Appmon] trait, ＜Draw 1＞.
//! Security: (none)
//!
//! References: §2-3-2.

use crate::cards::prelude::*;

/// Inherited `[When Attacking][OPT]`: if the carrier's top card has the [Appmon] trait, ＜Draw 1＞.
fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    let Event::Attacking { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt23_001::TRAIT_EXACT_1.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-001",
    name: "フリックモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLICK],
    attribute: Attribute::Game,
    form: Form::Appmon,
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
            "[When Attacking] [Once Per Turn] If this Digimon has the [Appmon] trait, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]このデジモンが特徴に「アプモン」を持つなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝擁有「APP獸」特徵，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝拥有“应用兽”特征，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Appmon]-trait carrier top → the gate is met.
    static APP: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::AppStandard,
        ..CardDef::EMPTY
    };
    // A plain carrier (no [Appmon]) → gate unmet.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_attack(top: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &APP, &PLAIN, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-001", top])); // attacker, Flickmon buried
        g.players[0].deck = vec!["T-SEC".into(); 3];
        g.players[1].security = vec!["T-SEC".into()]; // a weak security card (attacker survives)
        g.players[1].deck = vec!["T-SEC".into(); 3];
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
        e.committed().players[0].hand.len()
    }

    // [When Attacking] + the carrier's top has the [Appmon] trait → ＜Draw 1＞.
    #[test]
    fn draws_when_carrier_has_appmon_trait() {
        assert_eq!(
            run_attack("T-APP"),
            1,
            "an [Appmon] carrier drew 1 when attacking"
        );
    }

    // The gate is the carrier's own trait: a non-[Appmon] top → no draw.
    #[test]
    fn no_draw_without_appmon_trait() {
        assert_eq!(
            run_attack("T-PLAIN"),
            0,
            "a non-[Appmon] carrier does not draw"
        );
    }
}
