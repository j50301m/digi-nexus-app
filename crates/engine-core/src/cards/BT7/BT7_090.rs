//! BT7-090 Kota Domoto（堂本コータ） — Black Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 memory or less, set your memory to 3.
//!         [On Play] Reveal the top 4 cards of your deck. Add 1 card with [X-Antibody] in its traits
//!           among them to your hand. Place the remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: §6-2-1-1.

use crate::card_query::catalog::bt7_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_090::ADD_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // §6-2-1-1 turn-player-only emit already scopes "your turn"; gate on "2 memory or less".
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// "a card with [X-Antibody] in its traits" — the reveal-add predicate (the §A7 rule-trait view).
/// "card" (not "Digimon card") → no card-type restriction.
fn x_antibody(r: &RevealedCard) -> bool {
    r.matches_trait(&query::TRAIT_EXACT_X_ANTIBODY)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed_where(ctx, &revealed, x_antibody, &ADD_PICK)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            // Default routing of the owned reveal batch = the unselected revealed cards go to the deck BOTTOM.
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-090",
    name: "堂本コータ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 memory or less, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [X-Antibody] in its traits among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の特徴に「X抗体」を持つカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中1張擁有「X抗體」特徵的卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“X抗体”特征的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-r2",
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
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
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

    static XCARD: CardDef = CardDef {
        number: "T-X",
        name: "Xmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_3_when_2_or_fewer() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 2;
        g.memory = 1; // p0's POV: 1 (≤ 2) → set to 3
        g.players[0].battle.push(inst(1, &["BT7-090"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Start of Your Turn]: above 2 → untouched.
    #[test]
    fn start_of_turn_no_change_above_2() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 2;
        g.memory = 4; // > 2 → untouched
        g.players[0].battle.push(inst(1, &["BT7-090"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "memory unchanged");
    }

    // [On Play]: reveal top 4, add the [X-Antibody] card, the other 3 go to the deck bottom.
    #[test]
    fn on_play_reveals_adds_x_antibody_rest_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &XCARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT7-090".into()];
        // Top 4 (tail = top): X at o0, then 3 plains; a 5th card stays untouched at the bottom.
        g.players[0].deck = vec![
            "T-PLN".into(), // bottom (index 0) — untouched 5th-from-top
            "T-PLN".into(),
            "T-PLN".into(),
            "T-PLN".into(),
            "T-X".into(), // top (tail)
        ];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                    assert_eq!(options.len(), 1, "only the [X-Antibody] card is addable");
                    e.answer_choice(Answer::Indices(vec![0]))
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
            c.players[0].hand.iter().any(|x| x == "T-X"),
            "the [X-Antibody] card was added to hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PLN"),
            "no plain card added"
        );
        // -1 (X added to hand): the 3 revealed plains routed to the deck bottom (none trashed).
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "only the added card left the deck"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "the rest go to the deck bottom, NOT the trash"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[1].security = vec!["BT7-090".into()];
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
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT7-090".to_string()]),
            "Kota was played from security for free"
        );
        assert!(c.players[1].security.is_empty());
    }
}
