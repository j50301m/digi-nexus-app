//! BT25-046 Gekkomon（ゲッコーモン） — Digimon / Green / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Reptile]/[Glowing Dawn]/[BEATBREAK].
//! Digivolve: Green Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Glowing Dawn] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Glowing Dawn] trait card and 1 green
//!     [BEATBREAK] trait card among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited] ＜Piercing＞ (When this Digimon deletes your opponent's Digimon in battle while
//!   attacking, it checks security before the attack ends.)
//! [Security] (none)
//! JA: 【登場時】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つ
//!     カード1枚と特徴「ビートブレイク」を持つ緑のカード1枚を手札に加える。残りはデッキの下に戻す。
//!     ≪貫通≫
//! Q&A: none (official dump 2026-05: "no official Q&A for this card").

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_046::GROUP_GLOWING_DAWN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_046::GROUP_GREEN_BEATBREAK;

use crate::decision::prompt::catalog::bt25_046::ADD_GD;
use crate::decision::prompt::catalog::bt25_046::ADD_GREEN_BB;

/// `[On Play]`: reveal top 3 — add 1 [Glowing Dawn] card + 1 green [BEATBREAK] card to the hand
/// (disjoint picks), rest to the deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: group A "1 [Glowing Dawn] trait card", group B "1 green
            // [BEATBREAK] trait card" ("green" = the card's printed colours contain green) — "one
            // physical card can't fill both adds" is the window's unconditional cross-role exclusion.
            let gd_offsets = revealed_offsets_where(&reveal, |argument_0| {
                glowing_dawn(
                    argument_0,
                    &crate::card_query::catalog::bt25_046::TRAIT_EXACT_2,
                )
            });
            let bb_offsets = revealed_offsets_where(&reveal, |d| {
                d.printed_colors().contains(&Color::Green)
                    && beatbreak(d, &crate::card_query::catalog::bt25_046::TRAIT_EXACT_1)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_GD.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GLOWING_DAWN.clone()),
                            eligible: joint_first_role_cands(&gd_offsets, &bb_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_GREEN_BB.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GREEN_BEATBREAK.clone()),
                            eligible: bb_offsets,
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
    number: "BT25-046",
    name: "ゲッコーモン",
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
        // [Special Digivolution Condition] Lv.2 w/[Glowing Dawn] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["グローイングドーン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::REPTILE,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 [Glowing Dawn] trait card and 1 green [BEATBREAK] trait card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つカード1枚と特徴「ビートブレイク」を持つ緑のカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「灼熱黎明」特徵的卡片和1張擁有「覺醒節拍」特徵綠色的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光辉黎明”特征的卡牌和1张拥有“觉醒节拍”特征的绿色卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [Glowing Dawn] only.
    static GD: CardDef = CardDef {
        number: "T-GD",
        name: "Dawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // Green [BEATBREAK] only.
    static GBB: CardDef = CardDef {
        number: "T-GBB",
        name: "Beatmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEATBREAK],
        ..CardDef::EMPTY
    };
    // A YELLOW [BEATBREAK] card — has the trait but not the colour: never a group-B candidate.
    static YBB: CardDef = CardDef {
        number: "T-YBB",
        name: "Yellowbeatmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEATBREAK],
        ..CardDef::EMPTY
    };
    // Matches BOTH filters (green + Glowing Dawn + BEATBREAK) — may fill only ONE slot.
    static BOTH: CardDef = CardDef {
        number: "T-BOTH",
        name: "Bothmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GLOWING_DAWN, crate::TypeTrait::BEATBREAK],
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

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    fn resolve_all(e: &mut Engine, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        r
    }

    // [On Play]: one [Glowing Dawn] + one green [BEATBREAK] to hand, the yellow [BEATBREAK]
    // (wrong colour) stays and goes to the bottom.
    #[test]
    fn on_play_adds_gd_and_green_beatbreak() {
        let reg = Registry::new(vec![&CARD, &GD, &GBB, &YBB, &FILL, &BOTH]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-046".into()];
        // deck tail = top: reveal window (top→down) = GD, GBB, YBB.
        g.players[0].deck = vec!["T-YBB".into(), "T-GBB".into(), "T-GD".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(resolve_all(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GD"),
            "added the [Glowing Dawn] card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-GBB"),
            "added the green [BEATBREAK]"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-YBB".to_string()],
            "the yellow [BEATBREAK] is not a group-B candidate — to the bottom"
        );
    }

    // A single card matching BOTH filters fills only ONE slot: picked for group A, it is no
    // longer eligible for group B (disjoint offsets), so only 1 card is added.
    #[test]
    fn one_card_cannot_fill_both_slots() {
        let reg = Registry::new(vec![&CARD, &GD, &GBB, &YBB, &FILL, &BOTH]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-046".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-BOTH".into()];
        let mut e = Engine::new(g, &reg);
        let r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(resolve_all(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-BOTH".to_string()],
            "exactly one add — the dual-match card can't fill both slots"
        );
        assert_eq!(c.players[0].deck.len(), 2, "the fillers went to the bottom");
    }

    // Inherited ＜Piercing＞: live while Gekkomon is a digivolution card, absent on a bare host.
    #[test]
    fn inherited_piercing_grant() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT25-046".into(), "T-FILL".into()]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the buried Gekkomon grants ＜Piercing＞ to its host"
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
            name: "ゲッコーモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[
                crate::TypeTrait::REPTILE,
                crate::TypeTrait::GLOWING_DAWN,
                crate::TypeTrait::BEATBREAK,
            ],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "Armaliza Test",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::GLOWING_DAWN],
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
        g.players[0].hand = vec!["BT25-046".into()];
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
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
