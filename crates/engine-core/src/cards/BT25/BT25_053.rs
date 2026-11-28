//! BT25-053 Aegiochusmon: Green（アイギオテュースモン：グリーン） — Digimon / Green·Red / Lv.5 / DP 8000 / play 8 / Ultimate /
//!   Vaccine / [Shaman]/[Iliad]/[TS].
//! Digivolve: Green/Red Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] [Aegiomon]: Cost 3 (bare-bracket exact name).
//! [Effect]
//!   ＜Vortex＞ ＜Decode ([Aegiomon])＞
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. It can't
//!     unsuspend until their turn ends. Then, if you have 3 or fewer security cards, this Digimon
//!     gains ＜Piercing＞ and +5000 DP for the turn.
//!   (Rule) Trait: Has [Vegetation] Type.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When your security stack is removed from, you may suspend 1 of
//!     your opponent's Digimon or Tamers.
//! [Security] (none)
//! Q&A: Q6329 — even if the effect DIDN'T suspend the target (e.g. a can't-suspend restriction),
//!   the "can't unsuspend" rider still lands on it. Q6330 — `[Security]` effects precede the
//!   security-removed triggers on a check.
//!
//! References: §15-16, §15-2, §15-4, §16-33, §4-23.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_053::SEC_SUSPEND_GATE;
use crate::decision::prompt::catalog::bt25_053::SEC_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt25_053::SUSPEND_RESTRICT_PICK;

static DEC_AEGIOMON: DecodeSpec = DecodeSpec {
    name: Some("アイギオモン"),
    ..DecodeSpec::EMPTY
};

/// `[On Play]`/`[When Digivolving]`: suspend + can't-unsuspend on one picked opponent
/// Digimon/Tamer; then on ≤3 own security, self gains ＜Piercing＞ and +5000 DP for the turn.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    let Some(t) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return then_pierce_at_three_security(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![
            Op::Suspend { iid: t.clone() },
            // Q6329: the rider lands on the SAME target even if the suspend itself no-ops.
            Op::Restrict {
                iid: t,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            },
        ],
        |ctx, _applied| then_pierce_at_three_security(ctx),
    ))
}

/// "Then, if you have 3 or fewer security cards" — resolves regardless of the first half, read
/// on the board the suspend left (§15-8-3-7).
fn then_pierce_at_three_security(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Sequence(Vec::new()));
    };
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Piercing,
            duration: Duration::ThisTurn,
        },
        Op::ModifyDp {
            iid: me,
            delta: 5000,
            duration: Duration::ThisTurn,
        },
    ]))
}

