//! ST21-15 Gennai's House（ゲンナイの家） — White Option, play cost 2, [ADVENTURE].
//! Effect: While you have no face-up [Gennai's House] security cards, you can ignore this
//!         card's color requirements.
//!         {Security} [Your Turn] All of your level 3 or higher Digimon get +3000 DP.
//!         [Main] Add your bottom security card to the hand. Then, place this card face up as
//!         the bottom security card.
//! Inherited: (none)
//! Security: [Security] You may play 1 level 3 Digimon card from your trash without paying
//!           the cost.

use crate::card_query::catalog::st21_15 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_15::LV3_GATE;

/// "While you have no face-up [Gennai's House] security cards" (own stack only).
fn no_faceup_gennais_house(pctx: &PersistentCtx) -> bool {
    !pctx.game.security_face_up(pctx.controller).any(|(_, c)| {
        pctx.registry
            .get(c)
            .is_some_and(|d| query::PRINTED_1.matches(&d))
    })
}

/// "All of your level 3 or higher Digimon" — the recipient's top card (§4-3-1 incl. egg).
fn your_lv3_plus_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.is_level_at_least(3)
}

/// `[Main]`: bottom security card to hand, then this card face up at the security BOTTOM.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // §1-3-2 do-what-you-can: an empty security stack skips the add, never the placement.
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

/// `[Security]`: "You may play 1 level 3 Digimon card from your trash without paying the cost."
fn security_play_lv3_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        // Level EXACTLY 3 (JA「Lv.3のデジモンカード」), not "3 or lower".
        |d| d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(3),
        &LV3_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST21-15",
    name: "ゲンナイの家",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::ADVENTURE],
    color_waiver: Some(no_faceup_gennais_house),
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
                "[Security] You may play 1 level 3 Digimon card from your trash without paying the cost.",
                "【セキュリティ】自分のトラッシュから、Lv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方廢卡區中，1張Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张Lv.3的数码宝贝卡牌。",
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
                run: |ctx| security_play_lv3_from_trash(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(your_lv3_plus_digimon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3D: CardDef = CardDef {
        number: "T-LV3D",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Lv.4: above the security box's EXACT level 3 — must not be offered there.
    static LV4D: CardDef = CardDef {
        number: "T-LV4D",
        name: "Fourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Lv.2: below the {Security} persistent's Lv.3+ scope.
    static LV2: CardDef = CardDef {
        number: "T-LV2",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fillmon Two",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &LV3D, &LV4D, &LV2, &BIG, &FILLER, &FILLER2])
    }

    // [Main]: the BOTTOM security card (index 0) goes to the hand; this card lands face up
    // at the BOTTOM (position 0) — the former top card stays the top, untouched.
    #[test]
    fn main_cycles_bottom_security_and_places_self_faceup_at_bottom() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // Vec order = bottom → top: T-FILL is the bottom card, T-FILL2 the top.
        g.players[0].security = vec!["T-FILL".into(), "T-FILL2".into()];
        g.players[0].hand = vec!["ST21-15".into()];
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
        assert_eq!(c.players[0].security.len(), 2);
        let bottom = &c.players[0].security[0];
        assert!(
            bottom.faceup && bottom.card == "ST21-15",
            "this card lies face up as the BOTTOM security card"
        );
        let top = c.players[0].security.last().expect("a top security card");
        assert!(
            !top.faceup && top.card == "T-FILL2",
            "the top security card is unchanged"
        );
    }

    // §1-3-2 do-what-you-can: with an empty security stack the add does nothing, but the
    // face-up bottom placement still happens.
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST21-15".into()];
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
        assert_eq!(c.players[0].security.len(), 1);
        assert!(
            c.players[0]
                .security
                .first()
                .is_some_and(|s| s.faceup && s.card == "ST21-15")
        );
    }

    // The waiver lapses once a face-up copy sits in security: the first use (no face-up
    // copy → waiver on, no white field card needed) places one face up; a second copy then
    // can't be used (waiver off, the White colour requirement stands).
    #[test]
    fn faceup_copy_placed_by_the_main_blocks_a_second_copy() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST21-15".into(), "ST21-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3, "the first use went through");
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the second use was a no-op");
        assert_eq!(c.memory, 3, "nothing paid for it");
        assert_eq!(c.players[0].security.len(), 1, "only the first copy placed");
    }

    // The {Security} zone persistent: +3000 to the OWNER's Lv.3+ Digimon, ONLY on the
    // owner's turn — Lv.2, the opponent's Digimon, and the opponent's turn all miss it.
    #[test]
    fn security_persistent_buffs_own_lv3_plus_on_your_turn_only() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].security = vec![SecCard::up(("ST21-15".to_string()).into())];
        g.players[0].battle.push(inst(1, "T-LV3D")); // Lv.3 — in scope
        g.players[0].battle.push(inst(2, "T-LV2")); // Lv.2 — out of scope
        g.players[1].battle.push(inst(9, "T-LV3D")); // the opponent's Lv.3 — "your" only
        g.turn = 0; // the security owner's turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "Lv.3 gets +3000");
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            1000,
            "Lv.2 is out of scope"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 9, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 9),
            3000,
            "the opponent's Lv.3 gets nothing"
        );
        g.turn = 1; // [Your Turn] only — off on the opponent's turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no buff on the opponent's turn"
        );
    }

    // The buff lapses once the face-up card leaves the stack — here via a §13 security
    // check (empty trash → its [Security] box asks nothing, and it is trashed).
    #[test]
    fn zone_persistent_stops_after_checked_away() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BIG"));
        g.players[1].battle.push(inst(9, "T-LV3D"));
        g.players[1].security = vec![SecCard::up(("ST21-15".to_string()).into())];
        // Live while face up — read on the OWNER's (p1's) turn.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 9, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 9),
            6000,
            "live before the check"
        );
        g.turn = 0; // back to p0 for the attack
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "empty trash → the [Security] box asks nothing"
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty());
        assert!(c.players[1].trash.iter().any(|x| x == "ST21-15"));
        // Re-read on the owner's turn: the card left security, so the buff lapsed.
        let mut after = c.clone();
        after.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&after, &reg, 9, 3000);
        assert_eq!(
            crate::effective_dp(&after, &reg, 9),
            3000,
            "the buff lapsed with the card"
        );
    }

    // [Security]: the gated optional free play offers ONLY level-exactly-3 Digimon cards
    // from the trash (the Lv.4 is not offered) and plays the chosen one for free.
    #[test]
    fn security_box_plays_a_lv3_from_trash_lv4_not_offered() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BIG"));
        g.players[1].security = vec!["ST21-15".into()]; // face-down is fine — the check reveals it
        g.players[1].trash = vec!["T-LV4D".into(), "T-LV3D".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            assert_eq!(d.chooser, 1, "the security owner decides");
            let label = d.prompt.label.clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                assert_eq!(
                    e.decision()
                        .unwrap()
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(label.as_ref()),
                    Some(LV3_GATE.text())
                );
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(label.as_ref(), Some(LV3_GATE.text()));
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-LV3D".to_string()],
                        "level EXACTLY 3 — the Lv.4 card is not offered"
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
                .any(|i| i.stack() == vec!["T-LV3D".to_string()]),
            "the Lv.3 entered p1's battle area for free"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-LV4D"),
            "the Lv.4 stayed in the trash"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "ST21-15"));
    }
}
