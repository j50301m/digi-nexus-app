//! BT21-033 Floramon（フローラモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Vegetation]·[WG].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.2 w/[WG] trait: Cost 0
//!         [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Avian] or [Bird] in any of
//!           its traits and 1 card with the [WG] trait among them to the hand. Return the rest to the
//!           bottom of the deck.
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)

use crate::card_query::catalog::bt21_033 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt21_033::GROUP_AVIAN_OR_BIRD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt21_033::GROUP_WG;

use crate::decision::prompt::catalog::bt21_033::REVEAL_AVIAN_PROMPT;
use crate::decision::prompt::catalog::bt21_033::REVEAL_WG_PROMPT;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A 「特徴に「鳥」を含む」, group B a card with the [WG] trait — the groups CAN
            // OVERLAP (e.g. an [Avian][WG] card), and "two DISTINCT cards" is the window's unconditional
            // cross-role exclusion.
            let avian_offsets =
                offsets_where(&|d| d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD));
            let wg_offsets =
                offsets_where(&|d| crate::card_query::catalog::bt21_033::TRAIT_EXACT_1.matches(&d));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_AVIAN_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_AVIAN_OR_BIRD.clone()),
                            eligible: joint_first_role_cands(&avian_offsets, &wg_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_WG_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_WG.clone()),
                            eligible: wg_offsets,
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
    number: "BT21-033",
    name: "フローラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[WG] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["WG"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::WG],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Avian] or [Bird] in any of its traits and 1 card with the [WG] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「鳥」を含むカード1枚と特徴に「WG」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張含有「鳥」特徵的卡片和1張擁有「WG」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“鸟”的卡牌和1张拥有“WG”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AVIAN: CardDef = CardDef {
        number: "T-AVI",
        name: "Avianmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    static WGMON: CardDef = CardDef {
        number: "T-WG",
        name: "Wgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    // An [Avian][WG] card — qualifies for BOTH groups (the overlap case).
    static AVIAN_WG: CardDef = CardDef {
        number: "T-AVWG",
        name: "AvianWgmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::AVIAN, crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECDIGI: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-033".into()];
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // Both groups present and distinct → add one of each, the third returns to deck bottom.
    #[test]
    fn adds_one_avian_and_one_wg() {
        let reg = Registry::new(vec![&CARD, &AVIAN, &WGMON, &FILL]);
        let g = game_with_deck(&["T-AVI", "T-WG", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the Avian role takes position 0, the WG role position 1.
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-AVI"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-WG"));
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string()),
            "rest to bottom"
        );
    }

    // Overlap: an [Avian][WG] card used as the Avian must NOT be re-pickable as the WG (distinct cards).
    // With only the overlap card + a filler, exactly 1 card is added.
    #[test]
    fn overlap_card_counts_once() {
        let reg = Registry::new(vec![&CARD, &AVIAN_WG, &FILL]);
        let g = game_with_deck(&["T-AVWG", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The Avian role takes the overlap card; the WG role's remaining eligible is then empty,
        // so its only legal set is the empty one. Exactly the overlap card is added.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-AVWG").count(),
            1,
            "the overlap card added once (no double-add)"
        );
    }

    // Inherited ＜Jamming＞ surfaces while Floramon is a digivolution card under a carrier.
    #[test]
    fn inherited_jamming() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &SECDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-033", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "デラモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::AVIAN, crate::TypeTrait::WG],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "ピヨモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::AVIAN],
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
        g.players[0].hand = vec!["BT21-033".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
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
            c.players[0].hand.iter().any(|x| x == "T-AON"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OVL"),
            "the overlap card is kept for (and added by) role 2"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