/// Inherited `[All Turns][OPT]` `When::WhenSecurityRemoved` (YOUR security): you may suspend 1
/// opponent Digimon or Tamer.
fn inherited_security_removed(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack"
    }
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SEC_SUSPEND_GATE, |ctx| {
        let Some(t) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SEC_SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-053",
    name: "アイギオテュースモン：グリーン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Aegiomon]: Cost 3 (exact name).
        DigivolveReq {
            name_exact: Some("アイギオモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    rule_traits: &["植物型"],
    properties: &[
        Property::Vortex,
        Property::Decode {
            spec: &DEC_AEGIOMON,
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. It can't unsuspend until their turn ends. Then, if you have 3 or fewer security cards, this Digimon gains ＜Piercing＞ and +5000 DP for the turn.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。相手のターン終了まで、そのデジモン/テイマーはアクティブにならない。その後、自分のセキュリティが3枚以下なら、ターン終了まで、このデジモンは≪貫通≫を得て、DP+5000。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。在對方回合結束前，該數碼寶貝/馴獸師無法為活動狀態。之後，若我方安全區卡片在3張以下，在回合結束前，此數碼寶貝獲得《貫通》、DP值+5000。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。直到对方的回合结束为止，该数码宝贝/驯兽师无法转换为活跃状态。此后，若我方持有的安防卡牌不多于3张，则直到回合结束为止，此数码宝贝获得《贯通》效果，且DP+5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, you may suspend 1 of your opponent's Digimon or Tamers.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、相手のデジモン/テイマー1体をレストできる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，可使對方1隻數碼寶貝/馴獸師休息。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以将对方的1只数码宝贝/驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_security_check_preserves_the_active_tamer() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(1 - owner);
            game.players[owner].battle = vec![witness::instance(1, &["BT25-053", "ST24-11"])];
            game.players[owner].security = vec![SecCard::down("ST5-02".into()); 4];
            let mut rested_tamer = witness::instance(12, &["ST1-12"]);
            rested_tamer.suspended = true;
            game.players[1 - owner].battle = vec![
                witness::instance(10, &["ST1-03"]),
                witness::instance(11, &["ST1-12"]),
                rested_tamer,
            ];
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 10,
                    target: AttackTargetData::Player,
                },
            );
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SEC_SUSPEND_PICK.text(), &[10, 11, 12]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![12])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(engine.committed().players[owner].security.len(), 3);
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(11) || card.iid == Some(12))));
        }
    }

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper that trashes P0's own security top from the Main phase.
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-ST",
        name: "SecTrashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play] with ≤3 security: the picked opponent Tamer is suspended AND can't unsuspend;
    // this Digimon gains ＜Piercing＞ and +5000 DP for the turn.
    #[test]
    fn on_play_suspends_restricts_and_self_buffs_at_low_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &TAMER, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-053".into()];
        g.players[0].security = vec!["T-FILL".into(); 3]; // ≤3 → the Then half fires
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-TAM"], true)); // a SUSPENDED Tamer — still pickable (Q6329)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Q6329 pool: the suspended Tamer is offered alongside the unsuspended Digimon.
                    assert!(options.contains(&10) && options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "Q6329: the can't-unsuspend rider landed on the already-suspended target"
        );
        assert!(
            crate::has_keyword(c, &reg, 40, Property::Piercing),
            "self gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 40),
            8000 + 5000,
            "self +5000 for the turn"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Aegiochusmon: Green also suspends,
    // restricts, and (≤3 security) self-buffs.
    #[test]
    fn when_digivolving_suspends_restricts_and_self_buffs() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &FILL, &OPP, &TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].hand = vec!["BT25-053".into()];
        g.players[0].security = vec!["T-FILL".into(); 3]; // ≤3 → the Then half fires
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-TAM"], true)); // a SUSPENDED Tamer — still pickable (Q6329)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Unsuspend)),
            "Q6329: the can't-unsuspend rider landed on the already-suspended target"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "self gained ＜Piercing＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000 + 5000,
            "self +5000 for the turn"
        );
    }

    // With 4+ security cards the Then half is skipped (the suspend half still resolves).
    #[test]
    fn no_self_buff_at_four_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-053".into()];
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert!(!crate::has_keyword(c, &reg, 40, Property::Piercing));
        assert_eq!(crate::effective_dp(c, &reg, 40), 8000);
    }

    // Inherited [All Turns][OPT]: a removal from YOUR security fires the gated suspend.
    #[test]
    fn inherited_fires_on_own_security_removed() {
        let reg = Registry::new(vec![&CARD, &OPP, &TOP, &FILL, &SEC_TRASHER]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-053", "T-TOP"], false)); // buried carrier
        g.players[0].battle.push(inst(2, &["T-ST"], false));
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "own security was trashed");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the inherited box suspended the opponent's Digimon"
        );
    }

    // "Then, if you have 3 or fewer security cards" is read on the board the suspend left; the
    // buff still follows when the suspend target is a Tamer (nothing else on the opponent's side).
    #[test]
    fn self_buff_follows_the_suspend_step() {
        let reg = Registry::new(vec![&CARD, &TAMER, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-053".into()];
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 3];
        g.players[1].battle.push(inst(10, &["T-TAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended),
            "the Tamer suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 40),
            CARD.dp.test_value() + 5000,
            "the buff followed on the board the suspend left"
        );
        assert!(crate::has_keyword(c, &reg, 40, Property::Piercing));
    }
}
