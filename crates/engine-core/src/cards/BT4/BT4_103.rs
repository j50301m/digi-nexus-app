//! BT4-103 Full Moon Blaster（フルムーンブラスター） — Blue Option, play cost 5.
//! Effect: [Main] Return 1 of your opponent's level 5 or lower Digimon to its owner's hand. If your
//!         opponent has 8 or more cards in their hand, instead return 1 of your opponent's level 5
//!         or lower Digimon to the bottom of its owner's deck. Trash all of the digivolution cards
//!         of that Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` (`When::Main`/`When::Security`, one body): one branch chosen by the opponent's hand
//!   size at activation. If the opponent has ≥8 cards in hand, return 1 opponent Lv.5-or-lower
//!   Digimon to the BOTTOM of their deck (`Op::ReturnToDeckBottom`); otherwise to the HAND
//!   (`Op::ReturnToHand`). Either way §4-7-8 trashes the bounced Digimon's digivolution + link cards
//!   automatically. Q1267: the branch is decided ONCE at activation — a return-to-hand that pushes
//!   the opponent to 8 cards does NOT re-trigger the deck-bottom branch.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_103::RETURN_PICK;

fn full_moon(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // Q1267: decide the branch ONCE, at activation, by the opponent's CURRENT hand size.
    let to_deck = ctx.game.hand_len(opp) >= 8;
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &RETURN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![if to_deck {
        Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }
    } else {
        Op::ReturnToHand { iid: target }
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-103",
    name: "フルムーンブラスター",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Return 1 of your opponent's level 5 or lower Digimon to its owner's hand. If your opponent has 8 or more cards in their hand, instead return 1 of your opponent's level 5 or lower Digimon to the bottom of its owner's deck. Trash all of the digivolution cards of that Digimon.",
                "【メイン】Lv.5以下の相手のデジモン1体を手札に戻す。相手の手札が8枚以上のとき、代わりにLv.5以下の相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】將對方1隻LV5以下的數碼寶貝放回手牌。對方的手牌有8張卡片以上時，則將對方1隻LV5以下的數碼寶貝放回卡組下面。廢除該數碼寶貝持有的進化元卡。",
                "【主要】将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中。当对方持有8张或更多的手牌时，则效果改为将对方1只等级不高于Lv.5的数码宝贝放回到其卡组最下方。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| full_moon(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| full_moon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BSRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Blue Source",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TGT: CardDef = CardDef {
        number: "T-TGT",
        name: "ターゲットモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT4-103".into()];
        g.players[0].battle.push(inst(1, &["T-BSRC"])); // blue source
        g.players[1].battle.push(inst(10, &["T-EGG", "T-TGT"])); // Lv.5 with a digivolution card
        g
    }

    // Opponent with < 8 cards → return to HAND (its digivolution card is trashed, §4-7-8).
    #[test]
    fn returns_to_hand_when_under_eight() {
        let reg = Registry::new(vec![&CARD, &BSRC, &EGG, &TGT]);
        let mut g = base();
        g.players[1].hand = vec!["T-TGT".into()]; // 1 card
        let mut e = Engine::new(g, &reg);
        // A mandatory pick prompts even with a single candidate — drive the decision.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-TGT"),
            "top returned to hand"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-EGG"),
            "digivolution card trashed"
        );
    }

    // effect[1] [Security]: activates the same return body off a security check — the attacker
    // (Lv.5, under 8 hand cards) is returned to hand, its under-card trashed.
    #[test]
    fn security_returns_the_attacker_to_hand() {
        let reg = Registry::new(vec![&CARD, &EGG, &TGT]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-EGG", "T-TGT"])); // Lv.5 with a digivolution card
        g.players[1].hand = vec!["T-TGT".into()]; // under 8 → hand branch
        g.players[0].security = vec!["BT4-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker left the field via [Security]"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-TGT"));
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
    }

    // Opponent with ≥ 8 cards → return to DECK BOTTOM instead.
    #[test]
    fn returns_to_deck_bottom_when_eight_or_more() {
        let reg = Registry::new(vec![&CARD, &BSRC, &EGG, &TGT]);
        let mut g = base();
        g.players[1].hand = (0..8)
            .map(|_| "T-TGT".to_string())
            .map(Into::into)
            .collect(); // 8 cards
        let before_hand = g.players[1].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        // The top went to the deck bottom (index 0), not the hand.
        assert_eq!(c.players[1].hand.len(), before_hand, "hand size unchanged");
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-TGT")
        );
        assert!(c.players[1].trash.iter().any(|x| x == "T-EGG"));
    }
}
