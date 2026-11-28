//! BT19-048 ForgeBeemon（フォージビーモン） — Digimon / Green·Black / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Cyborg]·[X Antibody]·[Royal Base]·[LIBERATOR]. (Rule) Trait: Has [Insectoid] Type.
//! Digivolve: Green·Black Lv.3: Cost 3 (the printed "Green/Black Lv.3 cost 3" → TWO single-colour OR
//!   lines, §4-24 — NEVER one `&[Green,Black]` AND line) PLUS [Special Digivolution Condition]
//!   [Digivolve] Lv.3 w/[Royal Base] trait: Cost 2.
//! Effect: {Security} [All Turns] All of your [Royal Base] trait Digimon get +1000 DP.
//!         [All Turns] When any of your other Digimon with the [Royal Base] trait would leave the
//!         battle area by effects, by placing this Digimon face up as the bottom security card, they
//!         don't leave.
//!         (Rule) Trait: Has [Insectoid] Type.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q3098, Q3099, Q3100.

use crate::card_query::catalog::bt19_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_048::PREVENT_GATE;

/// "All of your [Royal Base] trait Digimon" — a friendly field Digimon with the [Royal Base] trait.
fn field_royal_base(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt19_048::TRAIT_EXACT_ROYAL_BASE.matches(&d)
}

// [All Turns] WouldLeaveBoard: when one of your OTHER [Royal Base] Digimon would leave by effects,
// by placing THIS Digimon face up as the bottom security card, prevent that leave.
fn prevented_targets(ctx: &Ctx) -> Vec<Iid> {
    let Event::WouldLeaveBoard { members } = &ctx.event else {
        return vec![];
    };
    let targets: Vec<Iid> = members
        .iter()
        .filter(|m| {
            (m.by_player.is_some() && Some(m.iid.clone()) != ctx.self_iid.clone())
                && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && (d.is_digimon && d.matches_trait(&query::TRAIT_EXACT_ROYAL_BASE))
                })
        })
        .map(|m| m.iid.clone())
        .collect();
    targets
}
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let targets = prevented_targets(ctx);
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::FieldToSecurity {
            host: CostPlacementHost::This,
            top: false,
            face_up: true,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT19-048",
    name: "フォージビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed Green·Black Lv.3 cost-3 = TWO single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Royal Base] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["昆虫型"], // (Rule) Trait: Has [Insectoid] Type.
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-registration-0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When any of your other Digimon with the [Royal Base] trait would leave the battle area by effects, by placing this Digimon face up as the bottom security card, they don't leave.",
            "【お互いのターン】特徴に「ローヤルベース」を持つ他の自分のデジモンが効果でバトルエリアを離れるとき、このデジモンをセキュリティの下に表向きで置くことで、離れない。",
            "【雙方回合】我方其他擁有「皇家基地」特徵的數碼寶貝因效果即將離開戰鬥區時，將此數碼寶貝正面朝上放置在安全區下面，即不會離開。",
            "【双方的回合】当我方其它拥有“皇家基地”特征的数码宝贝因效果将要离开战斗区时，可将此数码宝贝正面朝上置于安防区的最下方，并使该数码宝贝不会离开。",
        ),
    }],
    effects: &[Effect::staged(
        When::WouldLeaveBoard,
        StagedEffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &PREVENT_STAGES,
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

    // A [Royal Base] field Digimon (the protected pool member / a {Security} buff recipient).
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
    // A NON-[Royal Base] Digimon — never protected.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An OPPONENT Option that deletes the controller's [Royal Base] (iid 5) by an effect → the prevent
    // window opens (Q3099-style "All Delete" stand-in).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(5),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_and_traits() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ローヤルベース"] && r.cost == 2)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody is hyphenated"
        );
        assert!(
            CARD.rule_traits.contains(&"昆虫型"),
            "(Rule) [Insectoid] via rule_traits"
        );
    }

    // {Security}: while ForgeBeemon is a FACE-UP security card, the owner's [Royal Base] field Digimon
    // get +1000 DP; face-down → not live.
    #[test]
    fn security_buffs_royal_base_only_while_face_up() {
        use crate::SecCard;
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RB"]));
        g.players[0].battle.push(inst(2, &["T-PLN"]));
        g.players[0].security = vec![SecCard {
            card: "BT19-048".into(),
            faceup: true,
        }];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "[Royal Base] +1000 (face up)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "non-[Royal Base] unaffected"
        );
        g.players[0].security[0].faceup = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "face-down → no {{Security}} buff"
        );
    }

    // The leave-prevent: an opponent effect deletes the controller's OTHER [Royal Base] Digimon →
    // ForgeBeemon goes FACE UP to the security bottom (cost) and the [Royal Base] does NOT leave.
    #[test]
    fn prevents_other_royal_base_leave_by_placing_self_face_up_bottom() {
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent (p1) acts on their turn (an effect leave)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Security bottom→top: index 0 is the current bottom.
        g.players[0].security = vec!["T-PLN".into()];
        g.players[0].battle.push(inst(1, &["BT19-048"])); // ForgeBeemon (the cost material)
        g.players[0].battle.push(inst(5, &["T-RB"])); // the OTHER [Royal Base] Digimon (protected)
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay: place ForgeBeemon face up at security bottom
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the [Royal Base] Digimon did NOT leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "ForgeBeemon left the field (cost)"
        );
        // ForgeBeemon became the FACE-UP bottom security card (index 0).
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert!(
            bottom.card == "BT19-048" && bottom.faceup,
            "ForgeBeemon is the face-up bottom security"
        );
    }

    // Declining the gate → the [Royal Base] Digimon leaves (deleted), ForgeBeemon survives.
    #[test]
    fn declining_lets_it_leave() {
        let reg = Registry::new(vec![&CARD, &RB_DIGIMON, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-048"]));
        g.players[0].battle.push(inst(5, &["T-RB"]));
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the [Royal Base] left (deleted)"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "ForgeBeemon survives (declined)"
        );
    }

    // A NON-[Royal Base] Digimon leaving → no prevent offer, it leaves; ForgeBeemon untouched.
    #[test]
    fn does_not_protect_a_non_royal_base() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-048"]));
        g.players[0].battle.push(inst(5, &["T-PLN"])); // NOT [Royal Base]
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut any_gate = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                any_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!any_gate, "no prevent offer for a non-[Royal Base] leaver");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the non-[Royal Base] left"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "ForgeBeemon untouched"
        );
    }

    // Inherited [All Turns] +1000 DP surfaces while ForgeBeemon is a digivolution card under a carrier.
    #[test]
    fn inherited_plus_1000() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-048", "T-CAR"]));
        let e = Engine::new(g, &reg);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            7000 + 1000,
            "inherited +1000 DP"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::Always, 1000);
    }
}
