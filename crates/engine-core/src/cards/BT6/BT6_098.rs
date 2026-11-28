//! BT6-098 Raddle Star（レドルスター） — Blue Option, play cost 5.
//! Effect: [Main] Return 1 of your opponent's level 5 or lower Digimon to its owner's hand. If your
//!         opponent has 3 or more Digimon in play, return 1 of your opponent's Digimon to the
//!         bottom of its owner's deck instead. Trash all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]` / `[Security]` (shared body): a single bounce whose destination + candidate set
//!   depend on the opponent's Digimon count at resolution. With ≥3 opp Digimon: return ANY 1 of
//!   their Digimon to the bottom of its owner's DECK (`Op::ReturnToDeckBottom`, "instead"). Else:
//!   return 1 of their Lv≤5 Digimon to its owner's HAND (`Op::ReturnToHand`). Both ops §4-7-8 trash
//!   the returned card's digivolution + link cards at the same time, so "Trash all of the
//!   digivolution cards" is intrinsic (no separate op). No eligible target ⇒ nothing happens.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_098::RETURN_DECK_PICK;
use crate::decision::prompt::catalog::bt6_098::RETURN_HAND_PICK;

fn return_body(ctx: &Ctx) -> RunResult {
    // "If your opponent has 3 or more Digimon in play, return 1 … to the bottom of its owner's
    // deck instead." — the higher-impact branch REPLACES the base hand-return.
    if ctx.all_digimons(Filter::opponent_digimon()).len() >= 3 {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RETURN_DECK_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        return Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }]));
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(5),
        false,
        &RETURN_HAND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-098",
    name: "レドルスター",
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
                "[Main] Return 1 of your opponent's level 5 or lower Digimon to its owner's hand. If your opponent has 3 or more Digimon in play, return 1 of your opponent's Digimon to the bottom of its owner's deck instead. Trash all of the digivolution cards of that Digimon.",
                "【メイン】Lv.5以下の相手のデジモン1体を手札に戻す。相手のデジモンが3体以上いるとき、代わりに相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【主要】將對方1隻Lv.5以下的數碼寶貝放回手牌。場上存在對方的數碼寶貝3隻以上時，則將對方1隻數碼寶貝放回卡組下面。廢除該數碼寶貝持有的進化元卡。",
                "【主要】将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中。当对方的场上存在3只或更多数码宝贝时，则效果改为将对方的1只数码宝贝放回到其卡组最下方。丢弃该数码宝贝的所有进化源。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| return_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A BLUE Digimon on the user's field satisfies the §4-22 colour requirement for this Blue Option.
    static USER_BLUE: CardDef = CardDef {
        number: "T-UBLU",
        name: "Userbluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Fewer than 3 opp Digimon → return a Lv≤5 to hand; its digivolution card is trashed (§4-7-8).
    #[test]
    fn under_three_returns_lv5_to_hand_trashing_under() {
        let reg = Registry::new(vec![&CARD, &LV5, &UNDER, &USER_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-098".into()];
        g.players[0].battle.push(stack_of(1, &["T-UBLU"])); // §4-22: a blue Digimon to use the blue Option
        g.players[1].battle.push(stack_of(20, &["T-UND", "T-L5"])); // top Lv5 over a Lv4 under-card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Digimon left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-L5"),
            "the top returned to hand"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UND"),
            "its under-card trashed (§4-7-8)"
        );
    }

    // effect[1] [Security]: activates the same return body off a security check — the attacker
    // (Lv.5, sole opponent Digimon) is returned to hand, its under-card trashed.
    #[test]
    fn security_returns_the_attacker_to_hand() {
        let reg = Registry::new(vec![&CARD, &LV5, &UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-UND", "T-L5"])); // top Lv5 over a Lv4 under-card
        g.players[0].security = vec!["BT6-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker left the field via [Security]"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-L5"));
        assert!(c.players[1].trash.iter().any(|x| x == "T-UND"));
    }

    // 3+ opp Digimon → ANY 1 goes to the bottom of the deck (even a Lv6).
    #[test]
    fn three_or_more_returns_any_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &LV5, &LV6, &USER_BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT6-098".into()];
        g.players[0].battle.push(stack_of(1, &["T-UBLU"])); // §4-22: a blue Digimon to use the blue Option
        g.players[1].battle.push(stack_of(20, &["T-L6"])); // Lv6 — only reachable via the deck branch
        g.players[1].battle.push(stack_of(21, &["T-L5"]));
        g.players[1].battle.push(stack_of(22, &["T-L5"])); // 3 total
        g.players[1].deck = vec!["T-L5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv6 left the field"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-L6"),
            "to deck bottom"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "T-L6"),
            "not to hand on the deck branch"
        );
    }
}
