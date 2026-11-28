//! BT20-030 Liollmon（レオルモン） — Digimon / Yellow·Black (DUAL) / Lv.3 / DP 1000 / play cost 3 / Rookie /
//!   Vaccine / [Holy Beast]/[ACCEL].
//! Digivolve: Yellow·Black Lv.2: Cost 1.
//! [Special Digivolution Condition] [Digivolve] [Frimon] or Lv.2 w/[ACCEL] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Chaosmon] in its name or
//!     the [ACCEL] trait and 1 Option card with the [ACCEL] trait among them to the hand. Return the
//!     rest to the bottom of the deck.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security card, it
//!     isn't deleted.)
//! [Security] (none)

use crate::card_query::catalog::bt20_030 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_030::GROUP_CHAOSMON_OR_ACCEL_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_030::GROUP_ACCEL_OPTION;

use crate::decision::prompt::catalog::bt20_030::ADD_DIGIMON;
use crate::decision::prompt::catalog::bt20_030::ADD_OPTION;

/// "a Digimon card with [Chaosmon] in its name or the [ACCEL] trait" — clause 1 add predicate.
fn chaosmon_name_or_accel(r: &RevealedCard) -> bool {
    r.is_digimon_card()
        && (r.matches_name(&query::NAME_CONTAINS_1) || r.matches_trait(&query::TRAIT_EXACT_ACCEL))
}

/// "1 Option card with the [ACCEL] trait" — clause 2 add predicate.
fn accel_option(r: &RevealedCard) -> bool {
    r.is_option_card() && r.matches_trait(&query::TRAIT_EXACT_ACCEL)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let digimon_offsets = revealed_offsets_where(&reveal, chaosmon_name_or_accel);
            let option_offsets = revealed_offsets_where(&reveal, accel_option);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_DIGIMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_CHAOSMON_OR_ACCEL_DIGIMON.clone()),
                            eligible: digimon_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_OPTION.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ACCEL_OPTION.clone()),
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
            Ok(Outcome::Sequence(vec![
                Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: to_hand_offsets,
                },
                Op::ReturnRevealed {
                    batch,
                    to_top_offsets: Vec::new(),
                },
            ]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-030",
    name: "レオルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        // [Special Digivolution Condition] [Digivolve] [Frimon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("フリモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[ACCEL] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::ACCEL],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Chaosmon] in its name or the [ACCEL] trait and 1 Option card with the [ACCEL] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「カオスモン」を含むか特徴に「アクセル」を持つデジモンカード1枚と特徴に「アクセル」を持つオプションカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「混沌獸」或擁有「加速器」特徵的數碼寶貝卡和1張擁有「加速器」特徵的行動卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“混沌兽”或拥有“ACCEL”特征的数码宝贝卡牌和1张拥有“ACCEL”特征的选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Chaosmon]-name Digimon (clause 1 by name).
    static CHAOSMON: CardDef = CardDef {
        number: "T-CHA",
        name: "カオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An [ACCEL]-trait Digimon (clause 1 by trait).
    static ACCEL_DIGI: CardDef = CardDef {
        number: "T-AD",
        name: "Accelドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    // An [ACCEL]-trait Option card (clause 2).
    static ACCEL_OPT: CardDef = CardDef {
        number: "T-AO",
        name: "Accel Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ACCEL],
        ..CardDef::EMPTY
    };
    // An [ACCEL]-trait DIGIMON (NOT eligible for clause 2 — Option-only side).
    static ACCEL_DIGI2: CardDef = CardDef {
        number: "T-AD2",
        name: "Accelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ACCEL],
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
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // [On Play]: reveal 3 = Chaosmon(o0), AccelOpt(o1), Filler(o2). Add the [Chaosmon] Digimon AND the
    // [ACCEL] Option to hand; the filler returns to the deck bottom.
    #[test]
    fn on_play_adds_chaosmon_and_accel_option() {
        let reg = Registry::new(vec![&CARD, &CHAOSMON, &ACCEL_OPT, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT20-030".into()];
        // deck (top = last element): top3 = Chaosmon, AccelOpt, Filler.
        g.players[0].deck = vec!["T-FILL".into(), "T-AO".into(), "T-CHA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                    assert!(e.game().players[0].deck.is_empty());
                    assert!(e.game().players[0].hand.is_empty());
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(greedy_role_answer(&roles))
                }
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CHA".to_string()),
            "[Chaosmon] Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AO".to_string()),
            "[ACCEL] Option added"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|x| x == "T-CHA" || x == "T-AO"),
            "added cards left the deck"
        );
        // The filler went to the BOTTOM of the deck (index 0).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "rest to deck bottom"
        );
    }

    // Clause 1 by [ACCEL] trait (no Chaosmon name); clause 2 must be an OPTION — an [ACCEL] DIGIMON
    // does not satisfy clause 2.
    #[test]
    fn clause2_requires_an_option_card() {
        let reg = Registry::new(vec![&CARD, &ACCEL_DIGI, &ACCEL_DIGI2, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT20-030".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-AD2".into(), "T-AD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD".to_string()),
            "[ACCEL] Digimon added (clause 1 by trait)"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD2".to_string()),
            "an [ACCEL] DIGIMON is not an eligible clause-2 add (Option-only)"
        );
    }

    // Special lines + inherited ＜Barrier＞.
    #[test]
    fn special_lines_and_inherited_barrier() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("フリモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.cost == 0)
        );
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-030", "T-HOST"])); // Liollmon buried → grants ＜Barrier＞
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "inherited ＜Barrier＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }

    #[test]
    fn named_special_routes_do_not_add_unprinted_levels() {
        let route = CARD
            .digivolve
            .iter()
            .find(|route| route.name_exact == Some("フリモン"))
            .expect("printed exact-name route");
        assert_eq!(
            route.level, None,
            "the named route has no printed level requirement"
        );
        assert!(
            route.colors.is_empty(),
            "the named route has no printed color requirement"
        );
        assert_eq!(route.cost, 0);
    }
}
