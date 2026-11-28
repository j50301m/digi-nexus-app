//! BT7-106 Brave Metal（ブレイブメタル） — Black Option, play cost 5.
//! Effect: [Main] Delete 1 of your opponent's Digimon with a play cost of 6 or less. If you have a
//!         Digimon with 5 or more digivolution cards and [X-Antibody] in its traits in play, you may
//!         delete 1 of your opponent's Digimon without [X-Antibody] in its traits instead.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! References: Q1671, Q1672.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_106::MODE_LE6;
use crate::decision::prompt::catalog::bt7_106::MODE_NO_XA;
use crate::decision::prompt::catalog::bt7_106::MODE_PROMPT;

use crate::decision::prompt::catalog::bt7_106::DELETE_LE6_PICK;
use crate::decision::prompt::catalog::bt7_106::DELETE_NO_XA_PICK;

/// "you have a Digimon with 5 or more digivolution cards AND [X-Antibody] in its traits in play".
fn has_xa_with_5plus_digivolution(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        let xa = top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
            d.is_digimon() && crate::card_query::catalog::bt7_106::TRAIT_EXACT_1.matches(&d)
        });
        xa && inst.digivolution_len() >= 5
    })
}

/// Delete 1 opponent Digimon WITHOUT [X-Antibody] in its traits (any play cost). The "without trait"
/// criterion isn't a `Filter`, so build the candidate set directly.
fn delete_without_xa(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let candidates: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                d.is_digimon() && !crate::card_query::catalog::bt7_106::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|inst| inst.iid())
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(victim) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &DELETE_NO_XA_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

/// Delete 1 opponent Digimon with play cost ≤6 (the base mode).
fn delete_le6(ctx: &Ctx) -> RunResult {
    let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(6),
        false,
        &DELETE_LE6_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

fn brave_metal(ctx: &Ctx) -> RunResult {
    if has_xa_with_5plus_digivolution(ctx) {
        // Q1672: either mode is available — let the player choose.
        match ctx.pick_mode_prompt(&[&MODE_LE6, &MODE_NO_XA], &MODE_PROMPT)? {
            1 => delete_without_xa(ctx),
            _ => delete_le6(ctx),
        }
    } else {
        // Q1671: only the base ≤6 deletion.
        delete_le6(ctx)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT7-106",
    name: "ブレイブメタル",
    card_type: CardType::Option,
    colors: &[Color::Black],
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
                "[Main] Delete 1 of your opponent's Digimon with a play cost of 6 or less. If you have a Digimon with 5 or more digivolution cards and [X-Antibody] in its traits in play, you may delete 1 of your opponent's Digimon without [X-Antibody] in its traits instead.",
                "【メイン】登場コスト6以下の相手のデジモン1体を消滅させる。進化元を5枚以上持ち、特徴に「X抗体」を持つ自分のデジモンがいるとき、代わりに特徴に「X抗体」を持たない相手のデジモン1体を消滅できる。",
                "【主要】消滅對方1隻登場消耗值6以下的數碼寶貝。場上存在我方持有5張進化元卡以上，並擁有「X抗體」特徵的數碼寶貝時，則可以消滅對方1隻未擁有「X抗體」特徵的數碼寶貝。",
                "【主要】消灭对方1只登场费用不高于6的数码宝贝。当我方场上存在持有5张或更多进化源且拥有“X抗体”特征的数码宝贝时，则效果可以改为消灭对方1张没有“X抗体”特征的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| brave_metal(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| brave_metal(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black [X-Antibody] Digimon — the §4-22 black source AND (when stacked ≥5 deep) the board gate.
    static XA: CardDef = CardDef {
        number: "T-XA",
        name: "XAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH [X-Antibody], play cost 8 (> 6) — not a ≤6 target, but deletable by
    // the base mode only if ≤6; the "without [X-Antibody]" mode can't hit it either.
    static FOE_XA8: CardDef = CardDef {
        number: "T-FXA8",
        name: "Foexamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A plain opponent Digimon, play cost 5 (≤6, no [X-Antibody]).
    static FOE_PLAIN5: CardDef = CardDef {
        number: "T-FP5",
        name: "Foeplainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q1671: without the ≥5-digivolution [X-Antibody] Digimon, only the ≤6 deletion is available; an
    // 8-cost foe can't be deleted (no legal ≤6 target → no-op), a 5-cost foe can.
    #[test]
    fn base_only_deletes_le6_without_gate() {
        let reg = Registry::new(vec![&CARD, &XA, &FOE_PLAIN5, &FOE_XA8, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-106".into()];
        g.players[0].battle.push(inst(1, &["T-XA"])); // black source, only 0 digivolution cards → no gate
        g.players[1].battle.push(inst(10, &["T-FP5"])); // ≤6 plain
        g.players[1].battle.push(inst(11, &["T-FXA8"])); // 8-cost
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // No mode prompt (gate unmet); a single ≤6 delete pick — only iid 10 qualifies.
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only the ≤6 foe is targetable"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤6 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "8-cost foe untouched"
        );
    }

    // Q1672: with a ≥5-digivolution [X-Antibody] Digimon in play, the player may pick the "without
    // [X-Antibody]" mode to delete a foe of ANY play cost (here the 8-cost would need [X-Antibody]
    // absent — it HAS it, so it's NOT a target; the plain 5-cost is). Choose mode 1 and delete the plain.
    #[test]
    fn gate_enables_without_xa_mode() {
        let reg = Registry::new(vec![&CARD, &XA, &FOE_PLAIN5, &FOE_XA8, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-106".into()];
        // top + 5 digivolution cards = 6 deep → ≥5 AND [X-Antibody] → the gate holds.
        g.players[0].battle.push(inst(
            1,
            &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-XA"],
        ));
        g.players[1].battle.push(inst(10, &["T-FP5"])); // plain, no [X-Antibody]
        g.players[1].battle.push(inst(11, &["T-FXA8"])); // [X-Antibody] → excluded from mode 1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // "without [X-Antibody]"
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "mode 1 excludes the [X-Antibody] foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "plain foe deleted via mode 1"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "[X-Antibody] foe not a mode-1 target"
        );
    }

    // [Security]: activates the same [Main] (here gate unmet → ≤6 deletion).
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &FOE_PLAIN5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FP5"])); // p1's Digimon; p1 attacks
        g.players[0].security = vec!["BT7-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "[Security] deleted the ≤6 opponent Digimon"
        );
    }
}
