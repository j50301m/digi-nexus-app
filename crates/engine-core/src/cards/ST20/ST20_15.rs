//! ST20-15 Island of Adventure（冒険の島） — White Option, play cost 2, [ADVENTURE].
//! Effect: While you have no face-up [Island of Adventure] security cards, you can ignore this
//!         card's color requirements.
//!         {Security} [All Turns] All of your level 3 or higher Digimon get +2000 DP.
//!         [Main] Add your top security card to the hand. Then, place this card face up as the
//!         top security card.
//! Inherited: (none)
//! Security: [Security] You may play 1 Tamer card from your hand without paying the cost.

use crate::card_query::catalog::st20_15 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st20_15::TAMER_GATE;

/// "While you have no face-up [Island of Adventure] security cards" (own stack only).
fn no_faceup_island(pctx: &PersistentCtx) -> bool {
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

/// `[Main]`: top security card to hand, then this card face up on top of security.
fn main_cycle(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // §1-3-2 do-what-you-can: an empty security stack skips the add, never the placement.
    if let Some(top) = ctx.game.security_len(ctx.controller).checked_sub(1) {
        ops.push(Op::MoveToHand {
            player: ctx.controller,
            zone: CardZone::Security,
            indices: vec![top],
        });
    }
    ops.push(Op::PlaceThisCardFaceUpOnSecurity);
    Ok(Outcome::Sequence(ops))
}

/// `[Security]`: "You may play 1 Tamer card from your hand without paying the cost."
fn security_play_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |d| d.printed_card_type() == CardType::Tamer,
        &TAMER_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST20-15",
    name: "冒険の島",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::ADVENTURE],
    color_waiver: Some(no_faceup_island),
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
                "[Main] Add your top security card to the hand. Then, place this card face up as the top security card.",
                "【メイン】自分のセキュリティを上から1枚手札に加える。その後、このカードをセキュリティの上に表向きで置く。",
                "【主要】從我方安全區最上面將1張卡片加入手牌。之後，將這張卡片正面朝上放置在我方安全區上面。",
                "【主要】将我方安防区最上方的1张卡牌加入手牌。此后，将此卡牌正面朝上置于安防区最上方。",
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
                "[Security] You may play 1 Tamer card from your hand without paying the cost.",
                "【セキュリティ】自分の手札から、テイマーカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌中，1張馴獸師卡不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌中，不支付费用登场1张驯兽师卡牌。",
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
                run: |ctx| security_play_tamer(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Security,
        scope: Scope::YourMatching(your_lv3_plus_digimon),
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

    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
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
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Some Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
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

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ADV3, &LV2, &TAMER, &BIG, &FILLER])
    }

    // The waiver (no white field card, no face-up copy) lets the use through; the [Main]
    // moves the top security card to the hand and lands this card FACE UP on top — whose
    // {Security} persistent then buffs the owner's Lv.3+ Digimon only.
    #[test]
    fn main_cycles_top_security_places_self_faceup_and_buffs_lv3_plus() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-ADV3")); // Lv.3 — gains +2000
        g.players[0].battle.push(inst(2, "T-LV2")); // Lv.2 — out of scope
        g.players[1].battle.push(inst(9, "T-ADV3")); // opponent's Lv.3 — "your" only
        g.players[0].security = vec!["T-FILL".into()]; // face-down → never blocks the waiver
        g.players[0].hand = vec!["ST20-15".into()];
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
            "the former top security card moved to the hand"
        );
        assert_eq!(c.players[0].security.len(), 1);
        let top = c.players[0].security.last().expect("a top security card");
        assert!(
            top.faceup && top.card == "ST20-15",
            "this card lies face up as the top security card"
        );
        // The {Security} zone persistent is now live on the OWNER's Lv.3+ Digimon only.
        assert_eq!(crate::effective_dp(c, &reg, 1), 4000, "Lv.3 gets +2000");
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            1000,
            "Lv.2 is out of scope"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            2000,
            "the opponent's Lv.3 gets nothing"
        );
    }

    // §1-3-2 do-what-you-can: with an empty security stack the add does nothing, but the
    // face-up placement still happens.
    #[test]
    fn main_with_empty_security_still_places_faceup() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST20-15".into()];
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
                .last()
                .is_some_and(|s| s.faceup && s.card == "ST20-15")
        );
    }

    // A FACE-UP copy in the controller's own security blocks the waiver — with no white
    // field card the colour requirement stands and the use is a no-op.
    #[test]
    fn faceup_copy_blocks_the_waiver() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-ADV3")); // red — never satisfies White
        g.players[0].security = vec![SecCard::up(("ST20-15".to_string()).into())];
        g.players[0].hand = vec!["ST20-15".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "the use was a no-op");
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // The {Security} buff lapses once the face-up card leaves the stack — here via a §13
    // security check (the card is revealed, its [Security] runs with no Tamer in hand →
    // nothing, and it is trashed).
    #[test]
    fn zone_persistent_stops_after_checked_away() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BIG"));
        g.players[1].battle.push(inst(9, "T-ADV3"));
        g.players[1].security = vec![SecCard::up(("ST20-15".to_string()).into())];
        assert_eq!(
            crate::effective_dp(&g, &reg, 9),
            4000,
            "the face-up card buffs its owner's Lv.3 before the check"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no Tamer in hand → the [Security] box asks nothing"
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty());
        assert!(c.players[1].trash.iter().any(|x| x == "ST20-15"));
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            2000,
            "the buff lapsed with the card"
        );
    }

    // [Security]: the gated optional free Tamer play from hand (yes → labeled pick → played).
    #[test]
    fn security_box_plays_a_tamer_for_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BIG"));
        g.players[1].security = vec!["ST20-15".into()]; // face-down is fine — the check reveals it
        g.players[1].hand = vec!["T-TAM".into()];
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
                    Some(TAMER_GATE.text())
                );
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(label.as_ref(), Some(TAMER_GATE.text()));
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack() == vec!["T-TAM".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].trash.iter().any(|x| x == "ST20-15"));
        assert!(c.players[1].hand.is_empty());
    }
}
