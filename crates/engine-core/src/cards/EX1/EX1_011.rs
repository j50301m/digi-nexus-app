//! EX1-011 Gabumon（ガブモン） — Blue Lv.3 Digimon, DP 2000, play cost 3, Rookie, [Reptile], Data.
//! Digivolve: cost 0 from a Lv.2 Blue.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] Reveal the top 3 cards of your deck. Add 1 Tamer card or
//!            1 Digimon card with [Gabumon] in its name among them to your hand. Place the remaining
//!            cards at the bottom of your deck in any order.
//! Security: (none)
//!
//! References: Q3201, Q3202.

use crate::card_query::catalog::ex1_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_011::ADD_PROMPT;

/// Candidate: a Tamer card OR a Digimon card with [Gabumon] in its name (colour-agnostic, Q3202).
fn is_add_candidate(r: &RevealedCard) -> bool {
    r.card_type() == CardType::Tamer
        || (r.is_digimon_card() && r.matches_name(&query::NAME_CONTAINS_GABUMON))
}

fn inherited_reveal_add(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, is_add_candidate, &ADD_PROMPT)?;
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
    number: "EX1-011",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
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
            "[When Attacking][Once Per Turn] Reveal the top 3 cards of your deck. Add 1 Tamer card or 1 Digimon card with [Gabumon] in its name among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【アタック時】[ターンに1回]自分のデッキの上から3枚オープンする。その中のテイマーカードか名称に「ガブモン」を含むデジモンカード1枚を手札に加える。残ったカードはデッキの下に好きな順番で戻す。",
            "【攻擊時】［每回合1次］從我方卡組最上面翻開3張卡片。將其中1張馴獸師卡或名稱包含「加布獸」的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【攻击时】[每回合1次]翻开我方卡组最上方的3张卡牌。将其中1张驯兽师卡牌或名称中包含“加布兽”的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_reveal_add(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier sitting over Gabumon (so the inherited box is live under it).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static GABU_HI: CardDef = CardDef {
        number: "T-GABX",
        name: "ガブモンX", // [Gabumon] in name
        card_type: CardType::Digimon,
        colors: &[Color::Green], // non-blue — still addable (Q3202)
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [When Attacking]: reveal top 3, add the [Gabumon] Digimon; the rest go to deck bottom.
    #[test]
    fn inherited_reveals_and_adds_gabumon() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GABU_HI, &TAMER, &FILLER, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX1-011", "T-CARR"])); // Gabumon buried (inherited live)
        // deck bottom→top: [FILLER, FILLER, TAMER, GABU_HI]; top 3 = GABU_HI, TAMER, FILLER.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TMR".into(),
            "T-GABX".into(),
        ];
        g.players[1].security = vec!["T-OPT".into()]; // non-Digimon security, survives the swing
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    // both the Tamer and the [Gabumon] Digimon are candidates (Q3201: pick ONE).
                    let idx = options
                        .iter()
                        .position(|c| c == "T-GABX")
                        .expect("Gabumon offered");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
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
                .any(|card| card.number() == &"T-GABX".to_string()),
            "the [Gabumon] Digimon added to hand"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "1 added, the other 2 revealed go to bottom"
        );
    }

    #[test]
    fn once_per_turn_flag_set() {
        assert!((CARD.effects[0].uses_per_turn == 1), "[Once Per Turn]");
        assert_eq!(
            CARD.effects[0].active_at,
            ActiveAt::Inherited,
            "inherited box"
        );
    }
}
