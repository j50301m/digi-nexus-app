//! EX6-047 Boogiemon（ブギーモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / Champion / Virus / [Wizard].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Fallen Angel] or [Demon Lord]
//!     trait and 1 purple Option card among them to the hand. Return the rest to the bottom of the
//!     deck. If you added cards, trash 1 card in your hand.
//! [Inherited]
//!   [All Turns] While your opponent has 6 or fewer cards in their hand, this Digimon gets +1000 DP.
//! [Security] (none)
//! Q&A: Q3778 — even if only one of the two categories is revealed, you still add that one. Q3779 — if
//!   BOTH categories are revealed you MUST add both (add as many cards as possible; you can't decline
//!   an available add). Q3780 — even when you add TWO cards, you only trash ONE card in your hand.

use crate::card_query::catalog::ex6_047 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_047::GROUP_FALLEN_OR_DEMON_LORD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_047::GROUP_PURPLE_OPTION;

use crate::decision::prompt::catalog::ex6_047::ADD_FALLEN;
use crate::decision::prompt::catalog::ex6_047::ADD_OPTION;
use crate::decision::prompt::catalog::ex6_047::TRASH_PICK;

/// Category 1: effective traits contain [Fallen Angel] or [Demon Lord].
fn is_fallen_or_demonlord(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_FALLEN_ANGEL) || r.matches_trait(&query::TRAIT_EXACT_2)
}

/// Category 2: a PURPLE Option card.
fn is_purple_option(r: &RevealedCard) -> bool {
    r.is_option_card() && r.option_has_color(Color::Purple)
}

/// `[On Play]`: reveal top 3, add 1 Fallen-Angel/Demon-Lord card AND 1 purple Option (each mandatory
/// when present, one physical card counted once), rest to deck bottom; then, if any card was added,
/// trash 1 card in your hand.
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        route_reveal,
    ))
}

fn route_reveal(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());
    // Each physical card can fill only one reveal role.
    let fallen_offsets = revealed_offsets_where(&revealed, is_fallen_or_demonlord);
    let option_offsets = revealed_offsets_where(&revealed, is_purple_option);
    let sets = ctx.pick_roles_from_revealed_prompt(
        &revealed,
        vec![
            RevealRoleSpec {
                label: ADD_FALLEN.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_FALLEN_OR_DEMON_LORD.clone()),
                    eligible: fallen_offsets,
                    min: 1,
                    max: 1,
                }],
            },
            RevealRoleSpec {
                label: ADD_OPTION.clone(),
                groups: vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_PURPLE_OPTION.clone()),
                    eligible: option_offsets,
                    min: 1,
                    max: 1,
                }],
            },
        ],
        &REVEAL_ROLES_WINDOW,
    )?;
    let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
    to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
    Ok(Outcome::then_sequence(
        vec![Op::RouteRevealed {
            batch,
            routes: vec![RevealRoute::Hand(to_hand_offsets)],
            rest: RevealRemainder::DeckBottom,
        }],
        |ctx, applied| {
            if applied.revealed_to_hand(0) == 0 {
                return Ok(Outcome::Nothing);
            }
            Ok(ctx
                .pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &TRASH_PICK)?
                .first()
                .map_or(Outcome::Nothing, |&index| {
                    Outcome::Sequence(vec![Op::TrashFromHand {
                        player: ctx.controller,
                        indices: vec![index],
                    }])
                }))
        },
    ))
}

/// Inherited `[All Turns]`: +1000 DP while the opponent has ≤6 cards in hand.
fn inherited_opp_hand_dp_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.hand_len(opp) <= 6
}

