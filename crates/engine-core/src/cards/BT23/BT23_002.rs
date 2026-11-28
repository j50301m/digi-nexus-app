//! BT23-002 Yokomon（ピョコモン） — Digi-Egg / Green / Lv.2 / In-Training / [Bulb]/[CS].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has the [CS] trait, ＜Draw 1＞.
//! Security: (none)

use crate::cards::prelude::*;

/// Inherited `[When Attacking][OPT]`: if the carrier's top card has the [CS] trait, ＜Draw 1＞.
fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    let Event::Attacking { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt23_002::TRAIT_EXACT_1.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-002",
    name: "ピョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB, crate::TypeTrait::CS],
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
            "[When Attacking] [Once Per Turn] If this Digimon has the [CS] trait, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]このデジモンが特徴に「CS」を持つなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝擁有「CS」特徵，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝拥有“CS”特征，则《抽1张卡》。",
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

    static CS_TOP: CardDef = CardDef {
        number: "T-CS",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
        let reg = Registry::new(vec![&CARD, &CS_TOP, &PLAIN, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-002", top])); // attacker, Yokomon buried
        g.players[0].deck = vec!["T-SEC".into(); 3];
        g.players[1].security = vec!["T-SEC".into()];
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

    #[test]
    fn draws_when_carrier_has_cs_trait() {
        assert_eq!(
            run_attack("T-CS"),
            1,
            "a [CS] carrier drew 1 when attacking"
        );
    }

    #[test]
    fn no_draw_without_cs_trait() {
        assert_eq!(run_attack("T-PLAIN"), 0, "a non-[CS] carrier does not draw");
    }
}
