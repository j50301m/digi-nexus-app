//! BT11-108 DG Dimension（DGディメンジョン） — Black Option, play cost 8.
//! Effect: When you would use this card, if you have a black Tamer in play, reduce the cost by 1.
//!         [Main] ＜De-Digivolve 1＞ 3 of your opponent's Digimon. (Trash 1 card from the top of 3 of
//!           your opponent's Digimon. Stop trashing when you would trash a level 3 card or the
//!           Digimon's last card.) Then, delete 3 of your opponent's Digimon with play costs of 6 or
//!           less.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! References: §15-1-2, §16-12.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_108::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt11_108::DELETE_PICK;

/// `play_cost_mods`: −1 while the controller has a black Tamer in play.
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        top_card_def(pctx.game, pctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Black))
    });
    if has { 1 } else { 0 }
}

fn main_dg_dimension(ctx: &Ctx) -> RunResult {
    // 1. ＜De-Digivolve 1＞ 3 of your opponent's Digimon (mandatory as-possible).
    let dd_filter = Filter::opponent_digimon();
    let dd_eligible = ctx.all_digimons(dd_filter.clone()).len();
    if dd_eligible == 0 {
        return delete_le6(ctx); // nothing to peel — the "Then" half still resolves
    }
    let n = 3.min(dd_eligible) as u8;
    let ops = Simultaneous::DeDigivolve {
        targets: ctx.pick_digimons_prompt(dd_filter, n, n, &DEDIGI_PICK)?,
        max: 1,
    }
    .into_ops();
    if ops.is_empty() {
        return delete_le6(ctx); // A `Then` never carries an empty step 1
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| delete_le6(ctx)))
}

