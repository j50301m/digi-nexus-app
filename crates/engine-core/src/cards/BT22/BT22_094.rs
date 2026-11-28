//! BT22-094 Yuugo Kamishiro（神代勇吾） — Tamer / White / play cost 3 / [CS].
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [CS] trait among them to the
//!     hand. Return the rest to the bottom of the deck.
//!   [Your Turn] When any of your Digimon or Tamers with the [CS] trait would be played, by returning
//!     this Tamer to the bottom of the deck, reduce the play cost by 2.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)

use crate::card_query::catalog::bt22_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_094::ADD_PICK;
use crate::decision::prompt::catalog::bt22_094::REDUCE_GATE;

/// A [CS]-trait card (the reveal-add target — any card type).
fn cs_card(r: &RevealedCard) -> bool {
    r.matches_trait(&query::PRINTED_1)
}

/// A [CS]-trait Digimon or Tamer card (the would-be-played reduction subject).
fn cs_digimon_or_tamer(d: &impl CardTraits) -> bool {
    (d.is_digimon_card() || d.is_tamer_card())
        && crate::card_query::catalog::bt22_094::PRINTED_1.matches(&d)
}

/// `[On Play]`: reveal top 3, add 1 [CS] card to hand, return the rest to the deck bottom.
fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, cs_card, &ADD_PICK)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// `[Your Turn]` `When::WouldBePlayed` board reactor: when your [CS] Digimon/Tamer would be played, by
/// returning this Tamer to the deck bottom, reduce the play cost by 2.
static ON_CS_WOULD_BE_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller
            || !own_play_matches(ctx, None, |d| cs_digimon_or_tamer(&d))
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(2)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-094",
    name: "神代勇吾",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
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
                "[Security] Play this card without paying the cost.",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [CS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「CS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「CS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“CS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon or Tamers with the [CS] trait would be played, by returning this Tamer to the bottom of the deck, reduce the play cost by 2.",
                "【自分のターン】特徴に「CS」を持つ自分のデジモン/テイマーが登場するとき、このテイマーをデッキの下に戻すことで、支払う登場コスト-2。",
                "【我方回合】我方擁有「CS」特徵的數碼寶貝/馴獸師登場時，將此馴獸師放回卡組下面，耗費登場消耗值-2。",
                "【我方的回合】当我方拥有“CS”特征的数码宝贝/驯兽师将要登场时，可将此驯兽师放回到卡组的最下方，并使需支付的登场费用-2。",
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
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_CS_WOULD_BE_PLAYED_STAGES,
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

    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static NON_CS: CardDef = CardDef {
        number: "T-NON",
        name: "Nonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3, add the [CS] card, rest to the deck bottom.
    #[test]
    fn on_play_reveals_and_adds_cs() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &NON_CS, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-094".into()];
        // Vec order = bottom → top: reveal sees T-CSD (offset 0), T-NON (1), T-FILL (2).
        g.players[0].deck = vec!["T-FILL".into(), "T-NON".into(), "T-CSD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CSD"),
            "the [CS] card was added to hand"
        );
    }

    // [Your Turn] WouldBePlayed: playing a [CS] Digimon (cost 5) with Yuugo out → return Yuugo, cost 3 paid.
    #[test]
    fn cs_play_reduced_by_returning_yuugo() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-094"])); // Yuugo on the board
        g.players[0].hand = vec!["T-CSD".into()]; // a [CS] Digimon, play cost 5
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].deck.first().map(|card| card.as_str()) == Some("BT22-094"),
            "Yuugo returned to the deck bottom as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CSD")),
            "the [CS] Digimon was played"
        );
        assert_eq!(c.memory, -3, "play cost 5 reduced by 2 → 3 paid");
    }

    // [Security] (effect index 2): a checked Yuugo is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-CSD"])); // attacker
        g.players[0].security = vec!["BT22-094".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-094".to_string()]),
            "Yuugo entered the field as a Tamer from security"
        );
    }
}
