//! EX3-003 Sunarizamon（スナリザモン） — Digimon / Red / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Reptile].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect]
//!   [When Attacking] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Dragon], [saur],
//!     or [Ceratopsian] in one of its traits among them to your hand. Place the rest at the bottom of
//!     your deck in any order.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3370.

use crate::card_query::catalog::ex3_003 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_003::ADD_PROMPT;

/// Q3370: 「特徴に「竜」を含む」 — a substring of the Japanese trait, so 竜人型, 恐竜型, 角竜型 …
/// all count. Reads the alias-aware effective traits.
pub fn dragon_saur_ceratopsian(c: &impl CardTraits) -> bool {
    c.is_digimon_card() && c.matches_trait(&query::TRAIT_CONTAINS_DRAGON_SAUR_CERATOPSIAN)
}

fn when_attacking_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen =
                pick_one_revealed_where(ctx, &revealed, dragon_saur_ceratopsian, &ADD_PROMPT)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-003",
    name: "スナリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Dragon], [saur], or [Ceratopsian] in one of its traits among them to your hand. Place the rest at the bottom of your deck in any order.",
            "【アタック時】自分のデッキの上から3枚オープンする。その中の特徴に「竜」を含むデジモンカード1枚を手札に加える。残りは好きな順番でデッキの下に戻す。",
            "【攻擊時】從我方卡組最上面翻開3張卡片。將其中1張含有「龍」特徵的數碼寶貝卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【攻击时】翻开我方卡组最上方的3张卡牌。将其中1张特征中包含“龙”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dragonkin] Digimon (contains "Dragon" → Q3370 match).
    static DRAGONKIN: CardDef = CardDef {
        number: "T-DK",
        name: "Dragonkinmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    // A [Dinosaur] Digimon (contains "saur").
    static DINO: CardDef = CardDef {
        number: "T-DINO",
        name: "ダイナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // A non-matching Digimon (no dragon/saur/ceratopsian trait).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn predicate_substring_matches() {
        assert!(
            dragon_saur_ceratopsian(&crate::LiveCard::loose(&DRAGONKIN)),
            "[Dragonkin] contains \"Dragon\" (Q3370)"
        );
        assert!(
            dragon_saur_ceratopsian(&crate::LiveCard::loose(&DINO)),
            "[Dinosaur] contains \"saur\""
        );
        assert!(
            !dragon_saur_ceratopsian(&crate::LiveCard::loose(&PLAIN)),
            "[Beast] is not a match"
        );
    }

    // [When Attacking]: reveal 3, add the [Dragonkin] Digimon; the non-matching filler goes to the
    // deck bottom.
    #[test]
    fn when_attacking_adds_dragon_trait_digimon() {
        let reg = Registry::new(vec![&CARD, &DRAGONKIN, &PLAIN, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-003"]));
        // deck tail = top: revealed top 3 = DRAGONKIN(o0), PLAIN(o1), PLAIN(o2).
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-DK".into()];
        g.players[1].security = vec!["T-SEC".into()]; // 1 Option → checked, no battle
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                .any(|card| card.number() == &"T-DK".to_string()),
            "the [Dragonkin] card was added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-PL".to_string()),
            "the filler went to the deck bottom"
        );
    }

    // No matching Digimon among the revealed → nothing added (still the reveal happens).
    #[test]
    fn when_attacking_no_match_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-003"]));
        g.players[0].deck = vec!["T-PL".into(), "T-PL".into(), "T-PL".into()];
        g.players[1].security = vec!["T-SEC".into()];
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
        assert!(
            c.players[0].hand.is_empty(),
            "no dragon/saur/ceratopsian → nothing added"
        );
    }
}
