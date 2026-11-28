//! BT8-070 BlackWarGreymon（ブラックウォーグレイモン） — digimon / black·red / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Dragonkin].
//! Digivolve: colors black·red; cost 4; level 5.
//! Effect: 【進化時】このデジモンの進化元に、赤のカードがあるなら相手のデジモンを、黒のカードがあるなら相手のテイマーを、あわせて登場コスト合計6まで選び、選んだカード全てを消滅させる。【お互いのターン】[ターンに1回]相手のデジモンが消滅したとき、このデジモンをアクティブにできる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

// The pool is conditional on the two "If this Digimon has a … digivolution card" clauses, so the
// prompt names the half that opened: saying "Digimon and/or Tamers" when only one half is live
// sends the player looking for cards the window will never list. The prefix quotes the card's
// own condition ("if it has a red card"), not a claim about the whole stack — a red+blue stack
// opens this half too, and "red only" would be false there.
use crate::decision::prompt::catalog::bt8_070::DELETE_PICK_BLACK;
use crate::decision::prompt::catalog::bt8_070::DELETE_PICK_BOTH;
use crate::decision::prompt::catalog::bt8_070::DELETE_PICK_RED;
use crate::decision::prompt::catalog::bt8_070::UNSUSPEND_GATE;

/// Whether instance `me` has a digivolution card (under the active top) whose PRINTED colours
/// contain `color` — "if this Digimon has a [color] digivolution card".
fn has_under_card_color(ctx: &Ctx, me: Iid, color: Color) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| d.printed_colors().contains(&color))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp = 1 - ctx.controller;
    let mut pool: Vec<Iid> = Vec::new();
    // "If this Digimon has a RED digivolution card, choose any number of your opponent's Digimon."
    let red = has_under_card_color(ctx, me.clone(), Color::Red);
    // "If this Digimon has a BLACK digivolution card, choose any number of your opponent's Tamers."
    let black = has_under_card_color(ctx, me, Color::Black);
    if red {
        pool.extend(ctx.all_digimons(Filter::opponent_digimon()));
    }
    if black {
        for inst in ctx.game.battle(opp) {
            let is_tamer =
                top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
            if is_tamer {
                pool.push(inst.iid());
            }
        }
    }
    if pool.is_empty() {
        return Ok(Outcome::Nothing); // neither colour present, or the opponent has no eligible cards
    }
    // "The chosen cards' play costs must add up to 6 or less. Delete the chosen cards." (Q1752: the
    // COMBINED total is capped at 6.) Q1784 / §1-3-6 require at least one eligible card.
    let prompt = match (red, black) {
        (true, true) => &DELETE_PICK_BOTH,
        (true, false) => &DELETE_PICK_RED,
        (false, _) => &DELETE_PICK_BLACK,
    };
    let chosen = ctx.pick_from_iids_sum_capped_play_cost_prompt(pool, 6, prompt)?;
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: chosen }.into_ops(),
    ))
}

