//! BT4-095 Yoshino Fujieda（藤枝淑乃） — Green Tamer, play cost 3.
//! Effect: [On Play] Return 1 Digi-Egg card from your trash to the bottom of your Digi-Egg deck.
//!         [Your Turn] When digivolving one of your Digimon into a Digimon card in your hand with
//!           ＜Digi-Burst＞, you may suspend this Tamer to reduce the digivolution cost by 1.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! - effect[0] `[On Play]` (M6): return 1 Digi-Egg card from trash to the BOTTOM of the egg deck
//!   (`Op::ReturnDigiEggsToBottom`). Mandatory when a Digi-Egg is in the trash (forced when exactly
//!   one); the candidate set is the trash filtered to `CardType::DigiEgg`.
//! - effect[1] `[Your Turn]` (`When::WouldDigivolve`): the N1 pool-2 Tamer discount
//!   (`common::tamer_digivolve_discount`) — when one of your Digimon would digivolve INTO a hand
//!   card with ＜Digi-Burst＞ (`has_digiburst` — Q1247: ANY ＜Digi-Burst＞ Digimon, not only ones with
//!   a [When Digivolving] box), §15-7-2 "by suspending this Tamer" → `ReduceDigivolveCost(1)`.
//! - effect[2] `[Security]`: play this card for free.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_095::DISCOUNT_GATE;
use crate::decision::prompt::catalog::bt4_095::EGG_PICK;

fn on_play_return_egg(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::DigiEgg)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // no Digi-Egg in trash
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pick) = ctx.pick_from_cards_prompt(opts, 1, 1, &EGG_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some((idx, _)) = cands.get(pick).cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnDigiEggsToBottom {
        order: PlacementOrder::Choose,
        player: p,
        sources: vec![DigiEggReturnSource::Trash(idx)],
        count: Declared::Fixed(1),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-095",
    name: "藤枝淑乃",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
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
                "[On Play] Return 1 Digi-Egg card from your trash to the bottom of your Digi-Egg deck.",
                "【登場時】自分のトラッシュから、デジタマカード1枚をデジタマデッキの下に戻す。",
                "【登場時】從我方廢卡區中，將1張數碼蛋卡放回數碼蛋卡組下面。",
                "【登场时】从我方的废弃区中，将1张数码蛋卡牌放回到数码蛋卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When digivolving one of your Digimon into a Digimon card in your hand with ＜Digi-Burst＞, you may suspend this Tamer to reduce the digivolution cost by 1.",
                "【自分のターン】自分のデジモンが手札の≪デジバースト≫を持つデジモンカードに進化するとき、このテイマーをレストさせることで、支払う進化コストを-1する。",
                "【我方回合】我方的數碼寶貝進化成手牌中持有《數碼爆裂》的數碼寶貝時，使此馴獸師休息，並耗費進化消耗值-1。",
                "【我方的回合】当我方数码宝贝将要进化成手牌中拥有《数码爆裂》效果的数码宝贝卡牌时，可将此驯兽师转换为休息状态，需支付的进化费用-1。",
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
                run: |ctx| on_play_return_egg(ctx),
            },
        ),
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| {
                        tamer_digivolve_discount_available(ctx, |card| has_digiburst(&card))
                    },
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&DISCOUNT_GATE),
                        payment: CostPlan::One(CostPart::SuspendSelf),
                        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(1)),
                    }),
                },
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A ＜Digi-Burst 2＞ Lv.4 (digivolves from a Lv.3 green for cost 4).
    static BURST4: CardDef = CardDef {
        number: "T-BURST4",
        name: "Burst4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        properties: &[Property::DigiBurst(2)],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play]: a Digi-Egg in trash is returned to the bottom of the egg deck.
    #[test]
    fn on_play_returns_egg_to_egg_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT4-095".into()];
        g.players[0].trash = vec!["T-EGG".into()];
        g.players[0].egg_deck = vec!["T-EGG".into()]; // an existing egg (bottom = index 0)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "egg left the trash"
        );
        assert_eq!(
            c.players[0].egg_deck.first().map(|card| card.as_str()),
            Some("T-EGG"),
            "inserted at bottom"
        );
        assert_eq!(c.players[0].egg_deck.len(), 2);
    }

    // effect[2] [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-ATK"], false));
        g.players[0].security = vec!["BT4-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT4-095")),
            "Yoshino was played from security for free"
        );
    }

    // [Your Turn] discount: digivolving into a hand ＜Digi-Burst＞ Digimon, suspend Yoshino → cost −1.
    #[test]
    fn digiburst_digivolve_discount_reduces_cost() {
        let reg = Registry::new(vec![&CARD, &BASE3, &BURST4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-BASE3"], false)); // the digivolving source (green Lv.3)
        g.players[0].battle.push(stack_of(9, &["BT4-095"], false)); // Yoshino (unsuspended)
        g.players[0].hand = vec!["T-BURST4".into()];
        g.players[0].deck = vec!["T-EGG".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // The WouldDigivolve discount window offers the suspend gate.
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = if d.prompt.label.as_ref() == Some(&DISCOUNT_GATE) {
                e.answer_choice(Answer::Bool(true)) // suspend Yoshino
            } else {
                e.answer_choice(Answer::Number(0))
            };
        }
        let c = e.committed();
        // Cost 4 − 1 = 3 ⇒ memory 10 → 7; Yoshino suspended.
        assert_eq!(c.memory, 7, "digivolve cost 4 reduced to 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "Yoshino suspended"
        );
    }
}
