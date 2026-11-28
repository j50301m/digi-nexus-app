//! BT25-022 Lunamon（ルナモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Mammal]/[Iliad]/[TS].
//! Digivolve: Blue/Red Lv.2: Cost 0 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Iliad] trait card and 1 [TS] trait
//!     card among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! Q&A: (official Q&A site down — none available)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_022::GROUP_ILIAD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_022::GROUP_TS;

use crate::decision::prompt::catalog::bt25_022::ADD_ILIAD;
use crate::decision::prompt::catalog::bt25_022::ADD_TS;

/// `[On Play]`: reveal top 3, add 1 [Iliad] card + 1 [TS] card (distinct physical cards — the
/// BT23-006 remaining-offsets rule for overlapping groups), rest to the deck bottom.
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = deck top = `Vec` tail).
            // ONE window: slot A "1 [Iliad] trait card", slot B "1 [TS] trait card". The
            // groups OVERLAP (most [Iliad] cards are also [TS]) — "one physical card can't fill both
            // slots" is the window's unconditional cross-role exclusion.
            let iliad_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_022::TRAIT_EXACT_1.matches(&d)
            });
            let ts_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_022::TRAIT_EXACT_2.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_ILIAD.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ILIAD.clone()),
                            eligible: iliad_offsets,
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
    number: "BT25-022",
    name: "ルナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Blue/Red line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 [Iliad] trait card and 1 [TS] trait card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「イリアス」を持つカード1枚と特徴「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「伊利亞斯」特徵的卡片和1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“伊利亚斯”特征的卡牌和1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Iliad]+[TS] dual-trait card — eligible for BOTH slots, must not fill both.
    static DUAL: CardDef = CardDef {
        number: "T-DUAL",
        name: "Dualmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ILIAD, crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A [TS]-only card (slot B).
    static TSONLY: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(2) && r.cost == 0)
        );
    }

    // [On Play]: reveal 3 (a dual [Iliad][TS], a [TS]-only, a filler). The dual card is taken for
    // the [Iliad] slot, so the [TS] slot must come from the REMAINING offsets (the [TS]-only card);
    // the filler goes to the deck bottom.
    #[test]
    fn on_play_one_card_cannot_fill_both_slots() {
        let reg = Registry::new(vec![&CARD, &DUAL, &TSONLY, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT25-022".into()];
        // Revealed top 3 (tail = top): DUAL(o0), TSONLY(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-TS".into(), "T-DUAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_ts_pick_without_dual = false;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    let dual = options.iter().position(|c| c == "T-DUAL").expect("dual");
                    let ts = options.iter().position(|c| c == "T-TS").expect("ts");
                    if !saw_ts_pick_without_dual {
                        // Same check on the merged window: the dual card consumed by slot A
                        // must NOT fill the [TS] slot too — the validator rejects the
                        // double-fill answer and re-raises the same window.
                        let rr = e.answer_choice(Answer::RoleIndices(vec![vec![dual], vec![dual]]));
                        assert_eq!(rr, StepResult::AwaitDecision, "double-fill rejected");
                        saw_ts_pick_without_dual = true;
                        rr
                    } else {
                        // Slot A takes the dual card, slot B the [TS]-only card.
                        e.answer_choice(Answer::RoleIndices(vec![vec![dual], vec![ts]]))
                    }
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_ts_pick_without_dual, "slot B excluded the slot-A card");
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|h| h == "T-DUAL"));
        assert!(c.players[0].hand.iter().any(|h| h == "T-TS"));
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the rest went to the deck bottom"
        );
    }

    // [On Play] with no [Iliad]/[TS] among the top 3: nothing is added, everything goes to the
    // deck bottom, and no pick is ever offered.
    #[test]
    fn on_play_no_candidates_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT25-022".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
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
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseRevealedRoles { .. }
            ) {
                panic!("no candidate → no reveal-roles pick");
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing added");
        assert_eq!(c.players[0].deck.len(), 3, "all three returned to the deck");
    }

    // Inherited ＜Jamming＞ is live while buried.
    #[test]
    fn inherited_jamming_when_buried() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT25-022".into(), "T-FILL".into()]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞ while buried"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
