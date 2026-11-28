//! BT7-064 DoruGreymon（ドルグレモン） — Black Digimon, Lv.5, DP 7000, play cost 8, Ultimate,
//! [Beast Dragon]/[X-Antibody], Data.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: [When Digivolving] You may place 1 black card with [X-Antibody] in its traits from your
//!         hand at the bottom of this Digimon's digivolution cards to prevent effects from deleting
//!         it or reducing its DP until the end of your opponent's next turn.
//! Inherited: [Your Turn] While this Digimon has [X-Antibody] in its traits, it gains ＜Security
//!            Attack +1＞. (This Digimon checks 1 additional security card.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_064::PLACE_GATE;
use crate::decision::prompt::catalog::bt7_064::PLACE_PICK;

/// "a black card with [X-Antibody] in its traits" — the placement cost filter (printed colours +
/// the §A7 rule-trait view).
fn black_x_antibody(def: LiveCard<'_>) -> bool {
    def.printed_colors().contains(&Color::Black)
        && crate::card_query::catalog::bt7_064::TRAIT_EXACT_1.matches(&def)
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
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
            accept: black_x_antibody,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                Op::GrantImmunity {
                    targets: vec![me.clone()],
                    immunity: Immunity::DeletionByEffects, // "prevent EFFECTS from deleting it"
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                },
                Op::GrantImmunity {
                    targets: vec![me],
                    immunity: Immunity::DpReduction,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-064",
    name: "ドルグレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may place 1 black card with [X-Antibody] in its traits from your hand at the bottom of this Digimon's digivolution cards to prevent effects from deleting it or reducing its DP until the end of your opponent's next turn.",
            "【進化時】自分の手札から、特徴に「X抗体」を持つ黒のカード1枚をこのデジモンの進化元の1番下に置くことで、次の相手のターン終了時まで、このデジモンは効果で消滅せず、DPをマイナスされない。",
            "【進化時】從我方手牌中，將1張擁有「X抗體」特徵的黑色卡片放置在此數碼寶貝的進化元最下面，在下一個對方回合結束前，此數碼寶貝不會因效果而消滅，也不會減少DP值。",
            "【进化时】可从我方的手牌中，将1张拥有“X抗体”特征的黑色卡牌置于此数码宝贝进化源的最下方，直到下个对方的回合结束时为止，此数码宝贝不会因效果被消灭，DP不会被减少。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| crate::card_query::catalog::bt7_064::TRAIT_EXACT_1.matches(&d))
            },
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "Sourcemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A black [X-Antibody] card to place under (the placement cost).
    static XHAND: CardDef = CardDef {
        number: "T-XHAND",
        name: "Xhandmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a black [X-Antibody] card from hand under DoruGreymon → it gains
    // Deletion + DpReduction immunity (until end of opponent's next turn).
    #[test]
    fn when_digivolving_places_and_grants_immunity() {
        let reg = Registry::new(vec![&CARD, &SOURCE, &XHAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"])); // Lv.4 black source
        g.players[0].hand = vec!["BT7-064".into(), "T-XHAND".into()];
        g.players[0].deck = vec!["T-XHAND".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the X-Antibody card
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // yes: place + grant
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let dg = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ドルグレモン");
        assert_eq!(dg.stack_top().map(String::as_str), Some("BT7-064"));
        // The X-Antibody card is now a digivolution card at the BOTTOM (index 0).
        assert_eq!(
            dg.stack_bottom().map(String::as_str),
            Some("T-XHAND"),
            "placed at the bottom"
        );
        assert!(
            dg.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::DeletionByEffects))),
            "deletion-by-effects immunity granted"
        );
        assert!(
            dg.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::DpReduction))),
            "DpReduction immunity granted"
        );
    }

    // [When Digivolving]: no black [X-Antibody] card in hand → the "you may" is skipped (no prompt
    // beyond the digivolve itself).
    #[test]
    fn when_digivolving_no_eligible_card_skips() {
        let reg = Registry::new(vec![&CARD, &SOURCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT7-064".into()]; // no placement candidate
        g.players[0].deck = vec!["T-SRC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let dg = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .cloned()
            .expect("dg");
        assert!(
            !dg.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(_))),
            "no immunity granted (no card to place)"
        );
    }

    // Inherited [Your Turn]: under an [X-Antibody] top → ＜Security Attack +1＞.
    #[test]
    fn inherited_security_attack_under_x_antibody() {
        let reg = Registry::new(vec![&CARD, &XHAND]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        // XHAND ([X-Antibody]) over DoruGreymon → inherited box live.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-064", "T-XHAND"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "X-Antibody top → ＜Security Attack +1＞ on your turn"
        );
        g.turn = 1; // [Your Turn] only
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "opp turn → none"
        );
    }
}