fn on_opponent_digimon_deleted(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When an OPPONENT's Digimon is deleted" — require both Digimon status and the opponent owner.
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-070",
    name: "ブラックウォーグレイモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    // Oracle line "BlackRed 4 from Lv.5": a 2-colour card's digivolve requirement satisfied by a Lv.5
    // source of EITHER colour (§8-1-2-1 OR), so two single-colour lines (the ST10-04 convention;
    // `digivolve_line_ok` ANDs a line's `colors`, so `&[Black, Red]` would wrongly demand a
    // dual-colour source).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon is deleted, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]相手のデジモンが消滅したとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］對方的數碼寶貝消滅時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当对方的数码宝贝被消灭时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If this Digimon has a red digivolution card, choose any number of your opponent's Digimon. If this Digimon has a black digivolution card, choose any number of your opponent's Tamers. The chosen cards' play costs must add up to 6 or less. Delete the chosen cards.",
                "【進化時】このデジモンの進化元に、赤のカードがあるなら相手のデジモンを、黒のカードがあるなら相手のテイマーを、あわせて登場コスト合計6まで選び、選んだカード全てを消滅させる。",
                "【進化時】此數碼寶貝的進化元中，若有紅色卡片可選擇對方的數碼寶貝、若有黑色的卡片可選擇對方的馴獸師，全數合計在登場消耗值6以內，並消滅所選擇的卡片。",
                "【进化时】此数码宝贝的进化源中，若存在红色卡牌则选择对方的数码宝贝，若存在黑色卡牌则选择对方的驯兽师，选择登场费用合计最多为6，消灭所有被选中的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_digimon_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A RED Lv.5 base — becomes the red digivolution card under BlackWarGreymon.
    static RED_BASE: CardDef = CardDef {
        number: "T-RB",
        name: "RedBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A BLACK Lv.5 base — the black digivolution card.
    static BLACK_BASE: CardDef = CardDef {
        number: "T-BB",
        name: "BlackBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Opponent Digimon: a cost-3 and a cost-4.
    static OPP_D3: CardDef = CardDef {
        number: "T-OD3",
        name: "OppD3",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D4: CardDef = CardDef {
        number: "T-OD4",
        name: "OppD4",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // Opponent Tamer (play cost 2).
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // box1 Q1751/1752: with BOTH a red AND a black digivolution card, the pool is opponent Digimon ∪
    // Tamers; a combined ≤6 subset (Digimon cost 4 + Tamer cost 2 = 6) is deletable.
    #[test]
    fn red_and_black_under_deletes_digimon_and_tamer_combined_cap() {
        let reg = Registry::new(vec![
            &CARD,
            &RED_BASE,
            &BLACK_BASE,
            &OPP_D3,
            &OPP_D4,
            &OPP_TAMER,
        ]);
        let mut g = base_game();
        // Source already has a RED + a BLACK card under it (digivolve onto this stack).
        g.players[0].battle.push(inst(1, &["T-RB", "T-BB"], false)); // under: red, then black top
        g.players[0].hand = vec!["BT8-070".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OD3"], false)); // cost 3
        g.players[1].battle.push(inst(11, &["T-OD4"], false)); // cost 4
        g.players[1].battle.push(inst(12, &["T-OT"], false)); // Tamer, cost 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            let label = d.prompt.label.clone();
            r = match kind {
                DecisionKind::ChooseDigimonSumCapped {
                    options,
                    dp_cap,
                    axis,
                    ..
                } => {
                    assert_eq!(axis, SumAxis::PrintedPlayCost);
                    assert_eq!(dp_cap, 6);
                    assert_eq!(options.len(), 3, "Digimon ∪ Tamer pool (red + black under)");
                    assert_eq!(
                        label,
                        Some(DELETE_PICK_BOTH.text().clone()),
                        "both halves open — the prompt names Digimon AND Tamers"
                    );
                    // Delete the cost-4 Digimon + the cost-2 Tamer = 6 (≤ 6).
                    e.answer_choice(Answer::Iids(vec![11, 12]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(label.as_ref(), Some(UNSUSPEND_GATE.text()));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected card control choice: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let alive: Vec<crate::Iid> = c.players[1].battle.iter().map(|i| i.iid).collect();
        assert_eq!(
            alive,
            vec![10],
            "only the cost-3 Digimon survives (Digimon + Tamer deleted)"
        );
    }

    // box1: with ONLY a red digivolution card, the pool is opponent DIGIMON only (no Tamers offered).
    #[test]
    fn red_only_under_pool_is_digimon_only() {
        let reg = Registry::new(vec![&CARD, &RED_BASE, &OPP_D3, &OPP_TAMER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RB"], false)); // ONLY a red under-card
        g.players[0].hand = vec!["BT8-070".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OD3"], false)); // Digimon
        g.players[1].battle.push(inst(12, &["T-OT"], false)); // Tamer — must NOT be offered
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            let label = d.prompt.label.clone();
            r = match kind {
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "red-only → opponent Digimon pool (no Tamer)"
                    );
                    assert_eq!(
                        label,
                        Some(DELETE_PICK_RED.text().clone()),
                        "red-only — the prompt names Digimon, not Tamers"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(label.as_ref(), Some(UNSUSPEND_GATE.text()));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected card control choice: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-3 Digimon was deleted"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 12),
            "the Tamer was never targetable (red-only)"
        );
    }

    // box1: with ONLY a black digivolution card, the pool is opponent TAMERS only, and the prompt
    // names them — a window that still offered "Digimon and/or Tamers" would describe a pool the
    // player cannot see.
    #[test]
    fn black_only_under_pool_is_tamers_only() {
        let reg = Registry::new(vec![&CARD, &BLACK_BASE, &OPP_D3, &OPP_TAMER, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BB"], true)); // ONLY a black under-card
        g.players[0].hand = vec!["BT8-070".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OD3"], false)); // Digimon — must NOT be offered
        g.players[1].battle.push(inst(12, &["T-OT"], false)); // Tamer, cost 2
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let kind = d.kind.selection_kind().clone();
            let label = d.prompt.label.clone();
            r = match kind {
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    assert_eq!(
                        options,
                        vec![12],
                        "black-only → opponent Tamer pool (no Digimon)"
                    );
                    assert_eq!(
                        label,
                        Some(DELETE_PICK_BLACK.text().clone()),
                        "black-only — the prompt names Tamers, not Digimon"
                    );
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("a Tamer deletion must not offer unsuspend")
                }
                other => panic!("unexpected card control choice: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "deleting only a Tamer must leave BlackWarGreymon suspended"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the cost-2 Tamer was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Digimon was never targetable (black-only)"
        );
    }

    // box2: when an opponent's Digimon is deleted, BlackWarGreymon (suspended) may unsuspend.
    #[test]
    fn unsuspends_self_when_opponent_digimon_deleted() {
        // An Option that deletes 1 of the OPPONENT's Digimon (fires box2 on the opponent's loss).
        static ZAP: CardDef = CardDef {
            number: "T-ZAP",
            name: "Zapmon",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(t),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ZAP, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-070"], true)); // BlackWarGreymon, SUSPENDED
        g.players[0].hand = vec!["T-ZAP".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"], false)); // opponent Digimon to delete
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // delete the opponent Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // yes, unsuspend self
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected card control choice: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "BlackWarGreymon unsuspended itself on the opponent's deletion"
        );
    }

    // box2: a deletion of YOUR OWN Digimon does NOT trigger the unsuspend (it reads "an opponent's").
    #[test]
    fn own_digimon_deletion_does_not_unsuspend() {
        static SACRIFICE: CardDef = CardDef {
            number: "T-SAC",
            name: "Sacmon",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(t),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SACRIFICE, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-070"], true)); // suspended BlackWarGreymon
        g.players[0].battle.push(inst(2, &["T-FILL"], false)); // YOUR OWN Digimon (the sacrifice)
        g.players[0].hand = vec!["T-SAC".into()];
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // delete your own Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected card control choice: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "deleting YOUR OWN Digimon does not unsuspend BlackWarGreymon (reads 'an opponent's')"
        );
    }
    #[test]
    fn self_gate_active_choice_spends_only_when_accepted() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_11::CARD.dp, CardNumber::new(12000));
        assert_eq!(crate::cards::card_st1_03::CARD.dp, CardNumber::new(2000));
        // The real attacker suspends, then deletes its real opponent in battle; the source is a bystander.
        for (suspended, accept_first) in
            [(false, true), (false, false), (true, true), (true, false)]
        {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 3;
            game.next_iid = 100;
            game.players[0]
                .battle
                .push(self_gate_instance(1, &["BT8-070"], suspended));
            game.players[0]
                .battle
                .push(self_gate_instance(2, &["ST1-11"], false));
            game.players[0]
                .battle
                .push(self_gate_instance(3, &["ST1-11"], false));
            game.players[1]
                .battle
                .push(self_gate_instance(9, &["ST1-03"], true));
            game.players[1]
                .battle
                .push(self_gate_instance(10, &["ST1-03"], true));
            let mut engine = Engine::new(game, &registry);
            for (index, (attacker, target)) in [(2, 9), (3, 10)].into_iter().enumerate() {
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Attack {
                        attacker,
                        target: crate::AttackTargetData::Digimon(target),
                    }),
                );
                let mut gates = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real attack pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT8-070"));
                        assert!(decision.prompt.inherited_from.is_none());
                        assert!(matches!(
                            decision.kind.selection_kind(),
                            DecisionKind::YesNo | DecisionKind::Confirm
                        ));
                        Answer::Bool(index != 0 || accept_first)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            other => panic!("unexpected formal attack choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    gates,
                    if index == 0 || !accept_first { 1 } else { 0 },
                    "declining preserves the OPT; accepting spends it even when already active"
                );
                assert_eq!(engine.game().turn, 0, "both attacks are in the same turn");
                assert!(
                    !engine.game().players[1]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == target)
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == attacker && instance.suspended)
                );
                let carrier = engine.game().players[0]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .expect("original carrier remains");
                assert_eq!(carrier.suspended, index == 0 && suspended && !accept_first);
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT8-070"));
                if index == 0 {
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 3 && !instance.suspended)
                    );
                    assert!(
                        engine.game().players[1]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 10 && instance.suspended)
                    );
                }
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed attack before any idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(index == 0 && suspended && accept_first || index == 1 && suspended && !accept_first));
            }
        }
    }
}
