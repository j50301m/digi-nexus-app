//! BT18-068 Wisemon（ワイズモン） — Digimon / Black / Lv.5 / DP 6000 / play cost 6 / Ultimate / Virus / [Wizard].
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!           opponent to attack it instead.)
//!         [On Play] [When Digivolving] Reveal the top 5 cards of your or your opponent's deck. Return
//!           the revealed cards to the top or the bottom of the deck.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_068::MODE_OPP_DECK;
use crate::decision::prompt::catalog::bt18_068::MODE_YOUR_DECK;
use crate::decision::prompt::catalog::bt18_068::SIDE_MODE;

fn reveal_top5_reorder(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    // "your or your opponent's deck" — the activating player picks the side. Only offer a side whose
    // deck is non-empty.
    let my_n = ctx.game.deck_len(me);
    let opp_n = ctx.game.deck_len(opp);
    let side = match (my_n, opp_n) {
        (0, 0) => return Ok(Outcome::Nothing),
        (0, _) => opp,
        (_, 0) => me,
        // Both decks non-empty — the activating player picks the side.
        _ if ctx.pick_mode_prompt(&[&MODE_YOUR_DECK, &MODE_OPP_DECK], &SIDE_MODE)? == 0 => me,
        _ => opp,
    };
    Ok(Outcome::reveal(
        side,
        5,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let mut to_top_offsets = Vec::new();
            for card in &reveal {
                let prompt = crate::decision::prompt::catalog::bt18_068::RETURN_REVEALED_POSITION
                    .for_revealed(card);
                if ctx.with_revealed(&reveal, ctx.choose_yesno_prompt(&prompt))? {
                    to_top_offsets.push(card.offset);
                }
            }
            Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
                batch,
                to_top_offsets,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-068",
    name: "ワイズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Reveal the top 5 cards of your or your opponent's deck. Return the revealed cards to the top or the bottom of the deck.",
            "【登場時】【進化時】自分/相手のデッキの上から5枚オープンする。オープンしたカードをデッキの上か下だけに戻す。",
            "【登場時】【進化時】從我方/對方卡組最上面翻開5張卡片。將翻開的卡片只放回卡組上面或下面。",
            "【登场时】【进化时】翻开我方/对方卡组最上方的5张卡牌。翻开的卡牌仅放回到其卡组最上方或最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_top5_reorder(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_top5_reorder(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static A: CardDef = CardDef {
        number: "T-A",
        name: "Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static B: CardDef = CardDef {
        number: "T-B",
        name: "Bmon",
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

    #[test]
    fn has_printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT18-068"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞"
        );
    }

    // [When Digivolving]: reveal the controller's own top 5, return all to the bottom (no card to top).
    #[test]
    fn reveals_own_deck_and_returns_to_bottom() {
        let reg = Registry::new(vec![&CARD, &SRC4, &A, &B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"])); // Lv.4 source
        g.players[0].hand = vec!["BT18-068".into()];
        // deck top→bottom: A is on top (tail). After §8-1-3 digivolve draw, top changes; we only assert
        // the revealed cards stay in the deck (count unchanged, none trashed).
        g.players[0].deck = vec![
            "T-B".into(),
            "T-B".into(),
            "T-A".into(),
            "T-A".into(),
            "T-A".into(),
            "T-B".into(),
        ];
        g.ensure_card_ids();
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Number(0))
                } // own deck
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    resume_with_reveal_order(&mut e, Answer::Bool(false))
                } // each to bottom
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // §8-1-3 draw moved one card to the hand; the rest of the revealed cards stayed in the deck.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "no revealed card was trashed (only the digivolve draw left)"
        );
    }

    // [On Play]: reveal the OPPONENT's top 5, return the topmost revealed card to the TOP so it stays
    // the next draw; the rest go to the bottom (deck count unchanged).
    #[test]
    fn reveals_opponent_deck_and_returns_top_card_to_top() {
        let reg = Registry::new(vec![&CARD, &A, &B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-068".into()];
        // opponent deck top→bottom (offset 0 = tail = top): A, B, A, B, A.
        g.players[1].deck = vec![
            "T-A".into(),
            "T-B".into(),
            "T-A".into(),
            "T-B".into(),
            "T-A".into(),
        ];
        let opp_before = g.players[1].deck.len();
        g.ensure_card_ids();
        let opp_top_before = g.players[1].deck.last().cloned();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut yesno_seen = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Number(1))
                } // opponent deck
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    // only the FIRST revealed card (offset 0) goes to the top; the rest to the bottom.
                    assert!(
                        e.events()
                            .iter()
                            .any(|event| matches!(event, ClientEvent::Revealed { .. })),
                        "the whole reveal is public before assigning its first destination"
                    );
                    yesno_seen += 1;
                    resume_with_reveal_order(&mut e, Answer::Bool(yesno_seen == 1))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].deck.len(),
            opp_before,
            "all revealed opponent cards returned to the deck"
        );
        assert_eq!(
            c.players[1].deck.last().cloned(),
            opp_top_before,
            "the topmost revealed card was kept on top"
        );
    }
}