pub static CARD: CardDef = CardDef {
    number: "EX6-047",
    name: "ブギーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Fallen Angel] or [Demon Lord] trait and 1 purple Option card among them to the hand. Return the rest to the bottom of the deck. If you added cards, trash 1 card in your hand.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「堕天使型」/「魔王型」を持つカードと紫のオプションカード1枚ずつを手札に加える。残りはデッキの下に戻す。加えたなら、自分の手札を1枚破棄する。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「墮天使型」/「魔王型」特徵的卡片和紫色行動卡各1張加入手牌。其餘卡片放回卡組下面。若有加入手牌，廢除我方手牌1張。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“堕天使型”/“魔王型”特征的卡牌和1张紫色选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。若加入了手牌，则丢弃我方的1张手牌。",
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
            condition: inherited_opp_hand_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FALLEN: CardDef = CardDef {
        number: "T-FALLEN",
        name: "Fallenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static POPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Purpleoption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 top so Boogiemon's INHERITED [All Turns] +DP is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // Q3779/Q3780: [On Play] with BOTH categories present → add BOTH; then trash exactly 1 hand card.
    #[test]
    fn on_play_adds_both_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &FALLEN, &POPT, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-047".into(), "T-PLAIN".into()]; // Boogiemon + 1 fodder
        g.players[0].deck = vec![
            "T-PLAIN".into(),  // bottom filler
            "T-PLAIN".into(),  // revealed offset 2
            "T-POPT".into(),   // revealed offset 1 (purple Option)
            "T-FALLEN".into(), // revealed offset 0 (top) — Fallen Angel
        ];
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
                // The hand-trash pick after the reveal window.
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-FALLEN".to_string()),
            "added the Fallen-Angel card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-POPT".to_string()),
            "added the purple Option"
        );
        // Started with 2 (Boogiemon left hand on play → 1 fodder), added 2, trashed 1 → net.
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x != "EX6-047")
                .count(),
            1,
            "trashed exactly 1"
        );
    }

    // Q3778: only one category present → add that one, still trash 1.
    #[test]
    fn on_play_adds_only_fallen_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &FALLEN, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-047".into(), "T-PLAIN".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-FALLEN".into(), // top — Fallen Angel; no purple Option present
        ];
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
                // The hand-trash pick after the reveal window.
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
                .hand
                .iter()
                .any(|card| card.number() == &"T-FALLEN".to_string()),
            "added the Fallen-Angel card"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x != "EX6-047")
                .count(),
            1,
            "trashed exactly 1"
        );
    }

    #[test]
    fn on_play_can_trash_a_card_it_just_added() {
        let reg = Registry::new(vec![&CARD, &FALLEN, &POPT, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-047".into()];
        g.players[0].deck = vec!["T-PLAIN".into(), "T-POPT".into(), "T-FALLEN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_fresh_hand = false;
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
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.contains(&"T-FALLEN".to_string())
                            && options.contains(&"T-POPT".to_string()),
                        "the post-reveal trash sees the added cards"
                    );
                    saw_fresh_hand = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_fresh_hand);
        assert_eq!(e.committed().players[0].trash.len(), 1);
    }

    // No category present → nothing added, so NO hand-trash fires.
    #[test]
    fn on_play_no_targets_no_trash() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-047".into(), "T-PLAIN".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x != "EX6-047")
                .count(),
            0,
            "nothing added → no hand-trash"
        );
    }

    // Inherited [All Turns]: +1000 DP while the opponent has ≤6 cards in hand.
    #[test]
    fn inherited_plus_1000_while_opp_le6() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["EX6-047", "T-TOP"])); // Boogiemon under a Lv.4 top
        g.players[1].hand = vec!["EX6-047".into(); 6]; // opponent ≤6 → grant active
        let base = TOP.dp.test_value();
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, base + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            base + 1000,
            "+1000 while opponent ≤6 hand"
        );

        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 2;
        g2.players[0].battle.push(inst(1, &["EX6-047", "T-TOP"]));
        g2.players[1].hand = vec!["EX6-047".into(); 7]; // opponent 7 → no grant
        crate::persistent_test_support::assert_dp_zero_boundary(&g2, &reg, 1, base);
        assert_eq!(
            crate::effective_dp(&g2, &reg, 1),
            base,
            "no bonus while opponent has 7 hand"
        );
    }
}
