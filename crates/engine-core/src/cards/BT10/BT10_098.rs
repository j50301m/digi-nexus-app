//! BT10-098 Plasma Deckerdra Launcher（プラズマデッカードランチャー） — Blue Option, play cost 7.
//! Effect: When you would use this card, if your opponent has 2 or more Digimon in play, reduce the
//!         cost by 2.
//!         [Main] Return 1 of your opponent's level 6 or higher Digimon to its owner's hand.
//! Inherited: (none)
//! Security: [Security] Return 1 of your opponent's Digimon to its owner's hand.
//!
//! Whole-card ownership. Boxes:
//! - `play_cost_mods`: −2 use cost while the opponent has 2 or more battle-area Digimon (a board
//!   read in the `PlayCostMod` closure — BT2-099 / BT9-097 idiom).
//! - `[Main]` (`ActiveAt::Hand`): return 1 opponent **level 6 or higher** Digimon to its owner's
//!   hand (`Op::ReturnToHand`, `Filter::opponent_digimon().min_level(6)`).
//! - `[Security]` (`ActiveAt::Security`): return 1 opponent Digimon (ANY level) to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_098::BOUNCE_ANY;
use crate::decision::prompt::catalog::bt10_098::BOUNCE_LV6;

/// `play_cost_mods`: −2 while the opponent has 2+ battle-area Digimon.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let opp = 1 - pctx.controller;
    let count = pctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_digimon())
        })
        .count();
    if count >= 2 { 2 } else { 0 }
}

fn main_bounce(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().min_level(6), false, &BOUNCE_LV6)?
    {
        return Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]));
    }
    Ok(Outcome::Nothing)
}

fn security_bounce(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &BOUNCE_ANY)? {
        return Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT10-098",
    name: "プラズマデッカードランチャー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(7),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Return 1 of your opponent's Digimon to its owner's hand.",
                "【セキュリティ】相手のデジモン1体を手札に戻す。",
                "【安全區】將對方1隻數碼寶貝放回手牌。",
                "【安防】将对方的1只数码宝贝放回到其手牌中。",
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
                "[Main] Return 1 of your opponent's level 6 or higher Digimon to its owner's hand.",
                "【メイン】Lv.6以上の相手のデジモン1体を手札に戻す。",
                "【主要】將對方1隻Lv.6以上的數碼寶貝放回手牌。",
                "【主要】将对方1只Lv.6或更高等级的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_bounce(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // play_cost_mods: −2 when the opponent has 2+ Digimon.
    #[test]
    fn cost_reduced_when_opponent_has_two_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE5]);
        let mut g = Game::new();
        g.players[1].battle.push(inst(10, "T-F5"));
        g.players[1].battle.push(inst(11, "T-F5"));
        let pctx = |g: &Game, reg: &Registry| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, reg, crate::Iid::MAX, 0))
        };
        assert_eq!(pctx(&g, &reg), 2);
        // One Digimon → no reduction.
        g.players[1].battle.pop();
        assert_eq!(pctx(&g, &reg), 0);
    }

    // [Main]: only a level 6+ opponent Digimon is offered, and it is bounced.
    #[test]
    fn main_bounces_lv6_plus_only() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE6, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-098".into()];
        g.players[0].battle.push(inst(1, "T-BLU")); // §4-22 colour source
        g.players[1].battle.push(inst(10, "T-F6")); // Lv.6 → bounceable
        g.players[1].battle.push(inst(11, "T-F5")); // Lv.5 → not bounceable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv.6+ offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.6 bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-F6"),
            "returned to owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 untouched"
        );
    }

    // [Security]: bounces an opponent Digimon of any level.
    #[test]
    fn security_bounces_any_level() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-BLU"));
        g.players[1].battle.push(inst(10, "T-F5")); // Lv.5 — any level is fine for [Security]
        g.players[0].security = vec!["BT10-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] bounced Lv.5"
        );
    }
}
