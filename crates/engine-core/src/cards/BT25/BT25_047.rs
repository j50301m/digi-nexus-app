//! BT25-047 Floramon（フローラモン） — Digimon / Green / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Vegetation]/[Iliad]/[TS].
//! Digivolve: Green Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Vegetation] or [Shaman] trait card and
//!     1 [TS] trait card among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited] [Your Turn] All of your Digimon get +1000 DP.
//! [Security] (none)
//! JA: 【登場時】自分のデッキの上から3枚オープンする。その中の特徴「植物型」/「神人型」を持つ
//!     カード1枚と特徴「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。
//!     【自分のターン】自分のデジモン全てをDP+1000。
//! Q&A: none (official dump 2026-05: "no official Q&A for this card").

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_047::GROUP_VEG_SHAMAN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_047::GROUP_TS;

use crate::decision::prompt::catalog::bt25_047::ADD_TS;
use crate::decision::prompt::catalog::bt25_047::ADD_VEG_SHAMAN;

/// `[On Play]`: reveal top 3 — add 1 [Vegetation]/[Shaman] card + 1 [TS] card to the hand
/// (disjoint picks), rest to the deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: group A "1 [Vegetation] or [Shaman] trait card", group B "1 [TS]
            // trait card". The pools overlap heavily (most BT25 [TS] cards carry both) — "one physical
            // card can't fill both adds" is the window's unconditional cross-role exclusion.
            let veg_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_047::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt25_047::TRAIT_EXACT_2.matches(&d)
            });
            let ts_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_047::TRAIT_EXACT_3.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_VEG_SHAMAN.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_VEG_SHAMAN.clone()),
                            eligible: joint_first_role_cands(&veg_offsets, &ts_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TS.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TS.clone()),
                            eligible: ts_offsets,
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
    number: "BT25-047",
    name: "フローラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::VEGETATION,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 [Vegetation] or [Shaman] trait card and 1 [TS] trait card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「植物型」/「神人型」を持つカード1枚と特徴「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「植物型」/「神人型」特徵的卡片和1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“植物型”/“神人型”特征的卡牌和1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
        scope: Scope::YourAll,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [Vegetation] only.
    static VEG: CardDef = CardDef {
        number: "T-VEG",
        name: "Vegmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VEGETATION],
        ..CardDef::EMPTY
    };
    // Carries BOTH [Iliad] and [TS] (the common BT25 shape) — a group-B candidate.
    static TS: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [On Play]: one [Vegetation] + one [TS] to hand, the filler to the bottom.
    #[test]
    fn on_play_adds_vegetation_and_ts() {
        let reg = Registry::new(vec![&CARD, &VEG, &TS, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-047".into()];
        // deck tail = top: reveal window (top→down) = VEG, TS, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-TS".into(), "T-VEG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseRevealedRoles { roles, .. }) => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VEG"),
            "added the [Vegetation] card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-TS"),
            "added the [TS] card"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-FILL".to_string()],
            "the rest to the bottom"
        );
    }

    // Inherited [Your Turn]: ALL your Digimon (the host included) get +1000 DP on your turn only.
    #[test]
    fn inherited_your_turn_board_dp() {
        let reg = Registry::new(vec![&CARD, &VEG, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-047", "T-VEG"])); // Floramon buried
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[1].battle.push(inst(5, &["T-FILL"]));
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "the host gets +1000"
        );
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            4000,
            "your other Digimon gets +1000"
        );
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 5, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 5),
            3000,
            "the opponent's is untouched"
        );
        g.turn = 1; // [Your Turn] only — inactive on the opponent's turn
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
        g.memory = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 3000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 3000);
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "アイギオモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::TS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "パルモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::VEGETATION],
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
        g.players[0].hand = vec!["BT25-047".into()];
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
}
