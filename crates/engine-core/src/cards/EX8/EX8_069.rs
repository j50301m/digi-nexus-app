//! EX8-069 Nature Spirits（ネイチャースピリッツ） — Green Option, play cost 2, [NSp].
//! [Effect]
//!   While you have no face-up security cards, you may ignore this card's color requirements.
//!   [Security] [All Turns] All of your Digimon with the [NSp] trait gain ＜Alliance＞.
//!   [Main] Add your bottom security card to the hand. Then, place this card face up as the bottom
//!     security card.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 level 5 or lower Digimon card with the [NSp] trait from your
//!   hand without paying the cost.
//! Q&A:
//!   Q3962/Q3963 — the "no face-up security cards" waiver is met even with 0 cards in the security
//!     stack; the [Main] runs even with 0 security (add skipped, face-up placement still happens).
//!   Q3964–Q3967 — a face-up security card is a normal (revealed) security card: checks and triggers
//!     its [Security] box on a check; a shuffle flips it face-down.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_069::PLAY_GATE;

/// `color_waiver`: "while you have no face-up security cards" (own stack only; empty stack counts).
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// The `[Security][All Turns]` aura recipients: the OWNER's [NSp]-trait field Digimon.
fn your_nsp_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex8_069::TRAIT_EXACT_1.matches(&d)
}

/// `[Main]`: add the bottom security card to the hand, then place this card face up at the bottom.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) > 0 {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![0],
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurityBottom);
    Ok(Outcome::Sequence(ops))
}

/// `[Security]`: you may play 1 Lv.≤5 [NSp] Digimon from your hand without paying the cost.
fn security_play_nsp(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 5)
                && crate::card_query::catalog::ex8_069::TRAIT_EXACT_1.matches(&d)
        },
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-069",
    name: "ネイチャースピリッツ",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::NSP],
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
                "[Security] You may play 1 level 5 or lower Digimon card with the [NSp] trait from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴に「NSp」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張擁有「NSp」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“NSp”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| security_play_nsp(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(your_nsp_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [NSp] Digimon (the aura recipient).
    static NSP_DIGI: CardDef = CardDef {
        number: "T-NSP",
        name: "Nspmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static NSP5: CardDef = CardDef {
        number: "T-NSP5",
        name: "Nsp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static NSP6: CardDef = CardDef {
        number: "T-NSP6",
        name: "Nsp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fillmon Two",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &NSP_DIGI, &NSP5, &NSP6, &PLAIN, &FILLER, &FILLER2,
        ])
    }

    // [Main]: the bottom security card goes to hand; this card lands face up at the bottom.
    #[test]
    fn main_cycles_bottom_security() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].security = vec!["T-FILL".into(), "T-FILL2".into()];
        g.players[0].hand = vec!["EX8-069".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "bottom card to hand"
        );
        let bottom = &c.players[0].security[0];
        assert!(
            bottom.faceup && bottom.card == "EX8-069",
            "self face up at the bottom"
        );
    }

    // §1-3-2 / Q3963: empty security → add skipped, placement still happens.
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["EX8-069".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty());
        assert!(
            c.players[0]
                .security
                .first()
                .is_some_and(|s| s.faceup && s.card == "EX8-069")
        );
    }

    // [Security][All Turns]: the owner's [NSp] Digimon gain ＜Alliance＞; a non-[NSp] does not.
    // REVERT-PROOF: without the persistent, the [NSp] Digimon has no ＜Alliance＞.
    #[test]
    fn nsp_digimon_gain_alliance() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].security = vec![SecCard::up(("EX8-069".to_string()).into())];
        g.players[0].battle.push(inst(1, "T-NSP")); // [NSp] — in scope
        g.players[0].battle.push(inst(2, "T-PLAIN")); // non-[NSp] — out of scope
        g.turn = 0;
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Alliance,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "the [NSp] Digimon gained ＜Alliance＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Alliance),
            "a non-[NSp] Digimon does not"
        );
        // [All Turns]: live on the opponent's turn too.
        g.turn = 1;
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Alliance),
            "＜Alliance＞ persists on the opponent's turn"
        );
    }

    // [Security] box: the gated free play offers ONLY Lv.≤5 [NSp] Digimon from hand.
    #[test]
    fn security_plays_lv5_nsp_from_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-NSP"));
        g.players[1].security = vec!["EX8-069".into()];
        g.players[1].hand = vec!["T-NSP6".into(), "T-NSP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            if crate::card_test_choices::has_offered_selection(&e) {
                assert_eq!(
                    d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref()),
                    Some(PLAY_GATE.text())
                );
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(d.prompt.label.as_ref(), Some(PLAY_GATE.text()));
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-NSP5".to_string()], "only Lv.≤5 [NSp]");
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-NSP5".to_string()])
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-NSP6"),
            "the Lv.6 stayed in hand"
        );
    }
}
