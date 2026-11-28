//! BT23-043 CannonBeemon（キャノンビーモン） — Digimon / Green·Black / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Cyborg]/[X Antibody]/[Royal Base]/[CS].
//! Digivolve: Green·Black Lv.4: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.4
//!   w/[Royal Base]/[CS] trait: Cost 3.
//! [Effect]
//!   {Security} [Opponent's Turn] All of your Digimon with the [Royal Base] trait gain ＜Blocker＞.
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your
//!     effects, by flipping your top face-up security card face down, it doesn't leave.
//!   (Rule) Trait: Has [Insectoid] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your [Royal Base] trait Digimon would leave the battle
//!     area other than by your effects, by flipping your top face-up security card face down,
//!     1 of those Digimon doesn't leave.
//! [Security] (none)
//!
//! Q&A references: Q5304.

use crate::card_query::catalog::bt23_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_043::FLIP_GATE_BOARD;
use crate::decision::prompt::catalog::bt23_043::FLIP_GATE_SELF;

/// "All of your Digimon with the [Royal Base] trait" — the {Security} ＜Blocker＞ recipients.
fn rb_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt23_043::TRAIT_EXACT_ROYAL_BASE.matches(&d)
}
/// Printed `[All Turns][OPT]`: when THIS Digimon would leave other than by your effects, flip to stay.
static SELF_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me || by_player == Some(ctx.controller) {
            return false; // the leaver must be THIS Digimon
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&FLIP_GATE_SELF),
        payment: CostPlan::One(CostPart::FlipOwnSecurityFaceDown),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// Inherited `[All Turns][OPT]`: when ANY of your [Royal Base] Digimon would leave other than by
