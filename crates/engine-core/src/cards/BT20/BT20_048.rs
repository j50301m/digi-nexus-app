//! BT20-048 Dorumon（ドルモン） — Digimon / Black·Yellow (DUAL) / Lv.3 / DP 1000 / play cost 3 / Rookie /
//!   Data / [Beast]/[X Antibody]/[Chronicle].
//! Digivolve: Black·Yellow Lv.2: Cost 1.
//! [Special Digivolution Condition] [Digivolve] Black Lv.2 w/[X Antibody] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [X Antibody] trait and 1 Tamer
//!     card or Option card with the [Chronicle] trait among them to the hand. Return the rest to the
//!     bottom of the deck.
//! [Inherited]
//!   [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::bt20_048 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_048::GROUP_X_ANTIBODY;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt20_048::GROUP_CHRONICLE_TAMER_OR_OPTION;

use crate::decision::prompt::catalog::bt20_048::ADD_CHRONICLE;
use crate::decision::prompt::catalog::bt20_048::ADD_XANTIBODY;

/// "a card with the [X Antibody] trait" — clause 1 add predicate (ANY card type; the engine trait is
/// the HYPHEN canonical "X-Antibody").
fn xantibody_card(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_X_ANTIBODY)
}

/// "1 Tamer card or Option card with the [Chronicle] trait" — clause 2 add predicate.
fn chronicle_tamer_or_option(r: &RevealedCard) -> bool {
    (r.is_tamer_card() || r.is_option_card()) && r.matches_trait(&query::TRAIT_EXACT_CHRONICLE)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let xa_offsets = revealed_offsets_where(&reveal, xantibody_card);
            let chronicle_offsets = revealed_offsets_where(&reveal, chronicle_tamer_or_option);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_XANTIBODY.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_X_ANTIBODY.clone()),
                            eligible: joint_first_role_cands(&xa_offsets, &chronicle_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_CHRONICLE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_CHRONICLE_TAMER_OR_OPTION.clone()),
                            eligible: chronicle_offsets,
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
    number: "BT20-048",
    name: "ドルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: Black/Yellow Lv.2 cost 1.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Black Lv.2 w/[X Antibody] trait: Cost 0.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            traits: &["X抗体"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::CHRONICLE,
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [X Antibody] trait and 1 Tamer card or Option card with the [Chronicle] trait among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「X抗体」を持つカード1枚と特徴に「クロニクル」を持つテイマーカード/オプションカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「X抗體」特徵的卡片和1張擁有「編年史」特徵的馴獸師卡/行動卡加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“X抗体”特征的卡牌和1张拥有“Chronicle”特征的驯兽师卡牌/选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
        turn: TurnScope::OpponentTurn,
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

    // An [X-Antibody]-trait Digimon (clause 1).
    static XA_DIGI: CardDef = CardDef {
        number: "T-XA",
        name: "ドルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A [Chronicle]-trait Tamer (clause 2).
    static CHRON_TAMER: CardDef = CardDef {
        number: "T-CT",
        name: "Chron Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CHRONICLE],
        ..CardDef::EMPTY
    };
    // A [Chronicle]-trait DIGIMON (NOT eligible for clause 2 — Tamer/Option only).
    static CHRON_DIGI: CardDef = CardDef {
        number: "T-CD",
        name: "Chronmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CHRONICLE],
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
        colors: &[Color::Black],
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

    // DUAL: two single-colour OR lines (never an AND `&[Black, Yellow]`); plus the XA cost-0 line.
    #[test]
    fn dual_or_lines_and_xa_special() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "every digivolve line is single-colour (no AND requirement)"
        );
        let mono: Vec<&[Color]> = CARD
            .digivolve
            .iter()
            .filter(|r| r.traits.is_empty())
            .map(|r| r.colors)
            .collect();
        assert!(mono.contains(&[Color::Black].as_slice()));
        assert!(mono.contains(&[Color::Yellow].as_slice()));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["X抗体"] && r.cost == 0 && r.colors == [Color::Black]),
            "the special Black Lv.2 w/[X-Antibody] cost-0 line"
        );
    }

    // [On Play]: reveal 3 = XA-Digimon(o0), Chronicle Tamer(o1), filler(o2). Add both; filler to bottom.
    #[test]
    fn on_play_adds_xa_and_chronicle() {
        let reg = Registry::new(vec![&CARD, &XA_DIGI, &CHRON_TAMER, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT20-048".into()];
        // deck (top = last element): top3 = XA_DIGI, CHRON_TAMER, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-CT".into(), "T-XA".into()];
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
                .any(|card| card.number() == &"T-XA".to_string()),
            "[X-Antibody] card added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CT".to_string()),
            "[Chronicle] Tamer added"
        );
        assert!(
            !c.players[0].deck.iter().any(|x| x == "T-XA" || x == "T-CT"),
            "added cards left the deck"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "rest to deck bottom"
        );
    }

    // Clause 2 requires a Tamer/Option — a [Chronicle] DIGIMON does not satisfy it.
    #[test]
    fn clause2_requires_tamer_or_option() {
        let reg = Registry::new(vec![&CARD, &XA_DIGI, &CHRON_DIGI, &FILLER]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT20-048".into()];
        // top3 = XA_DIGI, CHRON_DIGI (a Digimon — not eligible), FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-CD".into(), "T-XA".into()];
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
                .any(|card| card.number() == &"T-XA".to_string()),
            "[X-Antibody] card added (clause 1)"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CD".to_string()),
            "a [Chronicle] DIGIMON is not an eligible clause-2 add (Tamer/Option only)"
        );
    }

    // Inherited [Opponent's Turn] +2000 DP: live on the opponent's turn, NOT on your own.
    #[test]
    fn inherited_dp_only_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-048", "T-HOST"])); // Dorumon buried under 5000 host
        // p0's own turn → no bonus.
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "no bonus on your own turn"
        );
        // opponent's turn → +2000.
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 + 2000 on the opponent's turn"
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
            name: "Fellowship Test",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            traits: &[crate::TypeTrait::X_ANTIBODY, crate::TypeTrait::CHRONICLE],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "ドルモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::X_ANTIBODY],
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
        g.players[0].hand = vec!["BT20-048".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
