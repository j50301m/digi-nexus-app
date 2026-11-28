//! EX10-003 Tumblemon（ゴロモン） — Digi-Egg / Black / Lv.2 / In-Training / [Rock]/[LIBERATOR].
//! Number: EX10-003 · Name: Tumblemon · Card Type: Digi-Egg · Colour: Black · Level: 2 · DP: — ·
//!   Cost: — · Attribute: — · Form: In-Training · Traits: [Rock], [LIBERATOR].
//! Digivolve: (none — Digi-Eggs have no digivolve requirement)
//! [Effect] (none printed)
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by trashing 3
//!   [Mineral] or [Rock] trait cards from this Digimon's digivolution cards, end that attack.
//! [Security] (none)
//!
//! References: Q5007, Q5008, Q5009.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_003::END_GATE;
use crate::decision::prompt::catalog::ex10_003::TRASH3_PICK;

/// Whether `d` carries the [Mineral] or [Rock] trait.
fn is_mineral_or_rock(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex10_003::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex10_003::TRAIT_EXACT_2.matches(&d)
}

/// inherited `[Opponent's Turn][OPT]`: by trashing 3 [Mineral]/[Rock] dv cards from THIS Digimon
/// (the host the egg sits under), end the opponent's attack.
static END_ATTACK_BY_TRASHING_THREE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&END_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
        accept: Some(is_mineral_or_rock),
        count: CostCardCount::Exact(3),
        prompt: &TRASH3_PICK,
        auto_all: false,
    }),
    benefit: &EffectStage::Process(|_ctx, _input| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-003",
    name: "ゴロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::ROCK, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn] [Once Per Turn]",
            "【相手のターン】[ターンに1回]",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by trashing 3 [Mineral] or [Rock] trait cards from this Digimon's digivolution cards, end that attack.",
            "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、このデジモンの進化元から、特徴に「鉱物型」/「鉱石型」を持つカード3枚を破棄することで、そのアタックを終了する。",
            "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，從此數碼寶貝的進化元中，廢除3張擁有「礦物型」/「礦石型」特徵的卡片，並使該攻擊結束。",
            "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可从此数码宝贝的进化源中，丢弃3张拥有“矿物型”/“矿石型”特征的卡牌，并结束该次攻击。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenOpponentAttacks,
        StagedEffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &END_ATTACK_BY_TRASHING_THREE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [Mineral]/[Rock] dv cards (valid cost candidates).
    static MIN4: CardDef = CardDef {
        number: "T-MIN4",
        name: "Mineralmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MINERAL],
        ..CardDef::EMPTY
    };
    static ROCK3: CardDef = CardDef {
        number: "T-RCK3",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };
    // NON-[Mineral]/[Rock] card (never a cost candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The host Tumblemon sits under (the "this Digimon" of the inherited box).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The opponent attacker.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-003");
        assert_eq!(CARD.card_type, CardType::DigiEgg);
        assert_eq!(CARD.level, 2);
        assert!(
            !CARD.dp.exists() && !CARD.play_cost.exists(),
            "Digi-Egg has no DP / cost"
        );
        assert!(test_base_traits(&CARD).any(|t| t == "鉱石型"));
        assert!(test_base_traits(&CARD).any(|t| t == "リベレイター"));
        assert_eq!(CARD.effects.len(), 1, "only the inherited box");
        assert!(matches!(CARD.effects[0].active_at, ActiveAt::Inherited));
        assert!(matches!(CARD.effects[0].when, When::WhenOpponentAttacks));
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
    }

    // [Opponent's Turn] inherited: p1 attacks; p0's host (carrying Tumblemon over 3 [Mineral]/[Rock]
    // under-cards) trashes 3 to END the attack — no security check.
    #[test]
    fn ends_opponent_attack_by_trashing_three() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN, &HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p0's [Opponent's Turn] window is live
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        // p0's host: stack = [Tumblemon(inherited), MIN4, ROCK3, ROCK3, HOST(top)]. Tumblemon itself
        // carries [Rock], so the eligible under-cards are indices 0,1,2,3 (all four below the top) —
        // we pick the three NON-egg ones (MIN4 + the two ROCK3) so the buried Tumblemon survives.
        g.players[0].battle.push(inst(
            1,
            &["EX10-003", "T-MIN4", "T-RCK3", "T-RCK3", "T-HOST"],
        ));
        g.players[0].security = vec!["T-PLN".into(), "T-PLN".into()];
        let mut atk = inst(10, &["T-ATK"]);
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision // the WhenOpponentAttacks yes/no gate
        );
        // yes → then the 3-card trash pick. The eligible-only candidate list (stack order) is
        // [Tumblemon(0), MIN4(1), ROCK3(2), ROCK3(3)]; pick flat indices 1,2,3 = MIN4 + the two ROCK3
        // so the buried Tumblemon (flat 0) is NOT trashed.
        let mut r = e.answer_choice(Answer::Indices(vec![1, 2, 3]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![1, 2, 3]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "ending the attack skipped the security check"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack(),
            vec!["EX10-003".to_string(), "T-HOST".to_string()],
            "3 [Mineral]/[Rock] dv cards trashed, egg + top remain"
        );
    }

    // Q5007 all-or-nothing: with only 2 [Mineral]/[Rock] under-cards the cost is unpayable → the
    // attack is NOT ended (direct-body proof, revert-sensitive to the ≥3 gate).
    #[test]
    fn unpayable_with_only_two_eligible() {
        let reg = Registry::new(vec![&CARD, &MIN4, &ROCK3, &PLAIN, &HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 100;
        // Eligible [Mineral]/[Rock] under-cards = Tumblemon([Rock], idx 0) + MIN4 (idx 1) = 2 → the
        // all-or-nothing 3-cost can't be paid.
        g.players[0]
            .battle
            .push(inst(1, &["EX10-003", "T-MIN4", "T-PLN", "T-HOST"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-003".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 10,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenOpponentAttacks,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[0].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "fewer than 3 [Mineral]/[Rock] dv cards → the cost can't be paid (all-or-nothing)"
        );
    }
}
