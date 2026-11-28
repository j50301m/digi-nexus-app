//! EX1-033 Tentomon（テントモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Insectoid], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: (none printed)
//! Inherited: [When Attacking] For the turn, the next time you would digivolve one of your Digimon
//!            into a Digimon card with [Insectoid] or [Ancient Insect] in its traits, reduce the
//!            memory cost of the digivolution by 1.
//! Security: (none)
//!
//! - Q3218: applies to ANY of your Digimon's next digivolve, not just the carrier's.
//!   Q3219: a non-matching digivolve does NOT waste it — the cond persists until a matching
//!   digivolve consumes it (or turn end). Q3220: two attacks the same turn STACK the −1;
//!   consumed by the first matching digivolve.
//!   Q3221/Q3222: breeding-area digivolves are never discounted, and the reduction is for
//!   digivolving INTO an Insectoid/Ancient-Insect card in hand (a from-field source's own traits
//!   don't trigger it).

use crate::cards::prelude::*;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::SetNextDigivolveDiscountConditional {
            player: ctx.controller,
            cond: DigivolveDiscountCond {
                color: None,
                from_level: None,
                to_level: None,
                to_traits: vec!["昆虫型".to_string(), "古代昆虫型".to_string()],
                delta: 1,
                return_at_eot: false,
            },
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-033",
    name: "テントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    attribute: Attribute::Vaccine,
    traits: &[crate::TypeTrait::INSECTOID],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] For the turn, the next time you would digivolve one of your Digimon into a Digimon card with [Insectoid] or [Ancient Insect] in its traits, reduce the memory cost of the digivolution by 1.",
            "【アタック時】このターンの間、次に自分のデジモンが特徴に「昆虫型」か「古代昆虫型」を持つデジモンカードに進化するときに支払う進化コストを-1する。",
            "【攻擊時】此回合內，將我方數碼寶貝進化為擁有「昆蟲型」或「古代昆蟲型」特徵的數碼寶貝卡時，耗費進化消耗值-1。",
            "【攻击时】本回合中，当下次我方的数码宝贝将要进化成拥有“昆虫型”或“古代昆虫型”特征的数码宝贝时，需支付的进化费用-1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Lv.4 attacker carrying Tentomon (inherited) — its digivolution card is EX1-033.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Insectoid] hand card the attacker can digivolve into (Green Lv.4 → cost 5).
    static INTO_INSECT: CardDef = CardDef {
        number: "T-INSECT",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::INSECTOID],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &ATTACKER, &INTO_INSECT])
    }

    // Attacking sets the conditional discount; the next digivolve INTO an Insectoid card costs 1 less.
    #[test]
    fn when_attacking_discounts_next_insectoid_digivolve() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 10;
        // The attacker carries Tentomon as its digivolution card.
        g.players[0].battle.push(inst(1, &["EX1-033", "T-ATK"]));
        g.players[0].hand = vec!["T-INSECT".into()];
        g.players[1].security = vec!["EX1-033".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(e.committed().result.is_none());
        // The cond is now standing with delta 1 for Insectoid/Ancient-Insect targets.
        assert!(
            e.committed()
                .next_digivolve_discount_cond
                .as_ref()
                .is_some_and(|c| c.delta == 1 && c.to_traits.iter().any(|t| t == "昆虫型")),
            "attacking set the −1 Insectoid digivolve discount"
        );
        let mem_before = e.committed().memory;
        // Digivolve the attacker into the Lv.5 Insectoid (base cost 5 → 4 after the −1).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            mem_before - 4,
            "digivolution cost 5 reduced by 1 = 4 paid"
        );
        assert!(
            c.next_digivolve_discount_cond.is_none(),
            "the matching digivolve consumed the cond"
        );
    }
}
