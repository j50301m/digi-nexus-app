//! BT16-039 Pulsemon（パルスモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Vaccine / [Beastkin]/[Abadin Electronics].
//! Effect: [Special Digivolution Condition] [Digivolve] [Bibimon]: Cost 0
//!         [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Pulsemon] in its text and
//!           1 card with the [Abadin Electronics] trait among them to the hand. Return the rest to
//!           the bottom of the deck.
//! Inherited: [All Turns] While this Digimon has [Pulsemon] in its text, it gets +1000 DP.
//! Security: (none)
//! Q&A: Q2632 — if only ONE of the two categories is revealed, you still add that 1 card.
//!      Q2633 — if BOTH categories are present you MUST add as many as possible (the add is
//!              MANDATORY, not "you may decline one").

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt16_039::GROUP_PULSEMON_IN_TEXT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt16_039::GROUP_ABADIN_ELECTRONICS;

// The shared "[Pulsemon] in its text" predicates (`has_pulsemon_in_text` / `top_has_pulsemon_in_text`
// `inherited_pulsemon_condition`) live in `cards::common` — the single source for the whole
// BT16 Pulsemon line; reached here (and by every line card) via the `prelude::*` glob.

use crate::decision::prompt::catalog::bt16_039::ADD_ABADIN;
use crate::decision::prompt::catalog::bt16_039::ADD_PULSEMON;

/// A card with the [Abadin Electronics] trait (rule-trait aware via `base_traits`).
fn has_abadin(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt16_039::TRAIT_EXACT_1.matches(&def)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A a card with [Pulsemon] in its text, group B a card with the
            // [Abadin Electronics] trait — each mandatory when ≥1 present (Q2632/Q2633), and "a DISTINCT
            // card from group A's pick" is the window's unconditional cross-role exclusion. Group A is
            // pre-filtered so it can't take group B's only candidate — Pulsemon itself and most of the
            // line sit in BOTH sets, and Q2633's "add as many as possible" forces the 2-add maximum.
            let pulsemon_offsets = offsets_where(&|candidate| {
                crate::card_query::catalog::bt16_039::TEXT_PULSEMON.matches(candidate)
            });
            let abadin_offsets = offsets_where(&has_abadin);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_PULSEMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_PULSEMON_IN_TEXT.clone()),
                            eligible: joint_first_role_cands(&pulsemon_offsets, &abadin_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_ABADIN.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ABADIN_ELECTRONICS.clone()),
                            eligible: abadin_offsets,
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
    number: "BT16-039",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Bibimon]: Cost 0 — a bare `[Bibimon]`
        // (exact name, alias-aware), colour-agnostic.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ビビモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ABADIN_ELECTRONICS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Pulsemon] in its text and 1 card with the [Abadin Electronics] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の「パルスモン」の記述があるカードと特徴に「AE社」を持つカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中有記載「脈衝獸」的卡片和擁有「AE社」特徵的卡片各1張加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张记述有“脉冲兽”的卡牌和1张拥有“AE公司”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                inherited_pulsemon_condition(
                    ctx,
                    &crate::card_query::catalog::bt16_039::TEXT_PULSEMON,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PULSE_TEXT_DIGIMON: CardDef = CardDef {
        // A BT16 Pulsemon-line member whose NAME lacks "Pulsemon" but whose text references it.
        number: "BT16-043",
        name: "ランナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ABADIN_CARD: CardDef = CardDef {
        number: "T-ABA",
        name: "Abadinmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ABADIN_ELECTRONICS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 carrier to bury Pulsemon under for the inherited +1000-DP test.
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// A top that HAS [Pulsemon] in its text — §4-23-2: a Digimon's text is its top card's, so
    /// this is what makes the buried inherited box's own condition true.
    static PULSE_TOP: CardDef = CardDef {
        number: "BT16-047", // Achillesmon — on the [Pulsemon] text list, not named for it
        name: "アキレウスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn pulsemon_in_text_predicate_matches_name_and_by_number() {
        // The Pulsemon card itself (name-contains).
        assert!(crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches(&CARD));
        // A by-number family member whose name lacks "Pulsemon".
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches(&PULSE_TEXT_DIGIMON)
        );
        // A non-member.
        assert!(!crate::TextRef::test_family(crate::TextFamily::Pulsemon).matches(&FILLER));
    }

    // [On Play]: reveal 4 = Pulsemon-text + Abadin + filler×2 → add BOTH; rest to bottom.
    #[test]
    fn on_play_adds_both_categories() {
        let reg = Registry::new(vec![&CARD, &PULSE_TEXT_DIGIMON, &ABADIN_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-039".into()];
        // tail = top: revealed o0 = BT16-043 (Pulsemon-text), o1 = T-ABA, o2 = FILLER, o3 = FILLER.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-ABA".into(),
            "BT16-043".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                // ONE window: the Pulsemon-text role takes option 0, the Abadin role option 1.
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT16-043"),
            "Pulsemon-text card added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ABA"),
            "Abadin card added"
        );
    }

    // Q2633 joint satisfiability: the reveal holds a SECOND Pulsemon (in BOTH sets — it is an
    // [Abadin Electronics] card with [Pulsemon] in its text) and Runnermon (Pulsemon-text only);
    // the Abadin role has NO other candidate. LOAD-BEARING ordering: the overlap card is ON TOP,
    // so the greedy answer takes it for the text role and starves the Abadin role unless the
    // pre-filter removes it.
    #[test]
    fn overlap_prefilter_keeps_abadin_role_fillable() {
        let reg = Registry::new(vec![&CARD, &PULSE_TEXT_DIGIMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-039".into()];
        // tail = top: revealed o0 = BT16-039 (overlap), o1 = BT16-043 (text-only), o2/o3 = FILLER.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "BT16-043".into(),
            "BT16-039".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT16-043"),
            "the text-only Runnermon fills the Pulsemon-text role"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT16-039"),
            "the overlap Pulsemon is kept for (and added by) the Abadin role"
        );
    }

    // [On Play] Q2632: only the Abadin category present → add just that 1 card.
    #[test]
    fn on_play_adds_only_present_category() {
        let reg = Registry::new(vec![&CARD, &ABADIN_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-039".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-ABA".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // ONE window: the Pulsemon-text role is empty, the Abadin role takes option 0.
            r = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![], vec![0]]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ABA"),
            "Abadin card added"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count(),
            3,
            "the 3 fillers returned to the bottom"
        );
    }

    // inherited [All Turns]: the buried BT16-039's box grants +1000 DP because the TOP (BT16-047)
    // has [Pulsemon] in its text (§4-23-2).
    #[test]
    fn inherited_plus_1000_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-039", "BT16-047"]));
        // The top BT16-047 has [Pulsemon] in its text → +1000.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "4000 carrier + 1000 inherited"
        );
    }

    /// §4-23-2: with the [Pulsemon] text on the BURIED card only, it is that card's text and not
    /// the Digimon's — the inherited box's own condition is not met, so no DP is granted.
    #[test]
    fn a_buried_pulsemon_text_card_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-039", "T-CAR"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "the buried card's text is not the carrier's"
        );
    }
}
