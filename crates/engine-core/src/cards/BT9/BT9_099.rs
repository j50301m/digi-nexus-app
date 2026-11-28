//! BT9-099 Sunrise Buster（サンライズバスター） — Yellow/Red Option, play cost 5.
//! Effect: [Main] You may play 1 yellow or red Tamer card from your hand without paying its memory
//!         cost. Then, 1 of your opponent's Digimon gets -3000 DP for the turn for each yellow and/or
//!         red Tamer you have in play.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Both boxes share ONE run (`[Security]` = "Activate this card's [Main]
//! effect"):

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_099::DEBUFF_PICK;

/// "1 yellow or red Tamer card" — a Tamer whose PRINTED colours include Yellow or Red.
fn yellow_or_red_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && (d.printed_colors().contains(&Color::Yellow) || d.printed_colors().contains(&Color::Red))
}

/// N = the controller's yellow/red Tamers in play (EFFECTIVE colours, so a treated-as-yellow/red
/// Tamer counts).
fn yellow_red_tamers_in_play(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()) && {
                let cols = ctx.game.effective_colors(ctx.registry, &inst.iid());
                cols.contains(&Color::Yellow) || cols.contains(&Color::Red)
            }
        })
        .count()
}

fn main_sunrise(ctx: &Ctx) -> RunResult {
    if let Some(play) = pick_free_play_from_zones_step(ctx, &[Zone::Hand], yellow_or_red_tamer)? {
        return Ok(Outcome::then_sequence(vec![play], |ctx, _| {
            debuff_after_play(ctx)
        }));
    }
    debuff_after_play(ctx)
}

fn debuff_after_play(ctx: &Ctx) -> RunResult {
    let n = yellow_red_tamers_in_play(ctx) as i32;
    if n > 0 {
        let cands = ctx.all_digimons(Filter::opponent_digimon());
        if !cands.is_empty()
            && let Some(iid) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &DEBUFF_PICK)?
                .first()
                .cloned()
        {
            return Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000 * n,
                duration: Duration::ThisTurn,
            }]));
        }
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-099",
    name: "サンライズバスター",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Red],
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
                "[Main] You may play 1 yellow or red Tamer card from your hand without paying its memory cost. Then, 1 of your opponent’s Digimon gets -3000 DP for the turn for each yellow and/or red Tamer you have in play.",
                "【メイン】自分の手札から、黄か赤のテイマーカード1枚をコストを支払わずに登場できる。その後、このターンの間、相手のデジモン1体を自分の黄か赤のテイマー1体ごとにDP-3000。",
                "【主要】從我方手牌中，1張黃色或紅色馴獸師卡不需耗費消耗值即可登場。之後，在這個回合，每有1隻我方黃色或紅色馴獸師，對方1隻數碼寶貝的DP值-3000。",
                "【主要】可以从我方的手牌中，不支付费用登场1张黄色或红色驯兽师卡牌。此后，本回合中，我方的场上每存在1张黄色或红色驯兽师，对方1只数码宝贝的DP-3000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_sunrise(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_sunrise(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Digimon (the §4-22 colour source).
    static YEL: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static YEL_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YelTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: with 2 yellow/red Tamers already in play, the opponent Digimon takes -6000 DP
    // (2 × -3000). Decline the optional Tamer play to keep the count deterministic.
    #[test]
    fn main_debuffs_per_yellow_red_tamer() {
        let reg = Registry::new(vec![&CARD, &YEL, &RED_TAMER, &YEL_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-099".into()];
        g.players[0].battle.push(inst(1, "T-YEL")); // §4-22 colour source
        g.players[0].battle.push(inst(2, "T-RT")); // red Tamer in play
        g.players[0].battle.push(inst(3, "T-YT")); // yellow Tamer in play
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the Tamer play
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // 2 yellow/red Tamers → -6000 DP; base 8000 → effective 2000.
        let c = e.committed();
        let dp = crate::effective_dp(c, &reg, 10);
        assert_eq!(dp, 2000, "8000 - 2 × 3000 = 2000");
    }

    // [Main] with no yellow/red Tamer (and the play declined): clause (b) is skipped (N == 0).
    #[test]
    fn main_no_debuff_without_tamers() {
        let reg = Registry::new(vec![&CARD, &YEL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-099".into()];
        g.players[0].battle.push(inst(1, "T-YEL"));
        g.players[1].battle.push(inst(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut debuff_offered = false;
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
            if let DecisionKind::ChooseDigimon { options, .. } = &kind
                && options.contains(&10)
            {
                debuff_offered = true;
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(!debuff_offered, "N == 0 → no debuff target pick");
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            8000,
            "DP unchanged"
        );
    }

    // [Security]: the same Main effect runs when hit as a security card.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &YEL, &RED_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-YEL")); // attacker side colour
        g.players[1].battle.push(inst(10, "T-FOE"));
        g.players[0].battle.push(inst(2, "T-RT")); // p0's red Tamer → N = 1 for the [Security]
        g.players[0].security = vec!["BT9-099".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        // 1 red Tamer → -3000; 8000 → 5000.
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            5000,
            "[Security] applied -3000 (1 Tamer)"
        );
    }

    #[test]
    fn optional_tamer_play_finishes_before_debuff_choice() {
        static DUAL_SOURCE: CardDef = CardDef {
            number: "T-DUAL-SOURCE",
            name: "Dual Source",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        for play in [true, false] {
            let reg = Registry::new(vec![
                &CARD,
                &YEL,
                &RED_TAMER,
                &YEL_TAMER,
                &FOE,
                &DUAL_SOURCE,
            ]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 8;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, DUAL_SOURCE.number));
            g.players[0].battle.push(inst(2, YEL_TAMER.number));
            g.players[0].hand = vec![CARD.number.into(), "T-RT".into()];
            g.players[0].deck = vec![YEL.number.into(); 3];
            g.players[1].battle.push(inst(10, FOE.number));
            assert!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&Action::UseOption {
                        player: 0,
                        hand_idx: 0
                    })
            );
            let mut e = Engine::new(g, &reg);
            let mut result = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut saw_gate = false;
            let mut saw_debuff = false;
            for _ in 0..16 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                result = match d.kind.selection_kind().clone() {
                    DecisionKind::ChooseCards {
                        options, min: 0, ..
                    } => {
                        saw_gate = true;
                        let index = options.iter().position(|c| c == "T-RT").unwrap();
                        e.answer_choice(Answer::Indices(if play { vec![index] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        saw_debuff = true;
                        assert!(options.contains(&10));
                        assert_eq!(
                            e.game().players[0].battle.len(),
                            2 + usize::from(play),
                            "play completed before DP question"
                        );
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert_eq!(result, StepResult::Idle);
            assert!(saw_gate && saw_debuff);
            assert_eq!(
                crate::effective_dp(e.committed(), &reg, 10),
                FOE.dp.test_value() - 3000 * (1 + i32::from(play))
            );
            assert_eq!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == "T-RT")
                    .count(),
                usize::from(!play)
            );
        }
    }
}
