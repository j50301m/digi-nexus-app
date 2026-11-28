//! BT8-058 Agumon（アグモン） — Black Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Virus.
//! Digivolve: Black/Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Greymon] in its name and
//!         1 card with [Dragonkin] in its traits among them to your hand. Place the remaining cards
//!         at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §1-3-2.

use crate::card_query::catalog::bt8_058 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt8_058::GROUP_GREYMON_NAME;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt8_058::GROUP_DRAGONKIN_TRAIT;

use crate::decision::prompt::catalog::bt8_058::DRAGONKIN_PROMPT;
use crate::decision::prompt::catalog::bt8_058::GREYMON_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the [Greymon]-name add and the [Dragonkin]-trait add are roles over
            // the same reveal — "a dual [Greymon]+[Dragonkin] card can't fill both slots at once" is the
            // window's unconditional cross-role exclusion.
            let name_offsets = revealed_offsets_where(&revealed, |r| {
                r.matches_name(&query::NAME_CONTAINS_GREYMON)
            });
            let trait_offsets =
                revealed_offsets_where(&revealed, |r| r.matches_trait(&query::TRAIT_EXACT_2));
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: GREYMON_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GREYMON_NAME.clone()),
                            eligible: joint_first_role_cands(&name_offsets, &trait_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: DRAGONKIN_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_DRAGONKIN_TRAIT.clone()),
                            eligible: trait_offsets,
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
    number: "BT8-058",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    // Oracle: "BlackRed 0 from Lv.2" — a Lv.2 source must be black OR red (§8-1-2-1 OR), cost 0, so
    // two single-colour lines (the ST10-04 convention; `digivolve_line_ok` ANDs a line's `colors`).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Greymon] in its name and 1 card with [Dragonkin] in its traits among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「グレイモン」を含むカードと特徴に「竜人型」を持つカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「暴龍獸」的卡片和擁有「龍人型」特徵的卡片各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“暴龙兽”的卡牌和1张拥有“龙人型”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon with [Greymon] in its name, NOT [Dragonkin] (group A only).
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A [Dragonkin]-trait card, NOT named Greymon (group B only).
    static DRAGONKIN: CardDef = CardDef {
        number: "T-DRGN",
        name: "サイクロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    // A card that is BOTH a [Greymon] AND [Dragonkin] (overlaps both groups).
    static DUAL: CardDef = CardDef {
        number: "T-DUAL",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g
    }

    // [On Play]: top 4 = [Greymon, Dragonkin, Filler, Filler]. Two sequential picks add the
    // [Greymon] (name slot) and the [Dragonkin] (trait slot); the 2 fillers return to the deck bottom.
    #[test]
    fn on_play_adds_greymon_and_dragonkin() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &DRAGONKIN, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-058".into()];
        // tail = top: top4 (top→down) = GREY(o0), DRGN(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-DRGN".into(),
            "T-GREY".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // ONE window: greedy answers each role with its first still-free eligible — the name role
        // takes GREY, the trait role DRGN.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRGN".to_string())
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the 2 fillers went to the deck bottom"
        );
    }

    // Overlap: a DUAL [Greymon]+[Dragonkin] card matches BOTH slots; with a separate pure-Greymon
    // present the player adds 2 DISTINCT cards — pick the pure GREY for the name slot, then the DUAL
    // for the trait slot (the name pick's offset is excluded from the trait pick, so they stay
    // distinct). This is exactly the overlap the disjoint `ChooseGrouped` picker could not express.
    #[test]
    fn on_play_dual_match_card_in_both_slots() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &DUAL, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-058".into()];
        // top4 = GREY(o0), DUAL(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-DUAL".into(),
            "T-GREY".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the trait role's ONLY candidate is the DUAL, so the joint-satisfiability
        // pre-filter removes it from the name role (taking it there would starve the trait slot
        // of its lone card); the name role offers just the pure GREY.
        assert!(matches!(
            e.decision().map(|d| &d.kind),
            Some(DecisionKind::ChooseRevealedRoles { roles, .. })
                if roles.len() == 2
                    && roles.first().and_then(|r| r.groups.first()).map(|g| g.eligible.clone())
                        == Some(vec![0])
                    && roles.get(1).and_then(|r| r.groups.first()).map(|g| g.eligible.clone())
                        == Some(vec![1])
        ));
        // GREY (option 0) → name slot, DUAL (option 1) → trait slot.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string()),
            "the pure Greymon was added (name slot)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DUAL".to_string()),
            "the dual card was added (trait slot)"
        );
    }

    // A lone DUAL [Greymon]+[Dragonkin] card serves ONE slot and is added once (the name pick takes
    // it; the trait pick then has no DISTINCT candidate). You can't add a card you don't have twice.
    #[test]
    fn on_play_lone_dual_added_once() {
        let reg = Registry::new(vec![&CARD, &DUAL, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-058".into()];
        // top4 = DUAL(o0), FILL, FILL, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-DUAL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // ONE window: the name role takes the DUAL; the trait role is drained by that take and
        // greedy answers it empty.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-DUAL").count(),
            1,
            "the lone dual card is added exactly once (can't fill both slots)"
        );
    }

    // §1-3-2 do-what-you-can: only a [Greymon] candidate is revealed → the trait pick adds nothing;
    // the name pick resolves as a forced 1-candidate prompt.
    #[test]
    fn on_play_only_greymon_candidate() {
        let reg = Registry::new(vec![&CARD, &GREYMON, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-058".into()];
        // top4 = GREY(o0), FILL, FILL, FILL.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-GREY".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GREY".to_string())
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "the 3 fillers went to the deck bottom"
        );
    }

    // No qualifying card → both picks empty → no prompt; all 4 return to the deck bottom.
    #[test]
    fn on_play_no_candidate_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT8-058".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no eligible card ⇒ no decision"
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing added");
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "all revealed returned to the deck"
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
            name: "ウォーグレイモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::DRAGONKIN],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "グレイモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::DINOSAUR],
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
        g.players[0].hand = vec!["BT8-058".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec![
            "T-FLX".into(),
            "T-FLX".into(),
            "T-AON".into(),
            "T-OVL".into(),
        ];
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
