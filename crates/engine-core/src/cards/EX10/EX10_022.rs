//! EX10-022 Belphemon: Rage Mode（ベルフェモン：レイジモード） — Digimon / Green·Purple / Lv.6 / DP 14000 / play cost 14 /
//!   Mega / Virus / [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Green·Purple Lv.5: Cost 6 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] [Belphemon: Sleep Mode]: Cost 1
//! [Effect]
//!   ＜Fortitude＞
//!   [Start of Your Main Phase] Suspend all of your opponent's level 5 or lower Digimon. Then, if
//!     you have 6 or fewer cards in your hand, this Digimon gains ＜Piercing＞, ＜Security A. +2＞ and
//!     +3000 DP for the turn.
//!   [Start of Your Main Phase] [On Play] [When Digivolving] Delete 1 of your opponent's suspended
//!     Digimon or Tamers.
//! [Inherited]
//!   [End of Opponent's Turn] If this Digimon is [Belphemon: Sleep Mode], trash this Digimon's top
//!     stacked card.
//! [Security] (none)
//!
//! References: Q5072, Q5073, §16-27.

use crate::cards::prelude::*;

const SLEEP_MODE: &str = "ベルフェモン：スリープモード";

use crate::decision::prompt::catalog::ex10_022::DELETE_PICK;

/// The opponent's SUSPENDED non-facedown Digimon/Tamer instances (card-type union `Filter` can't
/// express).
fn opponent_suspended_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| i.suspended())
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[Start of Your Main Phase]`: suspend all the opponent's Lv.≤5 Digimon; then, if you have ≤6 hand
/// cards, this Digimon gains ＜Piercing＞, ＜Security A. +2＞ and +3000 DP for the turn.
fn start_of_main_suspend_and_buff(ctx: &Ctx) -> RunResult {
    // `When::StartOf(Phase::Main)` is already scoped to the turn player's own main (≠
    // `StartOfOpponentMainPhase`, state.rs), so no explicit `turn == controller` gate is needed.
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend all of your opponent's level 5 or lower Digimon" — every unsuspended one (mandatory).
    let mut batch_targets = Vec::new();
    for iid in ctx.all_digimons(Filter::opponent_digimon().max_level(5)) {
        if !is_suspended(ctx.game, &iid) {
            batch_targets.push(iid);
        }
    }
    ops.extend(
        Simultaneous::Suspend {
            targets: batch_targets,
        }
        .into_ops(),
    );
    if ops.is_empty() {
        return then_buff_if_small_hand(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_buff_if_small_hand(ctx)
    }))
}

fn then_buff_if_small_hand(ctx: &Ctx) -> RunResult {
    // The hand threshold is read after every suspend attempt.
    if ctx.game.hand_len(ctx.controller) <= 6
        && let Some(me) = ctx.self_iid.clone()
    {
        return Ok(Outcome::Sequence(vec![
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            },
            Op::GrantKeyword {
                targets: vec![me.clone()],
                keyword: Kw::SecurityAttack(2),
                duration: Duration::ThisTurn,
            },
            Op::ModifyDp {
                iid: me,
                delta: 3000,
                duration: Duration::ThisTurn,
            },
        ]));
    }
    Ok(Outcome::Nothing)
}

/// `[Start of Your Main Phase]`/`[On Play]`/`[When Digivolving]`: delete 1 of the opponent's
/// SUSPENDED Digimon or Tamers. (The `StartOf(Main)` registration is already turn-player-scoped;
/// `OnPlay`/`WhenDigivolving` fire on this Digimon entering, so no turn gate is needed.)
fn delete_suspended(ctx: &Ctx) -> RunResult {
    let cands = opponent_suspended_digimon_or_tamers(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Delete {
            iid: target.clone(),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[End of Opponent's Turn]`: if the carrier's active top is [Belphemon: Sleep Mode],
