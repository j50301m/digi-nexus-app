//! EX1-001 Agumon（アグモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, Vaccine, [Reptile].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] Reveal the top 3 cards of your deck. Add 1 Tamer card
//!            or 1 Digimon card with [Agumon] in its name among them to your hand. Place the
//!            remaining cards at the bottom of your deck in any order.
//! Security: (none)
//!
//! References: Q3187, Q3188.

use crate::card_query::catalog::ex1_001 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_001::ADD_PROMPT;

/// A Tamer card, OR a Digimon card with [Agumon] in its name (Q3188: colour is irrelevant).
fn is_tamer_or_agumon(r: &RevealedCard) -> bool {
    r.card_type() == CardType::Tamer
        || (r.is_digimon_card() && r.matches_name(&query::NAME_CONTAINS_AGUMON))
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // offset 0 = the very top = the last Vec element; `o < revealed.len() <= len` so the index is safe.
            let chosen = pick_one_revealed_where(ctx, &revealed, is_tamer_or_agumon, &ADD_PROMPT)?;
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
    number: "EX1-001",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] Reveal the top 3 cards of your deck. Add 1 Tamer card or 1 Digimon card with [Agumon] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【アタック時】[ターンに1回]自分のデッキの上から3枚オープンする。その中のテイマーカードか名称に「アグモン」を含むデジモンカード1枚を手札に加える。残ったカードはデッキの下に好きな順番で戻す。",
            "【攻擊時】［每回合1次］從我方卡組最上面翻開3張卡片。將其中1張馴獸師卡或名稱包含「亞古獸」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【攻击时】[每回合1次]翻开我方卡组最上方的3张卡牌。将其中1张驯兽师卡牌或名称中包含“亚古兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier (a Digimon whose digivolution cards include EX1-001).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static AGUMON_X: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // Q3188: a non-red [Agumon] is still eligible
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAI",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Reveal the top 3, add the one [Agumon]/Tamer candidate, place the rest at the deck bottom.
    #[test]
    fn adds_one_candidate_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &HOST, &AGUMON_X, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        // carrier = HOST digivolved from EX1-001 (the inherited box is live).
        g.players[0].battle.push(inst(1, &["EX1-001", "T-HOST"]));
        // Top→bottom of deck = T-AGU (top), T-FILL, T-FILL. Vec-tail is the top.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-AGU".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Only one candidate → the add is forced (pick_from_cards resolves it), but drive the loop.
        while r == StepResult::AwaitDecision {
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

            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AGU"),
            "the [Agumon] Digimon was added to hand"
        );
        // The two fillers went to the deck bottom (front of the Vec), none trashed.
        assert!(c.players[0].trash.is_empty(), "the rest are NOT trashed");
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "the remaining cards stayed in the deck (bottom)"
        );
    }

    // No candidate among the top 3 → nothing added, all 3 go to the bottom.
    #[test]
    fn no_candidate_adds_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX1-001", "T-HOST"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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

            r = e.answer_choice(Answer::Indices(vec![]));
        }
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "no candidate ⇒ nothing added");
    }
}
