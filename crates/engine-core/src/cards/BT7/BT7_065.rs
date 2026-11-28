//! BT7-065 Dorugoramon（ドルゴラモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega,
//! [Beast Dragon]/[X-Antibody], Data.
//! Digivolve: Black Lv.5: Cost 3.
//! Effect: [Your Turn] For each card with [X-Antibody] in its traits in this Digimon's digivolution
//!         cards, this Digimon gets +1000 DP.
//!         [When Attacking][Once Per Turn] You may place 1 card with [X-Antibody] in its traits from
//!         your hand at the bottom of this Digimon's digivolution cards to delete up to 2 of your
//!         opponent's Digimon with play costs less than or equal to this Digimon's digivolution
//!         cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_065::DELETE_PICK;
use crate::decision::prompt::catalog::bt7_065::PLACE_GATE;
use crate::decision::prompt::catalog::bt7_065::PLACE_PICK;

/// "a card with [X-Antibody] in its traits" (§A7 rule-trait view).
fn is_x_antibody(def: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt7_065::TRAIT_EXACT_1.matches(&def)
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
            accept: is_x_antibody,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // The delete references "this Digimon's digivolution cards" AFTER the placement, so
            // the threshold is read on the board the cost left.
            let threshold = digivolution_card_count(ctx.game, me) as i32;
            // "delete up to 2 … with play costs ≤ …" — a labeled mass pick.
            Ok(ops_or_nothing(
                Simultaneous::Delete {
                    targets: ctx.pick_digimons_prompt(
                        Filter::opponent_digimon().max_play_cost(threshold),
                        0,
                        2,
                        &DELETE_PICK,
                    )?,
                }
                .into_ops(),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-065",
    name: "ドルゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST_DRAGON, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] You may place 1 card with [X-Antibody] in its traits from your hand at the bottom of this Digimon's digivolution cards to delete up to 2 of your opponent's Digimon with play costs less than or equal to this Digimon's digivolution cards.",
            "【アタック時】［ターンに1回］自分の手札から、特徴に「X抗体」を持つカード1枚をこのデジモンの進化元の1番下に置くことで、登場コストがこのデジモンの進化元の枚数以下の相手のデジモン2体までを消滅させる。",
            "【攻擊時】［每回合1次］從我方手牌中，將1張擁有「X抗體」特徵的卡片放置在此數碼寶貝的進化元最下面，消滅對方至多2隻登場消耗值小於此數碼寶貝的進化元張數的數碼寶貝。",
            "【攻击时】[每回合1次]可从我方的手牌中，将1张拥有“X抗体”特征的卡牌置于此数码宝贝进化源的最下方，并消灭对方最多2只登场费用不高于此数码宝贝进化源张数的数码宝贝。",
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
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_under(pctx.self_iid.as_ref()?, |_, d| is_x_antibody(d))
                    .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XCARD: CardDef = CardDef {
        number: "T-XC",
        name: "Xcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALLFOE: CardDef = CardDef {
        number: "T-SF",
        name: "Smallfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIGFOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Persistent [Your Turn]: +1000 DP per [X-Antibody] digivolution card.
    #[test]
    fn dp_per_x_antibody_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &XCARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        // Two X-Antibody under-cards + one plain → +2000.
        g.players[0]
            .battle
            .push(stack_of(1, &["T-XC", "T-PL", "T-XC", "BT7-065"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000 + 2000,
            "2 X-Antibody under-cards → +2000"
        );
        // [Your Turn] only.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            11000,
            "opp turn → no bonus"
        );
    }

    // [When Attacking][Once Per Turn]: place an X-Antibody card → threshold = digivolution cards
    // AFTER placing (here 0 existing + 1 placed = 1), delete an opponent with play cost ≤ 1? No —
    // use a stack so the threshold reaches the foe's cost. Here: 2 existing under-cards + 1 placed =
    // 3 ≥ the 3-cost foe; the 11-cost foe is out of range.
    #[test]
    fn when_attacking_places_then_deletes_low_cost_foes() {
        let reg = Registry::new(vec![&CARD, &XCARD, &PLAIN, &SMALLFOE, &BIGFOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        // Dorugoramon over 2 under-cards; attacks the player.
        let mut atk = stack_of(1, &["T-PL", "T-PL", "BT7-065"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-XC".into()]; // the X-Antibody card to place
        g.players[1].battle.push(stack_of(10, &["T-SF"], false)); // cost 3 ≤ 3 (deletable)
        g.players[1].battle.push(stack_of(11, &["T-BF"], false)); // cost 11 > 3 (out of range)
        g.players[1].security = vec!["T-SF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // place X-Antibody
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "the cost-3 foe is in range (≤3)");
                    assert!(!options.contains(&11), "the cost-11 foe is out of range");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // yes to the place gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "low-cost foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "high-cost foe survives"
        );
        // The X-Antibody card became a digivolution card (bottom).
        let dg = c.players[0].battle.iter().find(|i| i.iid == 1).expect("dg");
        assert_eq!(
            dg.stack_bottom().map(String::as_str),
            Some("T-XC"),
            "placed at the bottom"
        );
    }
}