/// trash the carrier's top stacked card (Q5073 mandatory).
fn inherited_trash_top_if_sleep_mode(ctx: &Ctx) -> RunResult {
    // No turn gate: `When::EndOfOpponentTurn` rides `emit_non_turn_player_trigger`, which dispatches
    // only to the NON-turn player (sim/turn.rs), so `ctx.controller != ctx.game.turn()` is guaranteed.
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon is [Belphemon: Sleep Mode]" — the carrier's active top is Sleep Mode.
    if !top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&crate::card_query::catalog::ex10_022::NAME_EXACT_1))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopOfStack { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-022",
    name: "ベルフェモン：レイジモード",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        // §4-24: the printed Green·Purple Lv.5 line = two single-colour OR lines (cost 6).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Belphemon: Sleep Mode]: Cost 1 (exact name).
        DigivolveReq {
            cost: 1,
            name_exact: Some(SLEEP_MODE),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "suspend-and-buff",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] Suspend all of your opponent's level 5 or lower Digimon. Then, if you have 6 or fewer cards in your hand, this Digimon gains ＜Piercing＞, ＜Security A. +2＞ and +3000 DP for the turn.",
                "【自分のメインフェイズ開始時】Lv.5以下の相手のデジモン全てをレストさせる。その後、自分の手札が6枚以下なら、ターン終了まで、このデジモンは≪貫通≫と≪Sアタック+2≫を得て、DP+3000。",
                "【我方主要階段開始時】使對方Lv.5以下的數碼寶貝全數休息。之後，若我方手牌6張以下時，在回合結束前，此數碼寶貝獲得《貫通》和《S攻擊+2》、DP值+3000。",
                "【我方的主要阶段开始时】将对方所有等级不高于Lv.5的数码宝贝转换为休息状态。此后，若我方持有的手牌不多于6张，则直到回合结束为止，此数码宝贝获得《贯通》和《安防攻击+2》效果，且DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "delete-suspended",
            registrations: &[1, 2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play] [When Digivolving]",
                "【自分のメインフェイズ開始時】【登場時】【進化時】",
                "【我方主要階段開始時】【登場時】【進化時】",
                "【我方的主要阶段开始时】【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] [When Digivolving] Delete 1 of your opponent's suspended Digimon or Tamers.",
                "【自分のメインフェイズ開始時】【登場時】【進化時】レスト状態の相手のデジモン/テイマー1体を消滅させる。",
                "【我方主要階段開始時】【登場時】【進化時】消滅對方1隻休息狀態的數碼寶貝/馴獸師。",
                "【我方的主要阶段开始时】【登场时】【进化时】消灭对方1只休息状态的数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "shed-sleep-mode",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] If this Digimon is [Belphemon: Sleep Mode], trash this Digimon's top stacked card.",
                "【相手のターン終了時】このデジモンが「ベルフェモン：スリープモード」なら、このデジモンに重ねられているカードを上から1枚破棄する。",
                "【對方回合結束時】若此數碼寶貝是「貝爾菲獸：睡眠型態」，從上面廢除1張疊放在此數碼寶貝的卡片。",
                "【对方的回合结束时】若此数码宝贝为“贝尔菲兽：沉睡形态”，则丢弃重叠在此数码宝贝最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_suspend_and_buff(ctx),
            },
        ),
        // The delete box shares three timings; the [Start of Your Main Phase] one is its own box.
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_suspended(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_suspended(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_suspended(ctx),
            },
        ),
        // [Inherited] [End of Opponent's Turn] if this is [Sleep Mode], trash its top stacked card.
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_trash_top_if_sleep_mode(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SLEEP: CardDef = CardDef {
        number: "T-SLEEP",
        name: "ベルフェモン：スリープモード",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static START_DRIVER: CardDef = CardDef {
        number: "T-START",
        name: "Start Driver",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        effects: &[Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_suspend_and_buff(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Fortitude));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        for c in [Color::Green, Color::Purple] {
            assert!(
                CARD.digivolve
                    .iter()
                    .any(|r| r.colors == [c] && r.level == Some(5) && r.cost == 6)
            );
        }
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some(SLEEP_MODE) && r.cost == 1),
            "the SDC [Digivolve] [Belphemon: Sleep Mode]: Cost 1 name-line"
        );
    }

    // [Start of Your Main Phase]: pure-run — suspends the opponent's Lv.≤5 Digimon (not the Lv.6),
    // and (≤6 hand) self-grants ＜Piercing＞/＜Security A.+2＞/+3000 DP for the turn.
    #[test]
    fn start_of_main_suspends_le5_and_buffs_self() {
        let reg = Registry::new(vec![&START_DRIVER, &OPP5, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-START"], false));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"], false));
        g.players[1].battle.push(inst(11, &["T-OPP6"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| !i.suspended)
        );
        assert!(crate::has_keyword(c, &reg, 1, Property::Piercing));
        assert!(crate::has_keyword(c, &reg, 1, Property::SecurityAttack(2)));
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            17000,
            "≤6 hand grants +3000 DP"
        );
    }

    // The buff branch is gated on ≤6 hand cards: with 7 hand cards, no self-buff (only the suspend).
    #[test]
    fn buff_branch_gated_on_hand_size() {
        let reg = Registry::new(vec![&START_DRIVER, &OPP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-START"], false));
        g.players[0].hand = vec!["T-FILL".into(); 7];
        g.players[1].battle.push(inst(10, &["T-OPP5"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(!crate::has_keyword(c, &reg, 1, Property::Piercing));
        assert!(!crate::has_keyword(c, &reg, 1, Property::SecurityAttack(2)));
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            14000,
            "7 hand keeps printed DP"
        );
    }

    // box #0 + box #1 [Start of Your Main Phase] (real drive): advancing into Main suspends the
    // opponent's Lv.≤5 Digimon (box #0) and deletes an already-suspended opponent Digimon (box #1),
    // whichever order the player picks (Q5072).
    #[test]
    fn start_of_main_real_suspends_and_deletes() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-022"], false));
        g.players[0].hand = vec!["T-FILL".into()]; // ≤6 hand → the buff branch too
        g.players[1].battle.push(inst(10, &["T-OPP5"], false)); // Lv.5 unsuspended → box #0 target
        g.players[1].battle.push(inst(11, &["T-OPP6"], true)); // already-suspended → box #1 delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "box #0 suspended the Lv.5 opponent"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "box #1 deleted the already-suspended opponent"
        );
    }

    #[test]
    fn same_card_boxes_choose_whether_the_newly_suspended_target_can_be_deleted() {
        for suspend_first in [true, false] {
            let reg = Registry::new(vec![&CARD, &OPP5, &FILLER]);
            let mut game = Game::new();
            game.phase = Phase::Breeding;
            game.next_iid = 100;
            game.players[0].battle.push(inst(1, &[CARD.number], false));
            game.players[1].battle.push(inst(10, &[OPP5.number], false));
            let mut engine = Engine::new(game, &reg);
            assert_eq!(engine.act(Action::AdvancePhase), StepResult::AwaitDecision);
            let decision = engine.decision().expect("simultaneous boxes");
            let DecisionKind::ChoosePendingEffect { options } = &decision.kind else {
                panic!("the player must choose which effect resolves first");
            };
            assert_eq!(options.len(), 2);
            assert!(options.iter().all(|option| option.iid == Some(1)));
            assert_eq!(decision.chooser, 0);
            let result = engine.answer_choice(Answer::Number(if suspend_first { 0 } else { 1 }));
            if suspend_first {
                assert_eq!(result, StepResult::AwaitDecision);
                let DecisionKind::ChooseDigimon { options, .. } = &engine.decision().unwrap().kind
                else {
                    panic!("suspending first creates a deletion target");
                };
                assert_eq!(options, &[10]);
                assert_eq!(
                    engine.answer_choice(Answer::Iids(vec![10])),
                    StepResult::Idle
                );
                assert!(engine.committed().players[1].battle.is_empty());
            } else {
                assert_eq!(result, StepResult::Idle);
                let target = &engine.committed().players[1].battle[0];
                assert_eq!(target.iid, 10);
                assert!(target.suspended);
            }
        }
    }

    // box #3 [When Digivolving] (real drive): digivolving into Rage Mode deletes 1 of the opponent's
    // suspended Digimon.
    #[test]
    fn when_digivolving_real_deletes_suspended_opponent() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // the digivolve source
        g.players[0].hand = vec!["EX10-022".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP5"], true)); // suspended → the delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended opponent was deleted by [When Digivolving]"
        );
    }

    // [On Play] delete box: delete 1 of the opponent's SUSPENDED Digimon (an unsuspended one is not
    // a candidate).
    #[test]
    fn delete_targets_only_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 14;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX10-022".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"], true)); // suspended → target
        g.players[1].battle.push(inst(11, &["T-OPP5"], false)); // unsuspended → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(!options.contains(&11), "only suspended candidates");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unsuspended one stays"
        );
    }

    // Inherited [End of Opponent's Turn]: with a re-formed [Sleep Mode] active top over this card,
    // the carrier's top stacked card is trashed (Q5073 mandatory de-form).
    #[test]
    fn inherited_trashes_top_when_sleep_mode() {
        let reg = Registry::new(vec![&CARD, &SLEEP]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn ending; the carrier is p0's
        g.next_iid = 100;
        // Carrier: Rage Mode (this card, inherited box) buried under a re-formed Sleep Mode top.
        g.players[0]
            .battle
            .push(inst(1, &["EX10-022", "T-SLEEP"], false));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-022".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &[],
            0,
        );
        match inherited_trash_top_if_sleep_mode(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::TrashTopOfStack {
                        iid: expected_instance_0
                    } if expected_instance_0.eq(&ctx.game.test_reference(1)))),
                "the carrier's top stacked card is trashed, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Inherited negative: if the carrier's top is NOT [Sleep Mode], nothing is trashed.
    #[test]
    fn inherited_no_trash_when_not_sleep_mode() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["EX10-022", "T-FILL"], false)); // top is not Sleep Mode
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-022".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(matches!(
            inherited_trash_top_if_sleep_mode(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // box #4 inherited [End of Opponent's Turn] (REAL drive): the registration must be
    // `When::EndOfOpponentTurn`. Registered as `When::EndOfTurn` the box is structurally dead —
    // `emit_turn_player_trigger` only ever reaches the TURN player, and this box only ever belongs
    // to the non-turn player — so the pure-handler tests above pass while no board can run it.
    #[test]
    fn inherited_eot_real_drive_deforms_sleep_mode() {
        let reg = Registry::new(vec![&CARD, &SLEEP, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn is the one ending → p0's [End of Opponent's Turn] box
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3; // p1 side
        g.next_iid = 100;
        // p0's carrier: Rage Mode (this card, the inherited slot) under a re-formed Sleep Mode top.
        g.players[0]
            .battle
            .push(inst(1, &["EX10-022", "T-SLEEP"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3]; // p0's incoming turn draws
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // hand the turn back to p0 → fires p0's EOT boxes
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the carrier survives the de-form (2 cards → 1)");
        assert_eq!(
            carrier.stack(),
            vec!["EX10-022".to_string()],
            "the Sleep Mode top was trashed; Rage Mode is the active top again"
        );
        assert!(
            c.players[0].trash.iter().any(|c| c == "T-SLEEP"),
            "the trashed top reached the trash, got {:?}",
            c.players[0].trash
        );
    }
}
