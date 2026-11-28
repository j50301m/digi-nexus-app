//! BT22-020 KausGammamon（カウスガンマモン） — Digimon / Blue / Lv.4 / DP 5000 / play 4 / Champion / Data / [Dragonkin].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Gammamon]: Cost 2
//!   [When Attacking] [Once Per Turn] By placing 1 Digimon card with [Gammamon] in its name from your
//!     hand as this Digimon's bottom digivolution card, ＜Draw 1＞.
//! [Inherited] ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//!
//! Q&A references: Q4874.

use crate::card_query::catalog::bt22_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_020::PLACE_GATE;
use crate::decision::prompt::catalog::bt22_020::PLACE_PICK;

/// "a Digimon card with [Gammamon] in its name" (alias-aware).
fn gammamon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GAMMAMON.matches(&d)
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: gammamon_digimon,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-020",
    name: "カウスガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gammamon]: Cost 2.
        DigivolveReq {
            name_exact: Some("ガンマモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By placing 1 Digimon card with [Gammamon] in its name from your hand as this Digimon's bottom digivolution card, ＜Draw 1＞.",
            "【アタック時】[ターンに1回]自分の手札から、名称に「ガンマモン」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、≪1ドロー≫。",
            "【攻擊時】［每回合1次］從我方手牌中，將1張名稱包含「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面，並《1抽》。",
            "【攻击时】[每回合1次]可从我方的手牌中，将1张名称中包含“伽马兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAMMA: CardDef = CardDef {
        number: "T-GAM",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: place a [Gammamon] from hand under KausGammamon (bottom) and ＜Draw 1＞.
    #[test]
    fn when_attacking_places_and_draws() {
        let reg = Registry::new(vec![&CARD, &GAMMA, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT22-020"]));
        g.players[0].hand = vec!["T-GAM".into()];
        g.players[0].deck = vec!["T-GAM".into(), "T-GAM".into()]; // ＜Draw 1＞ has a card
        // A suspended opponent Digimon so the attack is legal.
        let mut opp = inst(10, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let start_hand = 1usize;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-GAM"),
            "placed as bottom dv card"
        );
        // Placed 1 (hand -1) then drew 1 (hand +1) ⇒ net same size, but a different card composition;
        // assert the placement happened and the draw ran (deck shrank by 1).
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ took a deck card");
        assert_eq!(
            c.players[0].hand.len(),
            start_hand,
            "placed 1, drew 1 (net 0)"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
