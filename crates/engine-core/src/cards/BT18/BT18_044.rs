//! BT18-044 FunBeemon（ファンビーモン） — Digimon / Green·Black / Lv.3 / DP 1000 / play cost 3 / Rookie / Virus /
//!   [Insectoid][X Antibody][Royal Base].
//! Digivolve: Green·Black Lv.2: Cost 1.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[Royal Base] trait: Cost 0
//!         {Security} [All Turns] All of your [Royal Base] trait Digimon get +1000 DP.
//!         [On Play] By placing 1 Digimon card with the [Royal Base] trait from your hand face up as
//!           the bottom security card, add your top security card to the hand.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q2969.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_044::PLACE_GATE;
use crate::decision::prompt::catalog::bt18_044::PLACE_PICK;

/// "1 Digimon card with the [Royal Base] trait" — a Digimon whose effective traits include "Royal Base".
fn royal_base_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt18_044::TRAIT_EXACT_1.matches(&d)
}

/// The optional placement cost completes before reading the resulting top security card.
static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardOnSecurity {
        sources: CostCardSources::Hand,
        accept: royal_base_digimon,
        prompt: &PLACE_PICK,
        top: false,
        face_up: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        // Then add the TOP security card (the `Vec` tail of the stack the placement left) to
        // the hand. Skipped only when security is empty.
        let sec_len = ctx.game.security_len(p);
        if sec_len == 0 {
            return Ok(Outcome::Nothing);
        }
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![sec_len - 1],
        }]))
    }),
});

/// "All of your [Royal Base] trait Digimon" — a friendly field Digimon with the [Royal Base] trait.
fn field_royal_base(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt18_044::TRAIT_EXACT_1.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-044",
    name: "ファンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Green·Black Lv.2 cost-1 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[Royal Base] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By placing 1 Digimon card with the [Royal Base] trait from your hand face up as the bottom security card, add your top security card to the hand.",
            "【登場時】自分の手札から、特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置くことで、自分のセキュリティを上から1枚手札に加える。",
            "【登場時】從我方手牌中，將1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面，並從我方安全區最上面將1張卡片加入手牌。",
            "【登场时】可从我方的手牌中，将1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方，并将我方安防区最上方的1张卡牌加入手牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    persistent: &[
        // {Security} [All Turns]: while this card lies FACE UP in security, +1000 DP to the owner's
        // [Royal Base] field Digimon (the M8 zone persistent).
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(field_royal_base),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
        // Inherited [All Turns] +1000 DP (self), while a digivolution card under a carrier.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Royal Base] Digimon card (the [On Play] cost / a {Security} buff recipient).
    static RB_DIGIMON: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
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
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place the [Royal Base] Digimon face-up at the security bottom, add the top sec to hand.
    #[test]
    fn on_play_places_royal_base_face_up_and_adds_top() {
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &PLAIN, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-044".into(), "T-RB".into()];
        // security bottom→top: index 0 = T-PLN (bottom), index 1 = T-CAR (top).
        g.players[0].security = vec!["T-PLN".into(), "T-CAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CAR"),
            "top security added to hand"
        );
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-RB"),
            "[Royal Base] placed at security bottom"
        );
        assert!(c.players[0].security[0].faceup, "placed FACE UP (Q2969)");
    }

    // {Security}: while FunBeemon is a FACE-UP security card, the owner's [Royal Base] field Digimon
    // get +1000 DP; a non-[Royal Base] Digimon is unaffected.
    #[test]
    fn security_buffs_royal_base_only_while_face_up() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RB"])); // a [Royal Base] field Digimon
        g.players[0].battle.push(inst(2, &["T-PLN"])); // non-[Royal Base]
        // FunBeemon FACE UP in security.
        g.players[0].security = vec![SecCard {
            card: "BT18-044".into(),
            faceup: true,
        }];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "[Royal Base] Digimon +1000 while FunBeemon is a face-up security card"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            2000,
            "non-[Royal Base] unaffected"
        );
        // Face-DOWN → not live.
        g.players[0].security[0].faceup = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "face-down FunBeemon does not grant the {{Security}} buff"
        );
    }

    // Inherited [All Turns] +1000 DP surfaces while FunBeemon is a digivolution card under a carrier.
    #[test]
    fn inherited_plus_1000() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-044", "T-CAR"]));
        let e = Engine::new(g, &reg);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            4000 + 1000,
            "inherited +1000 DP"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::Always, 1000);
    }
}
