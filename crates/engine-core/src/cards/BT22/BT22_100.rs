//! BT22-100 Cyberspace EDEN（電脳空間EDEN） — Option / Black / play cost 2 / [CS].
//! [Effect]
//!   While you have no face-up security cards, you can ignore this card's color requirements.
//!   {Security} [All Turns] All of your Digimon with the [CS] trait get +2000 DP.
//!   [Main] Add your bottom security card to the hand. Then, place this card face up as the bottom
//!     security card.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 play cost 5 or lower card with the [CS] trait from your hand
//!   without paying the cost.
//!
//! Q&A references: Q4971, Q4972, Q4973, Q4974, Q4975.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_100::SEC_GATE;

/// "While you have no face-up security cards" (own stack only; Q4971: 0 cards ⇒ met).
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// "All of your Digimon with the [CS] trait" — the recipient's top card (§4-3-1).
fn cs_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt22_100::TRAIT_EXACT_1.matches(&d)
}

/// "1 play cost 5 or lower card with the [CS] trait" — the [Security] target (any card type).
fn cs_le5(d: LiveCard<'_>) -> bool {
    d.is_play_cost_at_most(5) && crate::card_query::catalog::bt22_100::TRAIT_EXACT_1.matches(&d)
}

/// `[Main]`: bottom security card to hand, then this card face up at the security BOTTOM.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Q4971 / §1-3-2 do-what-you-can: an empty security stack skips the add, never the placement.
    if ctx.game.security_len(ctx.controller) > 0 {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![0], // index 0 = the bottom of the stack (`Vec` tail = top)
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
    Ok(Outcome::Sequence(ops))
}

/// `[Security]`: optionally play 1 play-cost-≤5 [CS] card from hand for free.
fn security_play_cs(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], cs_le5, &SEC_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT22-100",
    name: "電脳空間EDEN",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::CS],
    color_waiver: Some(no_faceup_security),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Add your bottom security card to the hand. Then, place this card face up as the bottom security card.",
                "【メイン】自分のセキュリティを下から1枚手札に加える。その後、このカードをセキュリティの下に表向きで置く。",
                "【主要】從我方安全區最下面將1張卡片加入手牌。之後，將這張卡片正面朝上放置在安全區下面。",
                "【主要】将我方安防区最下方的1张卡牌加入手牌。此后，将此卡牌正面朝上置于安防区的最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 play cost 5 or lower card with the [CS] trait from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴に「CS」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張擁有「CS」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“CS”特征且登场费用不高于5的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_cycle(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_cs(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(cs_field_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS5: CardDef = CardDef {
        number: "T-CS5",
        name: "Cs5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static CS6: CardDef = CardDef {
        number: "T-CS6",
        name: "Cs6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // {Security}: while face up in security (all turns), your [CS] Digimon get +2000 DP; a non-[CS]
    // Digimon and a face-DOWN copy miss it.
    #[test]
    fn security_grants_cs_plus_2000_all_turns() {
        let reg = Registry::new(vec![&CARD, &CS5, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::up(("BT22-100".to_string()).into())];
        g.players[0].battle.push(inst(1, "T-CS5")); // [CS]
        g.players[0].battle.push(inst(2, "T-PLN")); // not [CS]
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000 + 2000,
            "[CS] +2000 (face up)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "non-[CS] unaffected"
        );
        g.turn = 1; // [All Turns] → also the opponent's turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 9000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "+2000 on the opponent's turn too"
        );
        // face-down copy → not live.
        g.turn = 0;
        g.players[0].security[0].faceup = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "face-down → no {{Security}} grant"
        );
    }

    // [Main]: the BOTTOM security card goes to hand; this card lands face up at the BOTTOM.
    #[test]
    fn main_cycles_bottom_security_and_places_self_faceup() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Vec order = bottom → top.
        g.players[0].security = vec!["T-PLN".into(), "T-PLN".into()];
        g.players[0].hand = vec!["BT22-100".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 3, "use cost 2 paid");
        assert_eq!(
            c.players[0].hand,
            vec!["T-PLN".to_string()],
            "the bottom security card to hand"
        );
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert!(
            bottom.faceup && bottom.card == "BT22-100",
            "this card is the face-up bottom security"
        );
    }

    // Q4971: an empty security stack skips the add; this card is still placed face up.
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT22-100".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing to add");
        assert!(
            c.players[0]
                .security
                .first()
                .is_some_and(|s| s.faceup && s.card == "BT22-100")
        );
    }

    // [Security]: gated free play of a [CS] play-cost-≤5 card from hand; a [CS] cost-6 is NOT offered.
    #[test]
    fn security_plays_cs_le5_from_hand() {
        let reg = Registry::new(vec![&CARD, &CS5, &CS6]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, "T-CS5")); // attacker
        g.players[0].security = vec!["BT22-100".into()];
        g.players[0].hand = vec!["T-CS6".into(), "T-CS5".into()];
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
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-CS5".to_string()],
                        "only the [CS] cost-≤5 is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CS5")),
            "the [CS] cost-5 entered for free"
        );
    }
}
