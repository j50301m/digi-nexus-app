//! EX4-067 Full Metal Blaze（フルメタルブレイズ） — Option / Blue / play cost 8.
//! [Effect]
//!   [Main] Return 2 of your opponent's level 4 or lower Digimon to their owners' hands. Then, if
//!     your opponent has 8 or more cards in their hand, return 1 of your opponent's level 6 or higher
//!     Digimon to the bottom of its owner's deck.
//! [Security] [Security] Activate this card's [Main] effect.
//! Q&A: Q3506 — the "8 or more cards" check is made AFTER the Lv≤4 returns (a 7-card hand that grows
//!   to 8 from the returns DOES trigger the second half).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_067::RETURN2_PICK;
use crate::decision::prompt::catalog::ex4_067::RETURN6_PICK;

fn full_metal_blaze(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let low = ctx.all_digimons(Filter::opponent_digimon().max_level(4));
    let mut ops: Vec<Op> = Vec::new();
    // "Return 2" — all when ≤2, else pick exactly 2.
    let returned: Vec<Iid> = if low.len() <= 2 {
        low
    } else {
        ctx.pick_from_iids_prompt(low, 2, 2, &RETURN2_PICK)?
    };
    let mut batch_targets = Vec::new();
    for iid in &returned {
        batch_targets.push(iid.clone());
    }
    ops.extend(
        Simultaneous::ReturnToHand {
            targets: batch_targets,
        }
        .into_ops(),
    );
    // "Then, if your opponent has 8 or more cards in their hand" — re-evaluated AFTER the returns
    // (Q3506) on the REAL hand. Adding `returned.len` to the pre-op count assumed every
    // return arrived: a Digimon carrying `Immunity::ReturnByEffects` (ST13-14, BT3-105, EX8-015)
    // never reaches the hand, and the sum then read "8 or more" for a hand still holding 7.
    if ops.is_empty() {
        return opp_hand_at_least_eight(ctx, opp); // nothing to return — an empty step 1 is just step 2
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _applied| {
        opp_hand_at_least_eight(ctx, opp)
    }))
}

/// "Then, if your opponent has 8 or more cards in their hand, return 1 of your opponent's level 6 or
/// higher Digimon to the bottom of the deck" — counted on the live hand.
fn opp_hand_at_least_eight(ctx: &Ctx, opp: Pid) -> RunResult {
    let hand_len = ctx.game.hand_len(opp);
    if hand_len < 8 {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(6),
        false,
        &RETURN6_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-067",
    name: "フルメタルブレイズ",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(8),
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
                "[Main] Return 2 of your opponent's level 4 or lower Digimon to their owners' hands. Then, if your opponent has 8 or more cards in their hand, return 1 of your opponent's level 6 or higher Digimon to the bottom of its owner's deck.",
                "【メイン】Lv.4以下の相手のデジモン2体を手札に戻す。その後、相手の手札が8枚以上なら、Lv.6以上の相手のデジモン1体をデッキの下に戻す。",
                "【主要】將對方2隻Lv.4以下的數碼寶貝放回手牌。之後，若對方手牌8張以上時，將對方1隻Lv.6以上的數碼寶貝放回卡組下面。",
                "【主要】将对方2只等级不高于Lv.4的数码宝贝放回到其手牌中。此后，若对方持有8张或更多手牌，则将对方1只Lv.6或更高等级的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| full_metal_blaze(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| full_metal_blaze(ctx),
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
        name: "BlueSource",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 that can't be returned by effects (the ST13-14 / BT3-105 family) — the return op
    // reports no move for it, so it never reaches the hand.
    static UNRETURNABLE: CardDef = CardDef {
        number: "T-UNRET",
        name: "Unretmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_pctx| {
                vec![Modifier::Immune(Immunity::ReturnByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Q3506: opponent has 7 cards, we return their 2 Lv.3 to hand (→9), so the "8+" half fires and
    // returns their Lv.6 to the deck bottom.
    // [Security] (effect index 1): the checked Option runs the same [Main] body — returning the
    // opponent's ≤Lv.4 Digimon to hand.
    #[test]
    fn security_runs_the_main_body() {
        let reg = Registry::new(vec![&CARD, &BSRC, &LOW, &HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, "T-HIGH")); // Lv.6 attacker — not a return target
        g.players[1].battle.push(inst(10, "T-LOW")); // Lv.3 — returned
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-067".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤Lv.4 opponent Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].hand,
            vec!["T-LOW".to_string()],
            "…back to its owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the Lv.6 attacker stayed (their hand is far under 8 cards)"
        );
    }

    #[test]
    fn returns_two_low_then_high_at_eight_cards() {
        let reg = Registry::new(vec![&CARD, &BSRC, &LOW, &HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-067".into()];
        g.players[0].battle.push(inst(1, "T-BSRC")); // blue source (colour req)
        g.players[1].battle.push(inst(10, "T-LOW"));
        g.players[1].battle.push(inst(11, "T-LOW"));
        g.players[1].battle.push(inst(12, "T-HIGH")); // Lv.6 (the deck-bottom target)
        g.players[1].hand = vec!["T-FILL".into(); 7]; // 7 + 2 returned = 9 ≥ 8
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The 2-return offers the two Lv.3; the Lv.6 return offers iid 12.
                    if options.contains(&12) {
                        e.answer_choice(Answer::Iids(vec![12]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10, 11]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "both Lv.3 returned to hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.6 was returned to deck"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-HIGH"),
            "…to the deck bottom"
        );
    }

    // Blocked step 1: one of the two Lv.3 targets can't be returned by effects (§15-1-3),
    // so only ONE card actually reaches the opponent's hand: 6 + 1 = 7, and the "8 or more" half
    // does not fire. The old code added `returned.len()` to the pre-op count and read 8.
    #[test]
    fn a_blocked_return_is_not_counted_into_the_hand() {
        let reg = Registry::new(vec![&CARD, &BSRC, &LOW, &UNRETURNABLE, &HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-067".into()];
        g.players[0].battle.push(inst(1, "T-BSRC"));
        g.players[1].battle.push(inst(10, "T-LOW"));
        g.players[1].battle.push(inst(11, "T-UNRET")); // immune to the return
        g.players[1].battle.push(inst(12, "T-HIGH"));
        g.players[1].hand = vec!["T-FILL".into(); 6]; // 6 + 1 real return = 7 (< 8)
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if options.contains(&12) {
                        e.answer_choice(Answer::Iids(vec![12]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10, 11]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the immune Lv.3 stayed on the board"
        );
        assert_eq!(
            c.players[1].hand.len(),
            7,
            "only one return arrived, so the hand is at 7, not 8"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the hand never reached 8, so the Lv.6 was not returned to the deck"
        );
    }

    // Below 8 cards after the returns → the Lv.6 return does NOT fire.
    #[test]
    fn no_high_return_below_eight() {
        let reg = Registry::new(vec![&CARD, &BSRC, &LOW, &HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-067".into()];
        g.players[0].battle.push(inst(1, "T-BSRC"));
        g.players[1].battle.push(inst(10, "T-LOW"));
        g.players[1].battle.push(inst(12, "T-HIGH"));
        g.players[1].hand = vec!["T-FILL".into(); 2]; // 2 + 1 returned = 3 < 8
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.6 stayed (hand < 8)"
        );
    }
}
