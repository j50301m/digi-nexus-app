//! EX5-008 Firamon（ファイラモン） — Digimon / Red / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Beast]/[Light Fang].
//! Digivolve: Red·Blue Lv.3: Cost 2 (§4-24 dump row `["red","blue"]` = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Light Fang]/[Night Claw] trait: Cost 2
//!   ("/" OR → two trait lines).
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the
//!     [Light Fang] trait and 1 card with the [Night Claw] or [Galaxy] trait among them to the hand.
//!     Return the rest to the bottom of the deck.
//! [Inherited]
//!   [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex5_008::GROUP_LIGHT_FANG;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex5_008::GROUP_NIGHT_CLAW_GALAXY;

use crate::decision::prompt::catalog::ex5_008::REVEAL_LIGHT_FANG;
use crate::decision::prompt::catalog::ex5_008::REVEAL_NIGHT_CLAW_GALAXY;

/// "a card with the [Light Fang] trait".
fn light_fang_card(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex5_008::TRAIT_EXACT_1.matches(&d)
}
/// "a card with the [Night Claw] or [Galaxy] trait".
fn night_claw_or_galaxy(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex5_008::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::ex5_008::TRAIT_EXACT_3.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: reveal 3 — add 1 [Light Fang] card + 1 [Night Claw]/[Galaxy]
/// card (distinct offsets), rest to the deck bottom.
fn reveal_add_two(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Light Fang] add and the [Night Claw]/[Galaxy] add are roles
            // over the same reveal — "DISTINCT offsets" is the window's unconditional cross-role
            // exclusion.
            let lf_offsets = offsets_where(light_fang_card);
            let ncg_offsets = offsets_where(night_claw_or_galaxy);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_LIGHT_FANG.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LIGHT_FANG.clone()),
                            eligible: lf_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_NIGHT_CLAW_GALAXY.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_NIGHT_CLAW_GALAXY.clone()),
                            eligible: ncg_offsets,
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
    number: "EX5-008",
    name: "ファイラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed "Red·Blue Lv.3 cost 2" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Light Fang]/[Night Claw] trait: Cost 2 (OR → 2 lines).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::LIGHT_FANG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the [Light Fang] trait and 1 card with the [Night Claw] or [Galaxy] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「ライトファング」を持つカードと特徴に「ナイトクロウ」/「銀河型」を持つカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中擁有「光之牙」特徵的卡片和擁有「夜之爪」/「銀河型」特徵的卡片各1張加入手牌。其餘卡片放回卡組下面。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光之牙”特征的卡牌和1张拥有“夜之爪”/“银河型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_two(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_two(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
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

    static LF: CardDef = CardDef {
        number: "T-LF",
        name: "Lightファングモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    static NC: CardDef = CardDef {
        number: "T-NC",
        name: "NightClawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static GALAXY: CardDef = CardDef {
        number: "T-GX",
        name: "Galaxymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::GALAXY],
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

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ライトファング"] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ナイトクロウ"] && r.cost == 2)
        );
    }

    // [On Play]: reveal 3 → add the [Light Fang] card + the [Galaxy] card, filler to the bottom.
    #[test]
    fn on_play_adds_light_fang_and_galaxy() {
        let reg = Registry::new(vec![&CARD, &LF, &GALAXY, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-008".into()];
        // tail = top: revealed top 3 = LF(o0), GALAXY(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-GX".into(), "T-LF".into()];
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
                .any(|card| card.number() == &"T-LF".to_string()),
            "the [Light Fang] card added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GX".to_string()),
            "the [Galaxy] card added"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the filler was not added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "rest to the bottom"
        );
    }

    // A plain Red Lv.3 body: it matches ONLY the printed Red Lv.3 line, so the digivolve asks no
    // line-choice question of its own.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same reveal-3 body off a real digivolution.
    #[test]
    fn when_digivolving_adds_light_fang_and_galaxy() {
        let reg = Registry::new(vec![&CARD, &LF, &GALAXY, &FILL, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["EX5-008".into()];
        // tail = top: the §8-1-3 digivolve draw takes the last filler, then the reveal sees
        // LF(o0), GALAXY(o1), FILL(o2).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-GX".into(),
            "T-LF".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::RoleIndices(vec![vec![0], vec![1]])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LF".to_string()),
            "the [Light Fang] card added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GX".to_string()),
            "the [Galaxy] card added"
        );
        assert_eq!(c.memory, 5 - 2, "the Red Lv.3 line cost 2");
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the unchosen revealed card went to the deck BOTTOM"
        );
    }

    // Only a [Night Claw] card present in the reveal → group B fills, group A is empty.
    #[test]
    fn on_play_adds_only_night_claw_when_no_light_fang() {
        let reg = Registry::new(vec![&CARD, &NC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-008".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-NC".into()]; // top = NC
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
                .any(|card| card.number() == &"T-NC".to_string()),
            "the [Night Claw] card added"
        );
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "only 1 card added (no [Light Fang] in the reveal)"
        );
    }

    // Inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_your_turn_dp() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-008", "T-FILL"])); // Firamon buried under a Lv.3 top
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no boost on the opponent's turn"
        );
    }
}
