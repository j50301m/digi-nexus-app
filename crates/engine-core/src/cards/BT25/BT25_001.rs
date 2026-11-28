//! BT25-001 Tokomon（トコモン） — Digi-Egg / Red / Lv.2 / In-Training / [Lesser]/[Iliad]/[TS].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has the [TS] trait, ＜Draw 1＞.
//! Security: (none)
//! JA: 【アタック時】[ターン1回]このデジモンが特徴「TS」を持つなら、≪1ドロー≫。
//! Q&A: none available (official Q&A site down at authoring time).

use crate::cards::prelude::*;

/// Inherited `[When Attacking][OPT]`: if the carrier's top card has the [TS] trait, ＜Draw 1＞.
fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing); // "this Digimon" (the carrier) is the attacker
    }
    if !top_card_def(ctx.game, ctx.registry, iid)
        .is_some_and(|d| crate::card_query::catalog::bt25_001::TRAIT_EXACT_1.matches(&d))
    {
        return Ok(Outcome::Nothing); // gate: the CURRENT top must have the [TS] trait
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-001",
    name: "トコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If this Digimon has the [TS] trait, ＜Draw 1＞.",
            "【アタック時】[ターン1回]このデジモンが特徴「TS」を持つなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若此數碼寶貝擁有「TS」特徵，《1抽》。",
            "【攻击时】[每回合1次]若此数码宝贝拥有“TS”特征，则《抽1张卡》。",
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

    // A [TS]-trait carrier top → the gate is met.
    static TS_TOP: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A plain carrier (no [TS]) → gate unmet.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
        let reg = Registry::new(vec![&CARD, &TS_TOP, &PLAIN, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-001", top])); // attacker, Tokomon buried
        g.players[0].deck = vec!["T-SEC".into(); 3];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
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

    // [When Attacking] + the carrier's top has the [TS] trait → ＜Draw 1＞.
    #[test]
    fn draws_when_carrier_has_ts_trait() {
        assert_eq!(
            run_attack("T-TS"),
            1,
            "a [TS] carrier drew 1 when attacking"
        );
    }

    // The gate reads the CURRENT top's traits: a non-[TS] top → no draw (even though the
    // buried Tokomon itself prints [TS]).
    #[test]
    fn no_draw_without_ts_trait() {
        assert_eq!(run_attack("T-PLAIN"), 0, "a non-[TS] carrier does not draw");
    }
}
