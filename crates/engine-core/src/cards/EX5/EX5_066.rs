//! EX5-066 Phoebus Blow（フォイボス・ブロウ） — Option / Red / play cost 6 / [Light Fang].
//! [Effect]
//!   [Main] Delete 1 of your opponent's Digimon with the lowest DP. Then, if you have a Tamer,
//!     return 1 Digimon card with the [Light Fang], [Night Claw] or [Galaxy] trait from your trash
//!     to the hand.
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q3671 — the "Then, if you have a Tamer, return …" clause activates even when the opponent
//!   has no Digimon (so it is NOT gated on the delete succeeding).
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[1] `[Security]`: the SAME `[Main]` body runs (BT9-105 "Activate this card's [Main]").
//!
//! References: §2-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_066::DELETE_LOWEST_PICK;
use crate::decision::prompt::catalog::ex5_066::RETURN_PICK;

/// "a Digimon card with the [Light Fang], [Night Claw] or [Galaxy] trait" (any one qualifies).
fn light_fang_night_claw_galaxy_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex5_066::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_066::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::ex5_066::TRAIT_EXACT_3.matches(&d))
}

/// `[Main]` (also `[Security]`): delete 1 opponent lowest-DP Digimon, then — if you have a Tamer —
/// return 1 [Light Fang]/[Night Claw]/[Galaxy] Digimon card from the trash to the hand.
fn phoebus_blow(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 of your opponent's Digimon with the lowest DP."
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|i| ctx.dp(i)));
    if min_dp.exists() {
        let lowest: Vec<Iid> = opps.into_iter().filter(|i| ctx.dp(i) == min_dp).collect();
        let target = match lowest.as_slice() {
            [only] => Some(only.clone()),
            _ => ctx
                .pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
                .into_iter()
                .next(),
        };
        if let Some(iid) = target {
            ops.push(Op::Delete { iid });
        }
    }
    if ops.is_empty() {
        return_trait_digimon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            return_trait_digimon(ctx)
        }))
    }
}

fn return_trait_digimon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if you have a Tamer, return 1 … Digimon card from your trash to the hand." (Q3671: this
    // runs regardless of the delete's outcome.)
    let has_tamer = controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer());
    if has_tamer {
        let p = ctx.controller;
        let cands: Vec<(usize, CardId)> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(light_fang_night_claw_galaxy_digimon)
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if !cands.is_empty() {
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            if let Some((idx, _)) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            {
                ops.push(Op::MoveToHand {
                    player: p,
                    zone: CardZone::Trash,
                    indices: vec![idx],
                });
            }
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX5-066",
    name: "フォイボス・ブロウ",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::LIGHT_FANG],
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
                "[Main] Delete 1 of your opponent's Digimon with the lowest DP. Then, if you have a Tamer, return 1 Digimon card with the [Light Fang], [Night Claw] or [Galaxy] trait from your trash to the hand.",
                "【メイン】最もDPの低い相手のデジモン1体を消滅させる。その後、自分のテイマーがいるなら、自分のトラッシュから、特徴に「ライトファング」/「ナイトクロウ」/「銀河型」を持つデジモンカード1枚を手札に戻す。",
                "【主要】消滅對方1隻DP值最低的數碼寶貝。之後，若場上存在我方馴獸師，從我方廢卡區中，將1張擁有「光之牙」/「夜之爪」/「銀河型」特徵的數碼寶貝卡放回手牌。",
                "【主要】消灭对方1只DP最低的数码宝贝。此后，若我方的场上存在驯兽师，则从我方的废弃区中，将1张拥有“光之牙”/“夜之爪”/“银河型”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| phoebus_blow(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| phoebus_blow(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    // A [Light Fang] Digimon in the trash — the return target.
    static LF_DIGI: CardDef = CardDef {
        number: "T-LF",
        name: "Lightファングモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    // A non-matching trash Digimon — never a return candidate.
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DELETE_IMMUNE: CardDef = CardDef {
        number: "T-IMM-DEL",
        name: "DeleteImmuneMon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::DeletionByEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: deletes the LOWEST-DP opponent (auto-taken as the single lowest), then returns the
    // [Light Fang] Digimon from the trash to hand (a Tamer in play).
    #[test]
    fn main_deletes_lowest_dp_and_returns_light_fang() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &TAMER, &LF_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-066".into()];
        g.players[0].battle.push(inst(1, &["T-TAM"])); // a Tamer → the return clause is live
        g.players[0].trash = vec!["T-PL".into(), "T-LF".into()]; // only T-LF qualifies
        g.players[1].battle.push(inst(10, &["T-BIG"])); // DP 12000
        g.players[1].battle.push(inst(11, &["T-SML"])); // DP 2000 → the lowest
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 11),
                        "delete precedes return selection"
                    );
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
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the lowest-DP opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the high-DP opponent survived"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LF"),
            "the [Light Fang] card returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-LF"),
            "…and left the trash"
        );
    }

    // Q3671: with NO opponent Digimon, the return clause still activates (a Tamer + a valid trash card).
    #[test]
    fn return_activates_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &TAMER, &LF_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-066".into()];
        g.players[0].battle.push(inst(1, &["T-TAM"]));
        g.players[0].trash = vec!["T-LF".into()];
        // No opponent Digimon at all.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LF"),
            "the return runs even with no opp Digimon"
        );
    }

    #[test]
    fn return_runs_when_delete_is_prevented() {
        let reg = Registry::new(vec![&CARD, &TAMER, &LF_DIGI, &DELETE_IMMUNE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].battle.push(inst(1, &[TAMER.number]));
        g.players[0].trash = vec![LF_DIGI.number.into()];
        g.players[1].battle.push(inst(10, &[DELETE_IMMUNE.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == LF_DIGI.number)
        );
    }

    // A red Digimon (NOT a Tamer) — satisfies the §4-22 red colour requirement without being a Tamer.
    static RED_DIGI: CardDef = CardDef {
        number: "T-RD",
        name: "RedDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // No Tamer → the return clause is skipped (only the delete happens).
    #[test]
    fn no_tamer_skips_return() {
        let reg = Registry::new(vec![&CARD, &SMALL, &LF_DIGI, &RED_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-066".into()];
        g.players[0].battle.push(inst(1, &["T-RD"])); // red colour source, NOT a Tamer
        g.players[0].trash = vec!["T-LF".into()];
        g.players[1].battle.push(inst(10, &["T-SML"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent was deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-LF"),
            "no Tamer → the [Light Fang] stays in trash"
        );
    }

    // [Security]: an attack on the owner's security activates the SAME [Main] body (delete lowest DP).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &TAMER, &LF_DIGI]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-BIG"])); // p1 attacker (DP 12000 — not the lowest)
        g.players[1].battle.push(inst(2, &["T-SML"])); // DP 2000 → the lowest, the delete target
        g.players[0].security = vec!["EX5-066".into()];
        g.players[0].battle.push(inst(10, &["T-TAM"]));
        g.players[0].trash = vec!["T-LF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseCards { .. }
            ));
            assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 2));
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|card| card.number() == "T-LF"));
        // The [Security] [Main] deleted the lowest-DP opponent (from p0's view) — iid 2, not the attacker.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "[Security] activated [Main] → lowest-DP deleted"
        );
    }
}