/// Step 2: "Then, delete 3 of your opponent's Digimon with play costs of 6 or less" (mandatory
/// as-possible). Reads the board the peels left behind — see the module doc.
fn delete_le6(ctx: &Ctx) -> RunResult {
    let del_filter = Filter::opponent_digimon().max_play_cost(6);
    let del_eligible = ctx.all_digimons(del_filter.clone()).len();
    if del_eligible == 0 {
        return Ok(Outcome::Nothing);
    }
    let n = 3.min(del_eligible) as u8;
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx.pick_digimons_prompt(del_filter, n, n, &DELETE_PICK)?,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT11-108",
    name: "DGディメンジョン",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(8),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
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
                "[Main] ＜De-Digivolve 1＞ 3 of your opponent's Digimon. (Trash 1 card from the top of 3 of your opponent's Digimon. Stop trashing when you would trash a level 3 card or the Digimon's last card.) Then, delete 3 of your opponent's Digimon with play costs of 6 or less.",
                "【メイン】相手のデジモン3体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。その後、登場コスト6以下の相手のデジモン3体を消滅させる。",
                "【主要】將對方3隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，消滅對方3隻登場消耗值6以下的數碼寶貝。",
                "【主要】将对方的3只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，消灭对方3只登场费用不高于6的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_dg_dimension(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_dg_dimension(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Black Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    static BLK_DIGI: CardDef = CardDef {
        number: "T-BD",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static C8: CardDef = CardDef {
        number: "T-C8",
        name: "Cost8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn cost_reduced_with_black_tamer() {
        let reg = Registry::new(vec![&CARD, &BLK_TAMER]);
        let mut g = game();
        let reduction = |g: &Game| -> i32 {
            cost_reduction(&PersistentCtx::test_unbudgeted(g, &reg, crate::Iid::MAX, 0))
        };
        assert_eq!(reduction(&g), 0);
        g.players[0].battle.push(inst(1, &["T-BT"]));
        assert_eq!(reduction(&g), 1);
    }

    // [Main]: De-Digivolve a Lv5-over-Lv3 (peels the top, becomes Lv3), then the delete step targets
    // only the ≤cost-6 opponents (the cost-8 survives the delete).
    #[test]
    fn main_dedigivolves_then_deletes_le6() {
        let reg = Registry::new(vec![&CARD, &BLK_DIGI, &LV3, &LV5, &C8]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-108".into()];
        g.players[0].battle.push(inst(1, &["T-BD"])); // §4-22 colour
        g.players[1].battle.push(inst(10, &["T-L3", "T-L5"])); // Lv5 over a Lv3 → De-Digivolve peels to Lv3
        g.players[1].battle.push(inst(11, &["T-C8"])); // cost 8 → NOT a delete target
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
                // both picks: choose all offered (as-possible counts).
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 10 was De-Digivolved (now Lv3, one card) but cost 3 ≤ 6 so it IS a delete target → deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤6-cost (after de-digi) deleted"
        );
        // iid 11 (cost 8) is NOT a delete target → survives, but it WAS a De-Digivolve target (no
        // under-card, so the De-Digivolve was a no-op on it). It survives.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-8 survives the ≤6 delete"
        );
    }

    // [Main]: delete step targets only ≤cost-6 (the cost-8 is never a delete option).
    #[test]
    fn main_delete_excludes_over_cost_6() {
        let reg = Registry::new(vec![&CARD, &BLK_DIGI, &LV5, &C8]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-108".into()];
        g.players[0].battle.push(inst(1, &["T-BD"]));
        g.players[1].battle.push(inst(10, &["T-L5"])); // cost 6 → eligible
        g.players[1].battle.push(inst(11, &["T-C8"])); // cost 8 → NOT eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_delete_options = false;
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
                    if !options.contains(&11) && options.contains(&10) {
                        saw_delete_options = true; // the ≤6-only delete pick
                    }
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_delete_options,
            "the delete step excluded the cost-8 Digimon"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-6 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-8 survives"
        );
    }

    // [Security]: runs the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLK_DIGI, &LV5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BD"])); // p1 attacker
        g.players[1].battle.push(inst(10, &["T-L5"]));
        g.players[0].security = vec!["BT11-108".into()];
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] ran the [Main] (≤6-cost deleted)"
        );
    }

    // The ＜De-Digivolve＞ window has to MARK the targets that picking would waste. The
    // marker comes from a dry run that answers the pick and reads the refusal the resulting op
    // recorded — so it exists only while nothing stands between this pick and its ops. Folding the
    // delete pick back in front of them (one `Outcome::Sequence` batch) pauses the dry run at question
    // two with no op attempted, and all four options go out unmarked.
    #[test]
    fn dedigivolve_window_marks_the_targets_it_cannot_affect() {
        let reg = Registry::new(vec![&CARD, &BLK_DIGI, &LV3, &LV5]);
        let mut g = game();
        g.players[0].hand = vec!["BT11-108".into()];
        g.players[0].battle.push(inst(1, &["T-BD"])); // §4-22 colour
        g.players[1].battle.push(inst(10, &["T-L5"])); // one card → nothing to peel
        g.players[1].battle.push(inst(11, &["T-L5", "T-L3"])); // Lv.3 on top → §16-12 floor
        g.players[1].battle.push(inst(12, &["T-L3", "T-L5"])); // really loses a card
        g.players[1].battle.push(inst(13, &["T-L3", "T-L5"])); // really loses a card
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().map(|d| d.kind.selection_kind().clone()),
            Some(DecisionKind::ChooseDigimon {
                options: vec![10, 11, 12, 13],
                min: 3,
                max: 3,
                allow_none: false,
            }),
            "every legal target is listed"
        );
        assert_eq!(
            probe_reasons(&e),
            vec![
                Some(NoEffectReason::NothingToPeel),
                Some(NoEffectReason::BelowFloor),
                None,
                None,
            ],
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real `UseOption` — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_TAMER: CardDef = CardDef {
            number: "T-CTAM",
            name: "Cost Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &COST_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-108".into()];
        // Also the §4-22 colour source. No other card is on either board, so the `[Main]` effect
        // finds no target and the only thing this test can be measuring is the cost.
        g.players[0].battle.push(inst(1, &["T-CTAM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (8 - 1), "printed 8 − 1 paid");
    }
    // Regression: "a black Tamer in play" is the Tamer's CURRENT colour. A
    // printed-white Tamer an effect made black (§2-2 gained colour, Q1728) IS a black Tamer, so
    // the use cost drops by 1 — asserted on memory after a real `UseOption`. (The printed read
    // answered "white" and charged the full 8.)
    #[test]
    fn use_cost_is_reduced_by_a_tamer_that_is_black_only_by_effect() {
        static OFF_TAMER: CardDef = CardDef {
            number: "T-OTAM",
            name: "Off-colour Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OFF_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT11-108".into()];
        // The recoloured Tamer is also the §4-22 colour source (the Use gate reads effective
        // colours), so the only thing this test can be measuring is the card's own reduction.
        let mut tamer = inst(1, &["T-OTAM"]);
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Black),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            10 - (8 - 1),
            "the Tamer is black NOW ⇒ printed 8 − 1 paid"
        );
    }
}
