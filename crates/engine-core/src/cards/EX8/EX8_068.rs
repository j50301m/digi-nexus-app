//! EX8-068 Deep Savers（ディープセイバーズ） — Blue Option, play cost 2, [DS].
//! [Effect]
//!   While you have no face-up security cards, you may ignore this card's color requirements.
//!   [Security] [All Turns] While you have 1 or more memory, none of your [DS] trait Digimon can be
//!     deleted in battle.
//!   [Main] Add your bottom security card to the hand. Then, place this card face up as the bottom
//!     security card.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 level 5 or lower Digimon card with the [DS] trait from your
//!   hand without paying the cost.
//! Q&A:
//!   Q3954/Q3955 — the "no face-up security cards" waiver is met even with 0 cards in the security
//!     stack; the [Main] runs even with 0 security (the add is skipped, the face-up placement still
//!     happens).
//!   Q3956 — "1 or more memory" = the memory gauge at 1 or further to the left on YOUR side (own
//!     memory ≥ 1).
//!   Q3957/Q3958/Q3959 — a face-up security card is a normal (revealed) security card: it still
//!     checks and still triggers its [Security] box on a check.
//!   Q3961 — the [All Turns] battle-deletion immunity is live the instant you have ≥1 memory (a
//!     continuous state read), covering an in-progress battle.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_068::PLAY_GATE;

/// `color_waiver`: "while you have no face-up security cards" (own stack only; Q3954 an empty stack
/// still counts as "no face-up").
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// The `[Security][All Turns]` aura recipients: the OWNER's [DS]-trait field Digimon.
fn your_ds_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex8_068::TRAIT_EXACT_1.matches(&d)
}

/// The aura payload: "while you have 1 or more memory" gates the battle-deletion immunity. Reads only
/// static board state (own memory), never a keyword/DP, so this `DpAndKeyword` closure can't recurse.
fn ds_battle_immunity_condition(pctx: &PersistentCtx) -> bool {
    crate::memory_from(pctx.game, pctx.controller) >= 1
}

/// `[Main]`: add the bottom security card to the hand, then place this card face up at the security
/// bottom.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // §1-3-2 / Q3955: an empty security stack skips the add, never the placement.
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

/// `[Security]`: you may play 1 Lv.≤5 [DS] Digimon from your hand without paying the cost.
fn security_play_ds(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_level().matches(|l| l <= 5)
                && crate::card_query::catalog::ex8_068::TRAIT_EXACT_1.matches(&d)
        },
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-068",
    name: "ディープセイバーズ",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::DS],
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
                "[Security] You may play 1 level 5 or lower Digimon card with the [DS] trait from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、特徴に「DS」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張擁有「DS」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张拥有“DS”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| security_play_ds(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(your_ds_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: ds_battle_immunity_condition,
            grants: &[Modifier::Immune(Immunity::DeletionInBattle)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DS] Digimon (the aura recipient).
    static DS_DIGI: CardDef = CardDef {
        number: "T-DS",
        name: "Dsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A Lv.5 [DS] Digimon for the security hand-play box.
    static DS5: CardDef = CardDef {
        number: "T-DS5",
        name: "Ds5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A Lv.6 [DS] — above the security box's Lv.≤5 gate.
    static DS6: CardDef = CardDef {
        number: "T-DS6",
        name: "Ds6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A non-[DS] Digimon — out of the aura's scope.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fillmon Two",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DS_DIGI, &DS5, &DS6, &PLAIN, &FILLER, &FILLER2])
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
        g.players[0].security = vec!["T-FILL".into(), "T-FILL2".into()]; // bottom → top
        g.players[0].hand = vec!["EX8-068".into()];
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
            vec!["T-FILL".to_string()],
            "the BOTTOM security card moved to the hand"
        );
        let bottom = &c.players[0].security[0];
        assert!(
            bottom.faceup && bottom.card == "EX8-068",
            "self face up at the bottom"
        );
        let top = c.players[0].security.last().expect("top");
        assert!(
            !top.faceup && top.card == "T-FILL2",
            "top security unchanged"
        );
    }

    // §1-3-2 / Q3955: with an empty security stack the add is skipped, the placement still happens.
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["EX8-068".into()];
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
                .is_some_and(|s| s.faceup && s.card == "EX8-068")
        );
    }

    // [Security][All Turns] aura: with ≥1 memory the owner's [DS] Digimon gain DeletionInBattle
    // immunity; a non-[DS] Digimon does not. REVERT-PROOF: at 0 memory the immunity is absent.
    #[test]
    fn ds_immunity_gated_on_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].security = vec![SecCard::up(("EX8-068".to_string()).into())];
        g.players[0].battle.push(inst(1, "T-DS")); // [DS] — in scope
        g.players[0].battle.push(inst(2, "T-PLAIN")); // non-[DS] — out of scope
        g.turn = 0;
        g.memory = 2; // p0 has ≥1 memory
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "the [DS] Digimon is battle-deletion immune while you have ≥1 memory"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "a non-[DS] Digimon is out of scope"
        );
        // 0 memory (marker on the opponent's side): the aura is off.
        g.memory = -3;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "no immunity without ≥1 of YOUR memory"
        );
    }

    // The aura is live on BOTH turns ([All Turns]) — read on the opponent's turn too.
    #[test]
    fn ds_immunity_all_turns() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].security = vec![SecCard::up(("EX8-068".to_string()).into())];
        g.players[1].battle.push(inst(9, "T-DS")); // p1's [DS] Digimon
        g.turn = 0; // the opponent's (p0's) turn
        g.memory = -2; // p1 has ≥1 memory (marker on p1's side)
        assert!(
            crate::collect_modifiers(&g, &reg, 9)
                .contains(&Modifier::Immune(Immunity::DeletionInBattle)),
            "[All Turns] — the immunity is live even on the opponent's turn"
        );
    }

    // [Security] box: the gated free play offers ONLY Lv.≤5 [DS] Digimon from hand.
    #[test]
    fn security_plays_lv5_ds_from_hand() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-DS")); // a DP-bearing attacker
        g.players[1].security = vec!["EX8-068".into()]; // face-down; the check reveals it
        g.players[1].hand = vec!["T-DS6".into(), "T-DS5".into()];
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
                    assert_eq!(
                        options,
                        vec!["T-DS5".to_string()],
                        "only Lv.≤5 [DS] — the Lv.6 is not offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the you-may gate was offered");
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-DS5".to_string()]),
            "the Lv.5 [DS] entered p1's battle area for free"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-DS6"),
            "the Lv.6 stayed in hand"
        );
    }
    #[test]
    fn security_aura_prevents_losing_battle_deletion() {
        static FOE: CardDef = CardDef {
            number: "TEST-DS-FOE",
            card_type: CardType::Digimon,
            dp: CardNumber::new(15000),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DS_DIGI, &FOE]);
        for faceup in [true, false] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 2;
            g.players[0].security = vec![if faceup {
                SecCard::up(CARD.number.into())
            } else {
                SecCard::down(CARD.number.into())
            }];
            g.players[0]
                .battle
                .push(Instance::new(1, vec![DS_DIGI.number.into()]));
            let mut foe = Instance::new(2, vec![FOE.number.into()]);
            foe.suspended = true;
            g.players[1].battle.push(foe);
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(2)
                }),
                StepResult::Idle
            );
            assert_eq!(e.committed().players[0].battle.len(), usize::from(faceup));
        }
    }
}