/// your effects, flip to keep the current leaver.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                m.by_player != Some(ctx.controller)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && d.is_digimon
                            && d.matches_trait(&query::TRAIT_EXACT_ROYAL_BASE)
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&FLIP_GATE_BOARD),
        payment: CostPlan::One(CostPart::FlipOwnSecurityFaceDown),
        benefit: &EffectStage::Process(|ctx, input| {
            common::prevent_one_leave(ctx, input.captured())
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT23-043",
    name: "キャノンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Royal Base]/[CS] trait: Cost 3 — two OR lines.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::CS,
    ],
    rule_traits: &["昆虫型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Royal Base] trait Digimon would leave the battle area other than by your effects, by flipping your top face-up security card face down, 1 of those Digimon doesn't leave.",
                "【お互いのターン】[ターンに1回]特徴に「ローヤルベース」を持つ自分のデジモンが自分の効果以外でバトルエリアを離れるとき、自分の表向きのセキュリティを上から1枚裏向きにすることで、そのデジモン1体は離れない。",
                "【雙方回合】［每回合1次］我方擁有「皇家基地」特徵的數碼寶貝因我方效果以外的原因離開戰鬥區時，從我方安全區上面將1張正面朝上的卡片翻成背面朝上，其中1隻數碼寶貝即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“皇家基地”特征的数码宝贝因我方效果以外的方式将要离开战斗区时，可将我方安防区最上方1张正面朝上的卡牌变为正面朝下，并使其中的1只数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by your effects, by flipping your top face-up security card face down, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンが自分の効果以外でバトルエリアを離れるとき、自分の表向きのセキュリティを上から1枚裏向きにすることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，從我方安全區上面將1張正面朝上的卡片翻成背面朝上，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可将我方安防区最上方1张正面朝上的卡牌变为正面朝下，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &SELF_PREVENT_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(rb_field_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VAN: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Royal Base] top (the inherited-box carrier / the rescued leaver).
    static RB6: CardDef = CardDef {
        number: "T-RB6",
        name: "Rb6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static RB4: CardDef = CardDef {
        number: "T-RB4",
        name: "Rb4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    // A p1 Main driver deleting the fixed iid 1 (an OPPONENT-effect leave).
    static DEL1: CardDef = CardDef {
        number: "T-DEL1",
        name: "Del1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The same driver deleting iid 2 (for the inherited board rescue).
    static DEL2: CardDef = CardDef {
        number: "T-DEL2",
        name: "Del2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn opp_turn_game() -> Game {
        let mut g = Game::new();
        g.turn = 1; // the opponent acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    #[test]
    fn traits_lines_and_rule_type() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "昆虫型"),
            "(Rule) Insectoid joins traits"
        );
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors.len() <= 1 && r.traits.len() <= 1)
        );
    }

    // Printed [All Turns][OPT]: an opponent-effect delete is prevented by flipping the top face-up
    // security card face down (N1 cost).
    #[test]
    fn self_survives_by_flipping_faceup_security() {
        let reg = Registry::new(vec![&CARD, &VAN, &DEL1]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-043"]));
        g.players[0].security = vec![SecCard::up(("T-VAN".to_string()).into())];
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "CannonBeemon didn't leave"
        );
        assert!(
            c.players[0].security.first().is_some_and(|s| !s.faceup),
            "the top face-up security card was flipped face down (the N1 cost)"
        );
    }

    // N1 payability gate: with NO face-up security card the prevent is never offered — deleted.
    #[test]
    fn no_faceup_security_no_offer() {
        let reg = Registry::new(vec![&CARD, &VAN, &DEL1]);
        let mut g = opp_turn_game();
        g.players[0].battle.push(inst(1, &["BT23-043"]));
        g.players[0].security = vec![SecCard::down(("T-VAN".to_string()).into())];
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 9 });
        assert_eq!(r, StepResult::Idle, "unpayable cost → no yes/no offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "deleted — nothing to flip"
        );
    }

    // "other than by YOUR effects": the controller's OWN effect deleting it opens no window.
    #[test]
    fn own_effect_leave_is_not_preventable() {
        let reg = Registry::new(vec![&CARD, &VAN, &DEL1]);
        let mut g = opp_turn_game();
        g.turn = 0; // p0 activates its own deleter
        g.players[0].battle.push(inst(1, &["BT23-043"]));
        g.players[0].battle.push(inst(9, &["T-DEL1"]));
        g.players[0].security = vec![SecCard::up(("T-VAN".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 9 });
        assert_eq!(r, StepResult::Idle, "by your effects → no offer");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "deleted by your own effect"
        );
        assert!(
            c.players[0].security.first().is_some_and(|s| s.faceup),
            "no cost paid"
        );
    }

    // Inherited [All Turns][OPT]: buried CannonBeemon rescues ANOTHER of your [Royal Base] Digimon.
    #[test]
    fn inherited_rescues_other_royal_base_digimon() {
        let reg = Registry::new(vec![&CARD, &VAN, &RB6, &RB4, &DEL2]);
        let mut g = opp_turn_game();
        // Carrier: an RB top over the buried BT23-043 (the inherited box source).
        g.players[0].battle.push(inst(1, &["BT23-043", "T-RB6"]));
        g.players[0].battle.push(inst(2, &["T-RB4"])); // the leaver (RB trait)
        g.players[0].security = vec![SecCard::up(("T-VAN".to_string()).into())];
        g.players[1].battle.push(inst(9, &["T-DEL2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the RB Digimon didn't leave"
        );
        assert!(
            c.players[0].security.first().is_some_and(|s| !s.faceup),
            "the flip cost was paid from the inherited box"
        );
    }

    // {Security} [Opponent's Turn]: while face up in security, your RB Digimon gain ＜Blocker＞ on
    // the opponent's turn only.
    #[test]
    fn security_grants_blocker_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &RB4]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::up(("BT23-043".to_string()).into())];
        g.players[0].battle.push(inst(1, &["T-RB4"]));
        g.turn = 1; // the owner's opponent's turn
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "＜Blocker＞ on the opponent's turn"
        );
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "not on your own turn"
        );
        g.turn = 1;
        g.players[0].security[0].faceup = false;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "face down → no grant"
        );
    }
}
