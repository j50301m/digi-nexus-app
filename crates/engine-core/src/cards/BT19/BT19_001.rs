//! BT19-001 Pickmons（ピックモンズ） — Digimon (Digi-Egg) / Red / Lv.2 / In-Training / [Minor][Xros Heart].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] By placing 1 Digimon card with the [Xros Heart] or
//!            [Blue Flare] trait from your hand under any of your Tamers, ＜Draw 1＞.
//! Security: (none)
//!
//! - Inherited `[When Attacking][Once Per Turn]` (`When::WhenAttacking`, `ActiveAt::Inherited`): live
//!   while Pickmons sits as a digivolution card under the attacking carrier — the trigger fires for
//!   the attacking carrier (`ctx.self_iid`). §15-7 "By placing 1 [Xros Heart]/[Blue Flare] Digimon
//!   card from your hand under any of your Tamers, ＜Draw 1＞": the cost commits a hand card under a
//!   Tamer, so it is OPTIONAL → labeled yes/no gate THEN the mandatory card pick (and a Tamer pick
//!   when several Tamers exist). Structural twin of BT10-072 Soundbirdmon (place-under-Tamer-for-draw,
//!   gated). The clause is skipped when there is no qualifying hand card OR no Tamer in play (cost
//!   unpayable). ＜Draw 1＞ = `Op::Draw { n: 1 }` (a glossary keyword).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_001::CARD_PICK;
use crate::decision::prompt::catalog::bt19_001::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_001::TAMER_PICK;

/// "1 Digimon card with the [Xros Heart] or [Blue Flare] trait".
fn xros_or_blueflare_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt19_001::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_001::TRAIT_EXACT_2.matches(&d))
}

static INHERITED_WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardUnderTamer {
        accept: Some(xros_or_blueflare_digimon),
        card_prompt: &CARD_PICK,
        host: CostPlacementHost::OwnTamer(&TAMER_PICK),
        cards: CostTamerCards::FaceUp(CostCardSources::Hand),
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT19-001",
    name: "ピックモンズ",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::MINOR, crate::TypeTrait::XROS_HEART],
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
            "[When Attacking] [Once Per Turn] By placing 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand under any of your Tamers, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]自分の手札から、特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置くことで、≪1ドロー≫。",
            "【攻擊時】［每回合1次］從我方手牌中，將1張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面，《1抽》。",
            "【攻击时】[每回合1次]可从我方的手牌中，将1张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师的下方，并《抽1张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (Pickmons buried) — a [Xros Heart] Digimon that can attack.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Xros Heart] Digimon in hand (the cost material).
    static XH_HAND: CardDef = CardDef {
        number: "T-XH",
        name: "XrosHeartmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // A Digimon WITHOUT the trait (never a candidate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: place the [Xros Heart] hand Digimon under the Tamer → ＜Draw 1＞.
    #[test]
    fn places_under_tamer_and_draws() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &TAMER, &XH_HAND, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-001", "T-CAR"])); // attacker, Pickmons buried
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer (destination)
        g.players[0].hand = vec!["T-XH".into(), "T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        // Placed 1 (T-XH) under Tamer, drew 1 → net hand count unchanged.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "placed 1, drew 1 → net same count"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-XH"),
            "[Xros Heart] Digimon placed under the Tamer"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-XH"),
            "the placed card left the hand"
        );
    }

    // No Tamer in play → cost unpayable, the box does nothing (no pause).
    #[test]
    fn no_tamer_does_nothing() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &XH_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-001", "T-CAR"]));
        g.players[0].hand = vec!["T-XH".into()];
        g.players[0].deck = vec!["T-XH".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle, "no Tamer → no pause, no-op");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XH"),
            "hand untouched"
        );
    }
}
