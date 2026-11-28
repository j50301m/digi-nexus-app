//! BT21-095 Wind Guardians（ウィンドガーディアンズ） — Option / Blue / play cost 2 / [WG].
//! [Effect]
//!   While you have no face-up security cards, you can ignore this card's color requirements.
//!   {Security} [Your Turn] All of your Digimon with the [WG] trait gain ＜Vortex＞.
//!   [Main] Add your bottom security card to the hand. Then, place this card face up as the bottom
//!     security card.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 [WG] trait level 5 or lower Digimon card from your hand
//!   without paying the cost.
//!
//! Q&A references: Q4609, Q4610, Q4611, Q4614.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_095::SEC_GATE;

/// "While you have no face-up security cards" (own stack only; Q4609: 0 cards ⇒ met).
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// "All of your Digimon with the [WG] trait" — the recipient's top card (§4-3-1).
fn wg_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt21_095::TRAIT_EXACT_1.matches(&d)
}

/// "1 [WG] trait level 5 or lower Digimon card" — the [Security] target.
fn wg_le5_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::bt21_095::TRAIT_EXACT_1.matches(&d)
}

/// `[Main]`: bottom security card to hand, then this card face up at the security BOTTOM.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Q4610 / §1-3-2 do-what-you-can: an empty security stack skips the add, never the placement.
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

/// `[Security]`: "You may play 1 [WG] trait level 5 or lower Digimon card from your hand without
/// paying the cost."
fn security_play_wg(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], wg_le5_digimon, &SEC_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-095",
    name: "ウィンドガーディアンズ",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::WG],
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
                "【主要】将我方安防区最下方的1张卡牌加入手牌。此后，将此卡牌正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [WG] trait level 5 or lower Digimon card from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴に「WG」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張擁有「WG」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“WG”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| security_play_wg(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(wg_field_digimon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Vortex)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WG5: CardDef = CardDef {
        number: "T-WG5",
        name: "Windmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static WG6: CardDef = CardDef {
        number: "T-WG6",
        name: "Bigwindmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // {Security}: while face up in security on YOUR turn, your [WG] Digimon gain ＜Vortex＞; a
    // non-[WG] Digimon and the opponent's turn miss it.
    #[test]
    fn security_grants_vortex_to_wg_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &WG5, &PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::up(("BT21-095".to_string()).into())];
        g.players[0].battle.push(inst(1, "T-WG5")); // [WG]
        g.players[0].battle.push(inst(2, "T-PLN")); // not [WG]
        g.turn = 0; // the security owner's turn
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Vortex),
            "[WG] gains ＜Vortex＞ (face up, your turn)"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Vortex),
            "non-[WG] unaffected"
        );
        g.turn = 1; // opponent's turn — [Your Turn] only
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Vortex),
            "no ＜Vortex＞ on the opponent's turn"
        );
        // face-down copy → not live.
        g.turn = 0;
        g.players[0].security[0].faceup = false;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Vortex),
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
        g.players[0].hand = vec!["BT21-095".into()];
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
            bottom.faceup && bottom.card == "BT21-095",
            "this card is the face-up bottom security"
        );
    }

    // Q4610: an empty security stack skips the add; this card is still placed face up.
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT21-095".into()];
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
                .is_some_and(|s| s.faceup && s.card == "BT21-095")
        );
    }

    // [Security]: gated free play of a [WG] Lv≤5 Digimon from hand; a [WG] Lv.6 is NOT offered.
    #[test]
    fn security_plays_wg_le5_from_hand() {
        let reg = Registry::new(vec![&CARD, &WG5, &WG6]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, "T-WG5")); // attacker
        g.players[0].security = vec!["BT21-095".into()];
        g.players[0].hand = vec!["T-WG6".into(), "T-WG5".into()];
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
                        vec!["T-WG5".to_string()],
                        "only the [WG] Lv≤5 is offered"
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WG5")),
            "the [WG] Lv.5 entered for free"
        );
    }
    #[test]
    fn faceup_security_enables_vortex_attack_at_turn_end() {
        let reg = Registry::new(vec![&CARD, &WG5, &PLAIN]);
        for faceup in [true, false] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.players[0].security = vec![if faceup {
                SecCard::up(CARD.number.into())
            } else {
                SecCard::down(CARD.number.into())
            }];
            g.players[0].battle.push(inst(1, WG5.number));
            let mut foe = inst(2, PLAIN.number);
            foe.suspended = true;
            g.players[1].battle.push(foe);
            g.players[1].deck = vec![PLAIN.number.into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut step = e.act(Action::Pass);
            for _ in 0..20 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                step = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChooseMode { labels, .. } => {
                        assert_eq!(labels[0].en, "nothing");
                        e.answer_choice(Answer::Number(0))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected vortex decision: {other:?}"),
                };
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(e.committed().players[1].battle.is_empty(), faceup);
        }
    }
}
