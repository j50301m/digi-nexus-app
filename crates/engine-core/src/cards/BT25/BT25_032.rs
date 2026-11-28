//! BT25-032 Liollmon（レオルモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine /
//!   [Holy Beast]/[Glowing Dawn]/[BEATBREAK].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[Glowing Dawn] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Glowing Dawn] trait card and 1 yellow
//!     [BEATBREAK] trait card among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! Security: (none)
//! (ja) 【登場時】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つ
//!   カード1枚と特徴「ビートブレイク」を持つ黄のカード1枚を手札に加える。残りはデッキの下に戻す。
//!   [Inherited] ≪防壁≫

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_032::GROUP_GLOWING_DAWN;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_032::GROUP_YELLOW_BEATBREAK;

use crate::decision::prompt::catalog::bt25_032::ADD_GLOWING_DAWN;
use crate::decision::prompt::catalog::bt25_032::ADD_YELLOW_BEATBREAK;

/// `[On Play]`: reveal 3; add 1 [Glowing Dawn] card + 1 yellow [BEATBREAK] card; rest to the
/// deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = deck top = `Vec` tail).
            // ONE window: group A "1 [Glowing Dawn] trait card" (any card type), group B
            // "1 yellow [BEATBREAK] trait card" — printed colours (off-field read). The groups can
            // OVERLAP (this very card is both) — "the two adds are distinct" is the window's
            // unconditional cross-role exclusion.
            let gd_offsets = revealed_offsets_where(&reveal, |argument_0| {
                glowing_dawn(
                    argument_0,
                    &crate::card_query::catalog::bt25_032::TRAIT_EXACT_2,
                )
            });
            let bb_offsets = revealed_offsets_where(&reveal, |d| {
                d.printed_colors().contains(&Color::Yellow)
                    && crate::card_query::catalog::bt25_032::TRAIT_EXACT_1.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_GLOWING_DAWN.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GLOWING_DAWN.clone()),
                            eligible: joint_first_role_cands(&gd_offsets, &bb_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_YELLOW_BEATBREAK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_BEATBREAK.clone()),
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
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-032",
    name: "レオルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Glowing Dawn] trait: Cost 0 (colour-free).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["グローイングドーン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 [Glowing Dawn] trait card and 1 yellow [BEATBREAK] trait card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「グローイングドーン」を持つカード1枚と特徴「ビートブレイク」を持つ黄のカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「灼熱黎明」特徵的卡片和1張擁有「覺醒節拍」特徵黃色的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光辉黎明”特征的卡牌和1张拥有“觉醒节拍”特征的黄色卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (BT15-037 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GD: CardDef = CardDef {
        number: "T-GD",
        name: "Dawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    static YBB: CardDef = CardDef {
        number: "T-YBB",
        name: "Yellowbeatmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEATBREAK],
        ..CardDef::EMPTY
    };
    // A BLUE [BEATBREAK] card — fails group B's colour conjunction.
    static BBB: CardDef = CardDef {
        number: "T-BBB",
        name: "Bluebeatmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEATBREAK],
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

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    // Main line: revealed [GD, YBB, BBB] — the blue BEATBREAK fails group B's colour test, so
    // its eligible set is exactly the yellow one; both adds land, the blue card goes to the
    // bottom.
    #[test]
    fn on_play_adds_gd_and_yellow_beatbreak_only() {
        let reg = Registry::new(vec![&CARD, &GD, &YBB, &BBB, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-032".into()];
        // Deck tail = top: revealed offsets 0=GD, 1=YBB, 2=BBB.
        g.players[0].deck = vec!["T-BBB".into(), "T-YBB".into(), "T-GD".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("merged reveal window");
        let DecisionKind::ChooseRevealedRoles { roles, .. } = d.kind.selection_kind().clone()
        else {
            panic!("expected the merged reveal window");
        };
        assert_eq!(
            roles.first().map(|r| r.label.clone()),
            Some(ADD_GLOWING_DAWN.text().clone())
        );
        // Group B: ONLY the yellow BEATBREAK is eligible (the blue one fails the colour test).
        assert_eq!(
            roles.get(1).map(|r| r.label.clone()),
            Some(ADD_YELLOW_BEATBREAK.text().clone())
        );
        assert_eq!(
            roles
                .get(1)
                .and_then(|r| r.groups.first())
                .map(|g| g.eligible.clone()),
            Some(vec![1]),
            "the blue [BEATBREAK] is not eligible"
        );
        // Greedy = the old serial picks: GD takes offset 0, the yellow BEATBREAK offset 1.
        assert_eq!(
            e.answer_choice(greedy_role_answer(&roles)),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|h| h == "T-GD"));
        assert!(c.players[0].hand.iter().any(|h| h == "T-YBB"));
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-BBB"),
            "the blue BEATBREAK went to the deck bottom"
        );
    }

    // Overlap: a Glowing Dawn + yellow BEATBREAK card (this very card) taken for group A is not
    // offered again for group B.
    #[test]
    fn on_play_overlap_card_serves_only_one_group() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-032".into()];
        // Revealed: another copy of BT25-032 (both Glowing Dawn AND yellow BEATBREAK) + fillers.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "BT25-032".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("merged reveal window");
        let DecisionKind::ChooseRevealedRoles { roles, .. } = d.kind.selection_kind().clone()
        else {
            panic!("expected the merged reveal window");
        };
        assert_eq!(
            roles.first().map(|r| r.label.clone()),
            Some(ADD_GLOWING_DAWN.text().clone())
        );
        // Taking it for group A drains group B — greedy leaves the second role empty.
        assert_eq!(
            resume_with_reveal_order(&mut e, greedy_role_answer(&roles)),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["BT25-032".to_string()]);
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the two fillers went to the bottom"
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
            name: "レオルモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[
                crate::TypeTrait::HOLY_BEAST,
                crate::TypeTrait::GLOWING_DAWN,
                crate::TypeTrait::BEATBREAK,
            ],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "クーガモン Test",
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
        g.players[0].hand = vec!["BT25-032".into()];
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
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
