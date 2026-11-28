//! EX8-071 Nightmare Soldiers（ナイトメアソルジャーズ） — Purple Option, play cost 2, [NSo].
//! [Effect]
//!   While you have no face-up security cards, you may ignore this card's color requirements.
//!   [Security] [All Turns] All of your level 4 or higher Digimon with the [NSo] trait gain
//!     ＜Scapegoat＞.
//!   [Main] Add your bottom security card to the hand. Then, place this card face up as the bottom
//!     security card.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 level 5 or lower Digimon card with the [NSo] trait from your
//!   hand without paying the cost.
//! Q&A:
//!   Q3969/Q3970 — the "no face-up security cards" waiver is met even with 0 cards in the security
//!     stack; the [Main] runs even with 0 security (add skipped, face-up placement still happens).
//!   Q3971–Q3974 — a face-up security card is a normal (revealed) security card: checks and triggers
//!     its [Security] box on a check; a shuffle flips it face-down.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_071::PLAY_GATE;

/// `color_waiver`: "while you have no face-up security cards" (own stack only; empty stack counts).
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// The `[Security][All Turns]` aura recipients: the OWNER's LEVEL-4-OR-HIGHER [NSo]-trait Digimon.
fn your_lv4_nso_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && d.is_level_at_least(4)
        && crate::card_query::catalog::ex8_071::TRAIT_EXACT_1.matches(&d)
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

/// `[Security]`: you may play 1 Lv.≤5 [NSo] Digimon from your hand without paying the cost.
fn security_play_nso(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 5)
                && crate::card_query::catalog::ex8_071::TRAIT_EXACT_1.matches(&d)
        },
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-071",
    name: "ナイトメアソルジャーズ",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::NSO],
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
                "[Security] You may play 1 level 5 or lower Digimon card with the [NSo] trait from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴に「NSo」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張擁有「NSo」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“NSo”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| security_play_nso(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(your_lv4_nso_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Scapegoat)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [NSo] Digimon (in the aura scope).
    static NSO4: CardDef = CardDef {
        number: "T-NSO4",
        name: "Nso4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A Lv.3 [NSo] Digimon — below the aura's Lv.4+ gate.
    static NSO3: CardDef = CardDef {
        number: "T-NSO3",
        name: "Nso3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A Lv.5 [NSo] Digimon for the security hand-play box.
    static NSO5: CardDef = CardDef {
        number: "T-NSO5",
        name: "Nso5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static NSO6: CardDef = CardDef {
        number: "T-NSO6",
        name: "Nso6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A Lv.4 non-[NSo] Digimon — out of scope.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fillmon Two",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &NSO4, &NSO3, &NSO5, &NSO6, &PLAIN4, &FILLER, &FILLER2,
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
        g.players[0].hand = vec!["EX8-071".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-FILL".to_string()]);
        let bottom = &c.players[0].security[0];
        assert!(bottom.faceup && bottom.card == "EX8-071");
    }

    // Empty security → add skipped, placement still happens.
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["EX8-071".into()];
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
                .is_some_and(|s| s.faceup && s.card == "EX8-071")
        );
    }

    // [Security][All Turns]: the owner's Lv.4+ [NSo] Digimon gain ＜Scapegoat＞; the Lv.3 [NSo] and a
    // non-[NSo] Lv.4 do not. REVERT-PROOF: without the persistent, nobody gains ＜Scapegoat＞.
    #[test]
    fn lv4_nso_gain_scapegoat() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].security = vec![SecCard::up(("EX8-071".to_string()).into())];
        g.players[0].battle.push(inst(1, "T-NSO4")); // Lv.4 [NSo] — in scope
        g.players[0].battle.push(inst(2, "T-NSO3")); // Lv.3 [NSo] — below the gate
        g.players[0].battle.push(inst(3, "T-PL4")); // Lv.4 non-[NSo] — out of scope
        g.turn = 0;
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Scapegoat,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Scapegoat),
            "the Lv.4 [NSo] Digimon gained ＜Scapegoat＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Scapegoat),
            "the Lv.3 [NSo] is below the Lv.4+ gate"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Scapegoat),
            "the non-[NSo] Lv.4 is out of trait scope"
        );
        // [All Turns]: live on the opponent's turn too.
        g.turn = 1;
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Scapegoat,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Scapegoat));
    }

    // [Security] box: the gated free play offers ONLY Lv.≤5 [NSo] Digimon from hand.
    #[test]
    fn security_plays_lv5_nso_from_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-NSO4"));
        g.players[1].security = vec!["EX8-071".into()];
        g.players[1].hand = vec!["T-NSO6".into(), "T-NSO5".into()];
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
                    assert_eq!(options, vec!["T-NSO5".to_string()], "only Lv.≤5 [NSo]");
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
                .any(|i| i.stack() == vec!["T-NSO5".to_string()])
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-NSO6"),
            "the Lv.6 stayed in hand"
        );
    }
}
