//! EX9-072 File Island（ファイル島） — White Option, play cost 2, [DM].
//! [Effect]
//!   While you have no face-up security cards, you can ignore this card's color requirements.
//!   {Security} [All Turns] All of your [DM] trait Digimon get +1000 DP for each of their face-down
//!     digivolution cards.
//!   [Main] Add your bottom security card to the hand. Then, place this card face up as the bottom
//!     security card.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 play cost 5 or lower card with the [DM] trait from your hand
//!   or trash without paying the cost.
//! Q&A:
//!   Q4835 — the "no face-up security cards" waiver is met even with 0 cards in the security stack.
//!   Q4836 — the [Main] runs even with 0 security cards (the add does nothing, the face-up placement
//!     still happens).
//!   Q4837/Q4838/Q4839 — a face-up security card is a normal (revealed) security card: it checks and
//!     triggers its [Security] box on a check, staying revealed.
//!   Q4840 — shuffling a security stack with face-up cards first turns them face down.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_072::PLAY_GATE;

/// `color_waiver`: "while you have no face-up security cards" (own stack only; Q4835 an empty stack
/// still counts as "no face-up").
fn no_faceup_security(pctx: &PersistentCtx) -> bool {
    pctx.game.security_face_up(pctx.controller).next().is_none()
}

/// The `{Security}[All Turns]` aura recipients: the OWNER's [DM]-trait field Digimon.
fn your_dm_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex9_072::TRAIT_EXACT_1.matches(&d)
}
/// `[Main]`: add the bottom security card to the hand, then place this card face up at the security
/// bottom.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // §1-3-2 / Q4836: an empty security stack skips the add, never the placement.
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

/// `[Security]`: you may play 1 play-cost-≤5 [DM]-trait card (any type) from your hand or trash.
fn security_play_dm(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| {
            d.is_play_cost_at_most(5)
                && crate::card_query::catalog::ex9_072::TRAIT_EXACT_1.matches(&d)
        },
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-072",
    name: "ファイル島",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::DM],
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
                "[Security] You may play 1 play cost 5 or lower card with the [DM] trait from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「DM」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「DM」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“DM”特征且登场费用不高于5的卡牌。",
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
                run: |ctx| security_play_dm(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(your_dm_digimon),
        turn: TurnScope::Always,
        apply: PersistentApply::RecipientCountedDp {
            count: |pctx| pctx.facedown_count(pctx.self_iid.as_ref()?).nonzero(),
            amount: 1000,
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [DM] Digimon (the aura recipient).
    static DM_DIGI: CardDef = CardDef {
        number: "T-DM",
        name: "Dmmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A non-[DM] Digimon — out of the aura's scope.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A play-cost-5 [DM] card for the security box.
    static DM5: CardDef = CardDef {
        number: "T-DM5",
        name: "Dm5mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    // A play-cost-6 [DM] card — above the security box's cost ≤5 gate.
    static DM6: CardDef = CardDef {
        number: "T-DM6",
        name: "Dm6mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fillmon Two",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &DM_DIGI, &PLAIN, &DM5, &DM6, &UNDER, &BIG, &FILLER, &FILLER2,
        ])
    }

    // {Security}[All Turns] aura: each of the owner's [DM] Digimon gets +1000 DP PER ITS OWN
    // face-down digivolution card; a non-[DM] Digimon gets nothing. REVERT-PROOF: a [DM] Digimon
    // with 0 face-down cards gets +0.
    #[test]
    fn dm_gets_plus_1000_per_own_facedown() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].security = vec![SecCard::up(("EX9-072".to_string()).into())];
        // A [DM] Digimon with 2 face-down cards → +2000. Another [DM] with 0 → +0. A non-[DM] → out.
        let mut dm2 = inst(1, "T-DM");
        dm2.set_facedown_digivolution(vec!["T-UND".into(), "T-UND".into()]);
        g.players[0].battle.push(dm2);
        g.players[0].battle.push(inst(2, "T-DM")); // 0 face-down → +0
        g.players[0].battle.push(inst(3, "T-PLAIN")); // non-[DM] → out of scope
        g.players[1].battle.push(inst(9, "T-DM")); // opponent's [DM] → "your" only
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "2 face-down → +2000"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 5000, "0 face-down → +0");
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 3, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            5000,
            "non-[DM] is out of scope"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 9, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 9),
            5000,
            "the opponent's [DM] gets nothing"
        );
        // [All Turns] — still live on the opponent's turn.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 2000,
            "[All Turns] on the opponent's turn too"
        );
    }

    // The aura is off while EX9-072 sits FACE DOWN in security (not a face-up {Security} zone source).
    #[test]
    fn aura_off_while_facedown_in_security() {
        let reg = registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 0;
        g.players[0].security = vec!["EX9-072".into()]; // FACE DOWN
        let mut dm = inst(1, "T-DM");
        dm.set_facedown_digivolution(vec!["T-UND".into()]);
        g.players[0].battle.push(dm);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "no buff while the source is face down in security"
        );
    }

    // [Main]: the bottom security card goes to the hand; this card lands face up at the bottom; the
    // former top card is unchanged (the ST21-15/EX8-068 cycle).
    #[test]
    fn main_cycles_bottom_security_and_places_self_faceup() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].security = vec!["T-FILL".into(), "T-FILL2".into()]; // bottom → top
        g.players[0].hand = vec!["EX9-072".into()];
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
            bottom.faceup && bottom.card == "EX9-072",
            "self face up at the bottom"
        );
        let top = c.players[0].security.last().expect("a top security card");
        assert!(
            !top.faceup && top.card == "T-FILL2",
            "the top security card is unchanged"
        );
    }

    // Q4836: with an empty security stack the [Main] still runs — the add does nothing, the face-up
    // placement still happens. (The waiver is on with 0 face-up security, so no white field card is
    // needed to use the white Option.)
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["EX9-072".into()];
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
                .is_some_and(|s| s.faceup && s.card == "EX9-072")
        );
    }

    // [Security] box: the gated free play offers ONLY play-cost-≤5 [DM] cards from hand or trash.
    #[test]
    fn security_plays_cost5_dm_from_hand_or_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BIG")); // a DP-bearing attacker
        g.players[1].security = vec!["EX9-072".into()]; // face down; the check reveals it
        g.players[1].hand = vec!["T-DM6".into()]; // cost 6 — NOT offered
        g.players[1].trash = vec!["T-DM5".into()]; // cost 5 — offered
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
                        vec!["T-DM5".to_string()],
                        "only play-cost-≤5 [DM] — the cost-6 card is not offered"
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
                .any(|i| i.stack() == vec!["T-DM5".to_string()]),
            "the cost-5 [DM] entered p1's battle area for free"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-DM6"),
            "the cost-6 stayed in hand"
        );
    }
}
