//! BT23-038 FunBeemon（ファンビーモン） — Digimon / Green·Black / Lv.3 / DP 1000 / play 3 / Rookie / Virus /
//!   [Insectoid]/[X Antibody]/[Royal Base]/[CS].
//! Digivolve: Green·Black Lv.2: Cost 1. [Special Digivolution Condition] [Digivolve] Lv.2
//!   w/[Royal Base]/[CS] trait: Cost 0.
//! [Effect]
//!   {Security} [All Turns] All of your [Royal Base] trait Digimon get +1000 DP.
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Royal Base] in its text and
//!     1 card with the [CS] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5301, Q4975.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_038::GROUP_ROYAL_BASE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_038::GROUP_CS;

use crate::decision::prompt::catalog::bt23_038::REVEAL_CS;
use crate::decision::prompt::catalog::bt23_038::REVEAL_RB;

/// "All of your [Royal Base] trait Digimon" — the {Security} grant recipients (§4-3-1 top card).
fn rb_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt23_038::TRAIT_EXACT_1.matches(&d)
}

/// "a card with the [CS] trait" — any card type (Q&A trait read).
fn cs_trait_card(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt23_038::TRAIT_EXACT_2.matches(&d)
}

/// `[On Play]`: reveal 3 — add 1 [Royal Base]-in-text card + 1 [CS]-trait card (distinct offsets),
/// rest to the deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = top of deck = `Vec` tail).
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A "1 card with [Royal Base] in its text" (Q5301), group B
            // "1 card with the [CS] trait" — "two DISTINCT physical cards" is the window's unconditional
            // cross-role exclusion.
            let rb_offsets = offsets_where(|candidate| {
                crate::card_query::catalog::bt23_038::TEXT_ROYALBASE.matches(candidate)
            });
            let cs_offsets = offsets_where(cs_trait_card);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_RB.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ROYAL_BASE.clone()),
                            eligible: joint_first_role_cands(&rb_offsets, &cs_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_CS.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_CS.clone()),
                            eligible: cs_offsets,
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
pub static CARD: CardDef = CardDef {
    number: "BT23-038",
    name: "ファンビーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Royal Base]/[CS] trait: Cost 0 — two OR lines.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ローヤルベース"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::ROYAL_BASE,
        crate::TypeTrait::CS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Royal Base] in its text and 1 card with the [CS] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の「ローヤルベース」の記述があるカード1枚と特徴に「CS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「皇家基地」的卡片和1張擁有「CS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“皇家基地”的卡牌和1张拥有“CS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    persistent: &[
        // {Security} [All Turns]: +1000 to your [Royal Base] Digimon while face up in security.
        Persistent {
            active_at: ActiveAt::Security,
            scope: Scope::YourMatching(rb_field_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
        // Inherited [All Turns]: this Digimon gets +1000 DP.
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(1000)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // BT18-044 FunBeemon is on the has_royal_base_in_text allowlist — a real RB-in-text card.
    static RBTEXT: CardDef = CardDef {
        number: "BT18-044",
        name: "ファンビーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static CSCARD: CardDef = CardDef {
        number: "T-CS",
        name: "Csmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Royal Base] trait field Digimon (the {Security} grant recipient).
    static RBD: CardDef = CardDef {
        number: "T-RBD",
        name: "Rbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Top4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn x_antibody_trait_is_hyphenated_and_lines_split() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "canonical hyphenated trait"
        );
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors.len() <= 1 && r.traits.len() <= 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ローヤルベース"] && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 0)
        );
    }

    // [On Play]: reveal 3 → add the [Royal Base]-in-text card + the [CS] card, filler to the bottom.
    #[test]
    fn on_play_adds_rb_text_and_cs_card() {
        let reg = Registry::new(vec![&CARD, &RBTEXT, &CSCARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-038".into()];
        // tail = top: revealed top 3 = RBTEXT(o0), CSCARD(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-CS".into(), "BT18-044".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT18-044".to_string()),
            "the RB-in-text card added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CS".to_string()),
            "the [CS] card added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "rest to the bottom"
        );
    }

    // {Security}: face UP in security → your [Royal Base] Digimon +1000 (all turns); a non-RB
    // Digimon misses it; a face-DOWN copy grants nothing (the shuffle-off risk, #10).
    #[test]
    fn security_faceup_grants_rb_plus_1000() {
        let reg = Registry::new(vec![&CARD, &RBD, &FILL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].security = vec![SecCard::up(("BT23-038".to_string()).into())];
        g.players[0].battle.push(inst(1, &["T-RBD"]));
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000 + 1000,
            "[Royal Base] +1000 (face up)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 3000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 3000, "non-RB unaffected");
        g.turn = 1; // [All Turns]
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "+1000 on the opponent's turn too"
        );
        g.players[0].security[0].faceup = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "face down → no {{Security}} grant"
        );
    }

    // Inherited [All Turns]: the carrier gets +1000 while BT23-038 is a digivolution card.
    #[test]
    fn inherited_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &TOP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-038", "T-TOP4"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 1000,
            "inherited +1000"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "BT23-042",
            name: "ワスプモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "BT18-044",
            name: "ファンビーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::INSECTOID],
            ..CardDef::EMPTY
        };
        static FILLX: CardDef = CardDef {
            number: "T-FLX",
            name: "Fillx Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OVERLAP, &AONLY, &FILLX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].hand = vec!["BT23-038".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "BT18-044".into(), "BT23-042".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-044"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT23-042"),
            "the overlap card is kept for (and added by) role 2"
        );
    }
}
