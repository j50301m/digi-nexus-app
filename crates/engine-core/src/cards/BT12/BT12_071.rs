//! BT12-071 AncientWisemon（エンシェントワイズモン） — Digimon / Black / Lv.6 / DP 13000 / play 13 / digivolve Black Lv.5: cost 5
//! Form: Mega · Attribute: Virus · Traits: [Ancient Mutant]/[Ten Warriors]
//! [Effect] [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, you may reveal the
//!          top 3 cards of your deck. Play 1 black card with a play cost of 6 or less among them
//!          without paying the cost. Trash the rest.
//!          [On Deletion] You may play 1 black level 4 or lower card with the [Hybrid] trait from your
//!          hand without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2211 — a revealed card whose PRINTED play cost is 7+ can't be played even if another effect
//!      could reduce it to ≤6 (the ≤6 gate reads the printed cost, not a reduced one).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_071::ON_DEL_GATE;
use crate::decision::prompt::catalog::bt12_071::PLAY_PICK;
use crate::decision::prompt::catalog::bt12_071::REVEAL_GATE;

/// "a black card with a play cost of 6 or less" — printed-cost gate (Q2211: not a reduced cost). Any
/// card type (the text says "card", not "Digimon").
fn black_le6(d: &impl CardFacts) -> bool {
    d.printed_colors().contains(&Color::Black) && d.is_play_cost_at_most(6)
}

/// "a black level 4 or lower card with the [Hybrid] trait".
fn black_hybrid_le4(d: &impl CardTraits) -> bool {
    d.printed_colors().contains(&Color::Black)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt12_071::TRAIT_EXACT_1.matches(&d)
}

fn when_opponent_attacks(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "you may reveal the top 3 cards" — the optional reveal gate.
    ctx.activate_selection(&REVEAL_GATE, |_ctx| {
        Ok(Outcome::reveal(
            p,
            3,
            RevealRemainder::Trash,
            |ctx, batch| {
                let reveal = ctx.revealed(&batch.clone());
                let chosen = ctx.for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(ctx, &reveal, black_le6, 1, 1, &PLAY_PICK),
                )?;
                let mut ops: Vec<Op> = chosen
                    .into_iter()
                    .map(|offset| Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    })
                    .collect();
                ops.push(Op::TrashRevealed { batch });
                Ok(Outcome::Sequence(ops))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], |d| black_hybrid_le4(&d), &ON_DEL_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT12-071",
    name: "エンシェントワイズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_MUTANT,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 black level 4 or lower card with the [Hybrid] trait from your hand without paying the cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ黒のLv.4以下のカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵黑色Lv.4以下的卡片不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征且等级不高于Lv.4的黑色卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, you may reveal the top 3 cards of your deck. Play 1 black card with a play cost of 6 or less among them without paying the cost. Trash the rest.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分のデッキの上から3枚オープンできる。その中の黒の登場コスト6以下のカード1枚をコストを支払わずに登場させる。残りは破棄する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可以從我方卡組最上面翻開3張卡片。其中1張黑色登場消耗值6以下的卡片不需耗費消耗值即可登場。廢除其餘卡片。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以翻开我方卡组最上方的3张卡牌。不支付费用登场其中1张登场费用不高于6的黑色卡牌。剩余的卡牌丢弃。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_opponent_attacks(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLACK6: CardDef = CardDef {
        number: "T-B6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BLACK7: CardDef = CardDef {
        number: "T-B7",
        name: "Black7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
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
    static HYBRID4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybrid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn cost_gate_reads_printed_cost() {
        assert!(black_le6(&BLACK6));
        assert!(
            !black_le6(&BLACK7),
            "Q2211: printed cost 7 fails the ≤6 gate"
        );
    }

    // [Opponent's Turn][OPT]: opp attacks → reveal 3 → play the black ≤6 → trash rest.
    #[test]
    fn opp_attack_reveals_and_plays_black_le6() {
        let reg = Registry::new(vec![&CARD, &BLACK6, &BLACK7, &FILLER, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-071"], false)); // the reactor (p0)
        // p0's deck top 3 = BLACK6 (offset0), BLACK7 (offset1), FILLER (offset2).
        g.players[0].deck = vec!["T-FILL".into(), "T-B7".into(), "T-B6".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"], false)); // opp attacker
        g.players[0].security = vec!["T-FILL".into()]; // defender absorbs the attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!(
                        (min, max),
                        (1, 1),
                        "reveal is optional, eligible play is mandatory"
                    );
                    assert!(e.game().players[0].deck.is_empty());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B6")),
            "BLACK6 played free"
        );
        // The unplayed revealed cards (BLACK7, FILLER) trashed.
        assert!(c.players[0].trash.iter().any(|x| x == "T-B7"));
        assert!(c.players[0].trash.iter().any(|x| x == "T-FILL"));
    }

    static BIGOPP: CardDef = CardDef {
        number: "BIGOPP",
        name: "Bigopp",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    // [On Deletion]: play a black Lv≤4 [Hybrid] from hand free.
    #[test]
    fn on_deletion_plays_black_hybrid_le4() {
        let reg = Registry::new(vec![&CARD, &HYBRID4, &BIGOPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        // AncientWisemon (13000) attacks a suspended bigger opp → loses → deleted → [On Deletion].
        g.players[0].battle.push(inst(1, &["BT12-071"], false));
        g.players[0].hand = vec!["T-H4".into()];
        g.players[1].battle.push(inst(20, &["BIGOPP"], true)); // suspended 20000 DP → wins
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "AncientWisemon deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-H4")),
            "black Lv≤4 [Hybrid] played from hand on deletion"
        );
    }
    #[test]
    fn declining_reveal_neither_publicizes_nor_moves_deck_cards() {
        let reg = Registry::new(vec![&CARD, &BLACK6, &BLACK7, &FILLER, &OPP4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &[CARD.number], false));
        let deck: Vec<String> = vec![
            FILLER.number.into(),
            BLACK7.number.into(),
            BLACK6.number.into(),
        ];
        g.players[0].deck = (deck.clone()).into_iter().map(Into::into).collect();
        g.players[0].security = vec![FILLER.number.into()];
        g.players[1].battle.push(inst(10, &[OPP4.number], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].deck, deck);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { .. }))
        );
        assert!(e.committed().players[0].security.is_empty());
    }
}
