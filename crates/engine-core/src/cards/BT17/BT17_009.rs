//! BT17-009 Flamemon（フレイモン） — Red Digimon / Lv.3 / DP 1000 / play 3 / Hybrid / Variable / [Wizard].
//! Digivolve: Red/Purple Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hybrid] or [Ten
//!         Warriors] trait and 1 Tamer card with inherited effects among them to the hand. Return the
//!         rest to the bottom of the deck.
//! Inherited: [On Deletion] You may play 1 Tamer card with inherited effects from your hand without
//!            paying the cost.
//! Q&A:
//!   Q2715: even if only one applicable card is revealed (just a [Hybrid]/[Ten Warriors] OR just a
//!          Tamer-with-inherited), you still add that 1 card.
//!   Q2716: if BOTH a [Hybrid]/[Ten Warriors] card AND a Tamer-with-inherited are revealed, you MUST
//!          add as many as possible (you can't add only one) — each slot is mandatory when filled.
//!   Q2717: "Tamer card with inherited effects" = a Tamer with an "Inherited Effect" box in its lower
//!          text. A Tamer with only a [Security] effect in its lower text does NOT count.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_009::GROUP_HYBRID_OR_TEN_WARRIORS;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_009::GROUP_TAMER_WITH_INHERITED;

use crate::decision::prompt::catalog::bt17_009::ADD_HYBRID;
use crate::decision::prompt::catalog::bt17_009::ADD_TAMER;
use crate::decision::prompt::catalog::bt17_009::PLAY_GATE;

/// "[Hybrid] or [Ten Warriors] trait" — any card type, ANY of the two traits.
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt17_009::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt17_009::TRAIT_EXACT_2.matches(&d)
}

/// Q2717: "a Tamer card with inherited effects" = a Tamer card whose lower text has an "Inherited
/// Effect" box — i.e. it carries at least one INHERITED-scoped box (a printed `[Inherited]` effect,
/// or an inherited-scoped persistent / security-debuff / digivolve-cost grant). A Tamer with ONLY a
/// `[Security]` box (`ActiveAt::Security`) is excluded, which the `ActiveAt::Inherited`-only test
/// gives for free.
fn tamer_with_inherited(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe.
            // ONE window: slot 1 a [Hybrid]/[Ten Warriors] card (mandatory when present,
            // Q2716), slot 2 a Tamer-with-inherited (Q2717) — "a DIFFERENT revealed card" is the window's
            // unconditional cross-role exclusion.
            let hybrid_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, hybrid_or_ten_warriors);
            let tamer_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, tamer_with_inherited);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_HYBRID.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_HYBRID_OR_TEN_WARRIORS.clone()),
                            eligible: hybrid_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TAMER.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TAMER_WITH_INHERITED.clone()),
                            eligible: tamer_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |card| (tamer_with_inherited)(&card),
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT17-009",
    name: "フレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    // Printed attribute "Variable" (Frontier Hybrid) has no engine enum → `Unknown` (spirit-card convention).
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hybrid] or [Ten Warriors] trait and 1 Tamer card with inherited effects among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ハイブリッド体」/「十闘士」を持つカードと進化元効果を持つテイマーカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「混合體」/「十鬥士」特徵的卡片和持有進化元效果的馴獸師卡各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“混合体”/“十斗士”特征的卡牌和1张拥有进化源效果的驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 Tamer card with inherited effects from your hand without paying the cost.",
                "【消滅時】自分の手札から、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_D: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static TEN_WARRIORS_D: CardDef = CardDef {
        number: "T-TW",
        name: "Tenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        ..CardDef::EMPTY
    };
    // A Tamer WITH an inherited box (a [Your Turn] inherited persistent grant) → qualifies (Q2717).
    static TAMER_INHERIT: CardDef = CardDef {
        number: "T-TI",
        name: "Inheritamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    // A Tamer with ONLY a [Security] box (ActiveAt::Security) → does NOT qualify (Q2717).
    static TAMER_SECURITY: CardDef = CardDef {
        number: "T-TS",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayThisSecurityCard,
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive_grouped(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [On Play]: reveal Hybrid + Tamer-with-inherited + Plain → add the Hybrid (slot 1) + the
    // qualifying Tamer (slot 2); the Plain returns to the deck bottom.
    #[test]
    fn on_play_adds_hybrid_and_inherited_tamer() {
        let reg = Registry::new(vec![&CARD, &HYBRID_D, &TAMER_INHERIT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-009".into()];
        // top→bottom: top = last element. offsets 0/1/2 = HYB / TI / PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-TI".into(), "T-HYB".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "[Hybrid] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TI"),
            "Tamer-with-inherited added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    // Q2717: a Tamer with ONLY a [Security] box is NOT a "Tamer with inherited effects" → not added.
    #[test]
    fn on_play_excludes_security_only_tamer() {
        let reg = Registry::new(vec![&CARD, &TEN_WARRIORS_D, &TAMER_SECURITY, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-009".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-TS".into(), "T-TW".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TW"),
            "[Ten Warriors] added (slot 1)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TS"),
            "the Security-only Tamer is NOT added (Q2717)"
        );
        // The Security-only Tamer went to the deck bottom with the Plain.
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-TS"),
            "Security-only Tamer returned to deck"
        );
    }

    // Q2715: only a Tamer-with-inherited revealed (no Hybrid/Ten Warriors) → just add that 1 card.
    #[test]
    fn on_play_adds_only_the_one_present() {
        let reg = Registry::new(vec![&CARD, &TAMER_INHERIT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-009".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-TI".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TI"),
            "the lone qualifying card added"
        );
    }

    // Inherited [On Deletion]: a deleted carrier may free-play a Tamer-with-inherited from hand.
    #[test]
    fn inherited_on_deletion_plays_inherited_tamer_free() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &HOST,
            &ATTACKER,
            &TAMER_INHERIT,
            &TAMER_SECURITY,
        ]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks and deletes p0's carrier (Flamemon buried)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(on_field(1, &["BT17-009", "T-HOST"]));
        g.players[0].battle.last_mut().unwrap().suspended = true; // legal attack target
        g.players[0].hand = vec!["T-TI".into(), "T-TS".into()]; // only T-TI qualifies
        g.players[1].battle.push(on_field(2, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TI")),
            "the Tamer-with-inherited was played from hand for free on deletion"
        );
    }
}
