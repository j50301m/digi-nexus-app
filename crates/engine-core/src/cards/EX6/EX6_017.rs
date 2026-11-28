//! EX6-017 Luxmon（ルクスモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Angel].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Angel] or
//!     [Archangel] trait and 1 card with the [Three Great Angels] trait among them to the hand.
//!     Return the rest to the bottom of the deck.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If this Digimon has the [Angel], [Archangel] or [Three Great
//!     Angels] trait, ＜Draw 1＞.
//! [Security] (none)
//! Q&A: Q3712 — even if only one category is revealed, you still add that one. Q3713 — if BOTH a
//!   qualifying [Angel]/[Archangel] Digimon and a [Three Great Angels] card are revealed, you MUST
//!   add both (add as many cards as possible — you can't decline an available add).

use crate::card_query::catalog::ex6_017 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_017::GROUP_ANGEL_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex6_017::GROUP_THREE_GREAT_ANGELS;

use crate::decision::prompt::catalog::ex6_017::ADD_ANGEL;
use crate::decision::prompt::catalog::ex6_017::ADD_THREE_GREAT;

/// A revealed card is a category-1 target: a DIGIMON card whose effective traits contain [Angel] or
/// [Archangel].
fn is_angel_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card()
        && (r.matches_trait(&query::PRINTED_1) || r.matches_trait(&query::PRINTED_2))
}

/// A revealed card is a category-2 target: ANY card whose effective traits contain [Three Great
/// Angels].
fn is_three_great_angels(r: &RevealedCard) -> bool {
    r.matches_trait(&query::PRINTED_3)
}

/// `[On Play]`: reveal top 3, add 1 [Angel]/[Archangel] Digimon and 1 [Three Great Angels] card
/// (each mandatory when present, one physical card counted once), rest to the deck bottom.
fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            if revealed.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // ONE window: the [Angel]/[Archangel] add and the [Three Great Angels] add are
            // roles over the same reveal — "one physical card fills at most one slot" is the window's
            // unconditional cross-role exclusion.
            let angel_offsets = revealed_offsets_where(&revealed, is_angel_digimon);
            let three_offsets = revealed_offsets_where(&revealed, is_three_great_angels);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_ANGEL.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ANGEL_DIGIMON.clone()),
                            eligible: angel_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_THREE_GREAT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_THREE_GREAT_ANGELS.clone()),
                            eligible: three_offsets,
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

/// Inherited `[When Attacking][OPT]`: while buried, if the carrier's top has [Angel]/[Archangel]/
/// [Three Great Angels], draw 1.
fn inherited_on_attacking_draw(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if top_card_def(ctx.game, ctx.registry, me).is_none_or(|d| {
        !(crate::card_query::catalog::ex6_017::PRINTED_1.matches(&d)
            || crate::card_query::catalog::ex6_017::PRINTED_2.matches(&d)
            || crate::card_query::catalog::ex6_017::PRINTED_3.matches(&d))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-017",
    name: "ルクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[
        EffectText {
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with the [Angel] or [Archangel] trait and 1 card with the [Three Great Angels] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「天使型」/「大天使型」を持つデジモンカードと特徴に「三大天使」を持つカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「天使型」/「大天使型」特徵的數碼寶貝卡和擁有「三大天使」特徵的卡片各1張加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“天使型”/“大天使型”特征的数码宝贝卡牌和1张拥有“三大天使”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has the [Angel], [Archangel] or [Three Great Angels] trait, ＜Draw 1＞.",
                "【アタック時】[ターンに1回]このデジモンが特徴に「天使型」/「大天使型」/「三大天使」を持つなら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若此數碼寶貝擁有「天使型」/「大天使型」/「三大天使」特徵，《1抽》。",
                "【攻击时】[每回合1次]若此数码宝贝拥有“天使型”/“大天使型”/“三大天使”特征，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_attacking_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL_DIGI: CardDef = CardDef {
        number: "T-ANGEL",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    // A [Three Great Angels] card that is ALSO [Archangel] — matches BOTH categories.
    static TGA_ARCH: CardDef = CardDef {
        number: "T-TGA",
        name: "セラフィモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::ARCHANGEL,
            crate::TypeTrait::THREE_GREAT_ANGELS,
        ],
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

    // Q3713: BOTH categories present → add BOTH; rest to deck bottom.
    #[test]
    fn adds_both_categories_when_present() {
        let reg = Registry::new(vec![&CARD, &ANGEL_DIGI, &TGA_ARCH, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-017".into()];
        // Deck top→bottom: T-ANGEL (offset 0), T-TGA (offset 1), T-PLAIN (offset 2), then filler.
        g.players[0].deck = vec![
            "T-PLAIN".into(), // deck bottom filler
            "T-PLAIN".into(), // revealed offset 2
            "T-TGA".into(),   // revealed offset 1
            "T-ANGEL".into(), // revealed offset 0 (top)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            // ONE window: greedy takes each role's first eligible in role order.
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
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANGEL".to_string()),
            "added the [Angel] Digimon"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TGA".to_string()),
            "added the [Three Great Angels] card"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string()),
            "the plain card was not added"
        );
        // The unadded plain card went to the deck BOTTOM (index 0 side).
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-PLAIN")
        );
    }

    // Q3712: only one category present → add just that one.
    #[test]
    fn adds_only_available_category() {
        let reg = Registry::new(vec![&CARD, &ANGEL_DIGI, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-017".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-ANGEL".into(), // top
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANGEL".to_string()),
            "added the [Angel] Digimon"
        );
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-PLAIN").count(),
            0,
            "no [Three Great Angels] card to add"
        );
    }

    // A card matching BOTH categories is counted ONCE (not double-added) — one physical card fills
    // only one slot. Only the single overlapping card is revealed (nothing else qualifies).
    #[test]
    fn overlapping_card_counted_once() {
        let reg = Registry::new(vec![&CARD, &TGA_ARCH, &PLAIN]);
        let mut g = main_game();
        g.players[0].hand = vec!["EX6-017".into()];
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-TGA".into(), // top — matches Angel (Archangel) AND Three Great Angels
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-TGA").count(),
            1,
            "the overlapping card is added exactly once"
        );
    }

    // Inherited [When Attacking][OPT]: buried under an [Angel] host attacking → draw 1.
    #[test]
    fn inherited_draws_under_angel_host() {
        let reg = Registry::new(vec![&CARD, &ANGEL_DIGI, &PLAIN]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["EX6-017", "T-ANGEL"])); // Luxmon buried, Angel host on top
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before + 1,
            "[Angel] host attack → drew 1"
        );
    }
}
