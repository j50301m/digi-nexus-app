//! EX7-016 Bulucomon（ブルコモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Data, [Mini Dragon].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Paledramon] or [Hexeblaumon] in
//!     its name and 1 card with the [Ice-Snow] trait among them to the hand. Return the rest to the
//!     bottom of the deck.
//!   (Rule) Trait: Has [Ice-Snow] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's
//!     Digimon.
//! [Security] (none)
//! Q&A:
//!   Q3841 — "add as many as possible": each of the two adds is FORCED up to its available maximum.

use crate::card_query::catalog::ex7_016 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_016::GROUP_NAME_MATCH;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex7_016::GROUP_ICE_SNOW_TRAIT;

use crate::decision::prompt::catalog::ex7_016::REVEAL_ADD;
use crate::decision::prompt::catalog::ex7_016::TRASH_TOP_PICK;

/// A card whose NAME contains [Paledramon] or [Hexeblaumon].
fn name_paledramon_or_hexeblaumon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_1) || d.matches_name(&query::NAME_CONTAINS_2)
}

/// A card with the [Ice-Snow] trait (§A7 effective view — includes a rule-trait grant).
fn ice_snow_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex7_016::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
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
                let n = eligible.len().min(1) as u8; // "add as many as possible" → forced ≤1 each
                RevealGroup {
                    label: GroupLabel::Text(heading.clone()),
                    eligible,
                    min: n,
                    max: n,
                }
            };
            // Keep shared candidates so distinct cards can fill both roles.
            let a = group(name_paledramon_or_hexeblaumon, &GROUP_NAME_MATCH);
            let b = group(ice_snow_trait, &GROUP_ICE_SNOW_TRAIT);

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

/// Inherited `[When Attacking][OPT]`: trash the top digivolution card of 1 opponent Digimon
/// (mandatory when a target exists). Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn inherited_trash_top(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_TOP_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashTopDigivolution {
        iid: target,
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-016",
    name: "ブルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    rule_traits: &["氷雪型"],
    effect_texts: &[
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
                "[When Attacking] [Once Per Turn] Trash the top digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体の進化元を上から1枚破棄する。",
                "【攻擊時】［每回合1次］從最上面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】[每回合1次]丢弃对方1只数码宝贝最上方的1张进化源。",
            ),
        },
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Paledramon] or [Hexeblaumon] in its name and 1 card with the [Ice-Snow] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ペイルドラモン」/「ヘクセブラウモン」を含むカード1枚と特徴に「氷雪型」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「蒼龍獸」/「魔導碧晶獸」的卡片和1張擁有「冰雪型」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“苍龙兽”/“冰空领主兽”的卡牌和1张拥有“冰雪型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| inherited_trash_top(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PALEDRA: CardDef = CardDef {
        number: "EX7-020",
        name: "ペイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An Ice-Snow-trait card WITHOUT a [Paledramon]/[Hexeblaumon] name.
    static ICER: CardDef = CardDef {
        number: "T-ICER",
        name: "Icermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        rule_traits: &["氷雪型"],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_TOP: CardDef = CardDef {
        number: "T-FTOP",
        name: "FoeTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_UNDER: CardDef = CardDef {
        number: "T-FUND",
        name: "FoeUnder",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play]: reveals a Paledramon-named + an Ice-Snow + a vanilla → force-adds the first two.
    #[test]
    fn on_play_adds_name_match_and_ice_snow() {
        let reg = Registry::new(vec![&CARD, &PALEDRA, &ICER, &VANILLA]);
        let mut g = base_game();
        // Deck top→down: vanilla (offset2), Icer (offset1), Paledramon (offset0, very top).
        g.players[0].deck = vec!["T-VAN".into(), "T-ICER".into(), "EX7-020".into()];
        let answers = [Answer::Indices(vec![0, 1])]; // Paledramon (A) + Icer (B)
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
            hand.len() == 2 && hand.contains(&top[0]) && hand.contains(&top[1]),
            "hand={hand:?}, trash={trash:?}"
        );
    }

    // Box coverage: the same `[On Play]` (effect[0]) driven through `Engine` — the sibling
    // above builds a `Ctx` by hand, so the box never actually executed inside a run.
    #[test]
    fn on_play_through_engine_adds_both_cards() {
        let reg = Registry::new(vec![&CARD, &PALEDRA, &ICER, &VANILLA]);
        let mut g = base_game();
        g.memory = 5; // play cost 3 → 2 left, so the turn does not pass mid-effect
        g.players[0].hand = vec!["EX7-016".into()];
        // Deck bottom→top: vanilla, Icer (offset 1), Paledramon (offset 0 = the very top).
        g.players[0].deck = vec!["T-VAN".into(), "T-ICER".into(), "EX7-020".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0, 1])], // Paledramon (name group) + Icer (Ice-Snow group)
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX7-020".to_string())
                && c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == &"T-ICER".to_string()),
            "both forced adds reached the hand: {:?}",
            c.players[0].hand
        );
        assert_eq!(
            c.players[0].deck,
            vec!["T-VAN".to_string()],
            "the unpicked card went to the BOTTOM of the deck"
        );
        assert_eq!(c.memory, 5 - 3, "the play cost was paid");
    }

    // Inherited [When Attacking][OPT]: buried Bulucomon's carrier attacks → trash 1 opponent's top dv.
    #[test]
    fn inherited_trashes_opp_top_digivolution_on_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE_TOP, &FOE_UNDER]);
        let mut g = base_game();
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-016", "T-TOP"]));
        g.players[1].battle.push(inst(10, &["T-FUND", "T-FTOP"]));
        g.players[1].security = vec![SecCard::down("T-FUND".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe");
        assert_eq!(
            foe.stack(),
            vec!["T-FTOP".to_string()],
            "top digivolution card trashed"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FUND".to_string())
        );
    }

    #[test]
    fn reveal_keeps_all_available_overlapping_roles() {
        for seat in [0, 1] {
            let filler = &crate::cards::card_bt1_010::CARD;
            let matched = &crate::cards::card_ex7_020::CARD;
            let reg = Registry::new(vec![&CARD, filler, matched]);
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
