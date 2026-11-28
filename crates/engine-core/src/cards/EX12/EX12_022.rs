//! EX12-022 Kamemon（カメモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Cyborg]/[Shambala]/[SW].
//! Digivolve: Blue Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Shambala] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Shambala] trait and
//!     1 card with the [SW] trait among them to the hand. Return the rest to the bottom of the
//!     deck.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.
//! [Security] (none)
//!

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_022::GROUP_SHAMBALA_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex12_022::GROUP_SW_TRAIT;

use crate::decision::prompt::catalog::ex12_022::REVEAL_ADD;

/// A card with the [Shambala] trait.
fn shambala_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_022::TRAIT_EXACT_1.matches(&d)
}

/// A card with the [SW] trait.
fn sw_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_022::TRAIT_EXACT_2.matches(&d)
}

fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let group = |accept: fn(&RevealedCard) -> bool, heading: &HeadingRef| -> RevealGroup {
                let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, accept);
                let n = eligible.len().min(1) as u8; // forced "add 1" per criterion, up to availability
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // Keep shared candidates so distinct cards can fill both roles.
            let a = group(shambala_trait, &GROUP_SHAMBALA_TRAIT);
            let b = group(sw_trait, &GROUP_SW_TRAIT);

            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, vec![a, b], &REVEAL_ADD)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Inherited `[When Attacking][Once Per Turn]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-022",
    name: "カメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.2 w/[Shambala] trait (no colour gate).
        DigivolveReq {
            level: Some(2),
            traits: &["シャンバラ"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your hand has 7 or fewer cards, ＜Draw 1＞.",
                "【アタック時】[ターン1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Shambala] trait and 1 card with the [SW] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「シャンバラ」を持つカード1枚と特徴「SW」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「香巴拉」特徵的卡片和1張擁有「SW」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“香巴拉”特征的卡牌和1张拥有“SW”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play_reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [Shambala]-only (not [SW]) — group A only.
    static SHAM: CardDef = CardDef {
        number: "T-SHAM",
        name: "Shammon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SHAMBALA],
        ..CardDef::EMPTY
    };
    // [SW]-only (not [Shambala]) — group B only.
    static SW: CardDef = CardDef {
        number: "T-SW",
        name: "Swmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    // Neither trait — never added.
    static VAN: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] (engine-driven): reveals one of each + a vanilla → adds both matches to hand and
    // returns the vanilla to the deck bottom.
    #[test]
    fn on_play_adds_shambala_and_sw_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &SHAM, &SW, &VAN]);
        let mut g = base_game();
        // Deck bottom→top: VAN, SW, SHAM — reveal offsets: 0 = SHAM, 1 = SW, 2 = VAN.
        g.players[0].deck = vec!["T-VAN".into(), "T-SW".into(), "T-SHAM".into()];
        g.players[0].hand = vec!["EX12-022".into()];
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
            r = e.answer_choice(Answer::Indices(vec![0, 1])); // SHAM (group A) + SW (group B)
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SHAM"),
            "the [Shambala] card added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SW"),
            "the [SW] card added"
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string()],
            "the rest went to the bottom"
        );
    }

    // A single revealed card satisfying BOTH criteria (Kamemon itself: [Shambala]+[SW]) is added
    // once — the shared index is dropped from group A (disjoint-group dedupe).
    #[test]
    fn overlap_card_counts_for_one_group_only() {
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = base_game();
        // Deck bottom→top: VAN, VAN, EX12-022 — the only match satisfies both groups.
        g.players[0].deck = vec!["T-VAN".into(), "T-VAN".into(), "EX12-022".into()];
        let answers = [Answer::Indices(vec![0])]; // the overlap card, once (group B)
        let top: Vec<_> = g.players[0]
            .deck
            .iter()
            .rev()
            .map(|c| c.number().clone())
            .collect();
        let game = play_reveal_fixture(g, &reg, CARD.number, answers.to_vec());
        let hand = &game.players[0]
            .hand
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        let trash = &game.players[0]
            .trash
            .iter()
            .map(|c| c.number().clone())
            .collect::<Vec<_>>();
        assert!(
            hand == &vec![top[0].clone()],
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Box coverage: inherited [When Attacking][Once Per Turn] (effect[1]) — attacking
    // with hand ≤ 7 draws 1.
    #[test]
    fn inherited_draws_on_attack_with_small_hand() {
        let reg = Registry::new(vec![&CARD, &VAN]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-022", "T-VAN"])); // buried → inherited box live
        g.players[0].deck = vec!["T-VAN".into(); 3];
        g.players[1].security = vec!["T-VAN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the inherited ＜Draw 1＞ added a card to hand"
        );
    }

    #[test]
    fn reveal_keeps_all_available_overlapping_roles() {
        for seat in [0, 1] {
            let filler = &crate::cards::card_bt1_010::CARD;
            let matched = &CARD;
            let reg = Registry::new(vec![&CARD, filler]);
            for count in [0usize, 1, 2] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 10;
                g.next_iid = 100;
                g.players[0].hand = vec![CARD.number.into()];
                g.players[0].deck = vec![filler.number.into(); 3 - count];
                g.players[0]
                    .deck
                    .extend(std::iter::repeat_n(matched.number.into(), count));
                let script = if count == 0 {
                    vec![]
                } else {
                    vec![Answer::Indices((0..count).collect())]
                };
                let mut e =
                    Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
                crate::cards::common::act_scripted_with_placement_order(
                    &mut e,
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0,
                    },
                    &script,
                );
                assert_eq!(e.committed().players[seat].hand.len(), count);
                assert!(
                    e.committed().players[seat]
                        .hand
                        .iter()
                        .all(|card| card.number() == matched.number)
                );
                assert_eq!(e.committed().players[seat].deck.len(), 3 - count);
            }
        }
    }
}
