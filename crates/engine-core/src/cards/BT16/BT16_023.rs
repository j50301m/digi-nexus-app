//! BT16-023 Divemon（ダイブモン） — Digimon / Blue / Lv.5 / DP 6000 / play 6 / digivolve Blue·Yellow 3 from Lv.4
//!   / Ultimate / Data / [Aquatic].
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Pulsemon] in text: Cost 3
//!         [On Play] [When Digivolving] If you have 3 or more security cards, unsuspend 1 of your
//!           Digimon. If you have 3 or fewer, return 1 of your opponent's level 4 or lower Digimon
//!           to the bottom of the deck.
//! Inherited: [End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by trashing
//!           the top card of your security stack, unsuspend this Digimon.
//! Security: (none)
//! Q&A: Q2618 — with EXACTLY 3 security, BOTH branches fire (≥3 AND ≤3).
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same `run` on both Whens): TWO INDEPENDENT
//!   sec-count branches (Q2618 — at exactly 3 BOTH run): if 3+ sec → unsuspend 1 of YOUR Digimon;
//!   if ≤3 sec → return 1 opponent ≤Lv4 Digimon to the deck bottom.
//!
//! References: §15-7-4.

use crate::cards::prelude::*;

/// The shared Pulsemon-line `[End of Attack]` gate — §15-7-4 makes "by trashing the top card of
/// your security stack, unsuspend this Digimon" an optional processing condition.
pub(crate) use crate::decision::prompt::catalog::bt16_023::PULSEMON_EOA_GATE;
use crate::decision::prompt::catalog::bt16_023::RETURN_OPP;
use crate::decision::prompt::catalog::bt16_023::UNSUSPEND_YOURS;

/// THE shared BT16 Pulsemon-line inherited `[End of Attack][Once Per Turn]`: "If this Digimon has
/// [Pulsemon] in its text, by trashing the top card of your security stack, unsuspend this Digimon."
/// Owned here, imported by 034/044/059/074 and BT17-036. §15-7-4 makes the "by trashing …" cost
/// optional, so a labeled yes/no gate is the run's first question; declining returns
/// `Outcome::Nothing`, which does not spend the `[Once Per Turn]` use.
pub const PULSEMON_EOA_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        if !crate::card_query::catalog::bt16_023::TEXT_PULSEMON.matches_top(
            ctx.game,
            ctx.registry,
            me,
        ) {
            return false;
        }

        if ctx.game.security_len(ctx.controller) == 0 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PULSEMON_EOA_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

/// The two INDEPENDENT sec-count branches (Q2618 — at exactly 3 BOTH run, so two `if`s, not if/else).
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let sec = ctx.game.security_len(ctx.controller);
    let mut ops = Vec::new();
    // 3+ security → unsuspend 1 of your Digimon.
    if sec >= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_YOURS)?
    {
        ops.push(Op::Unsuspend { iid: target });
    }
    // 3 or fewer security → return 1 opponent ≤Lv4 Digimon to the deck bottom.
    if ops.is_empty() {
        return after_security_step(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        after_security_step(ctx)
    }))
}

fn after_security_step(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.security_len(ctx.controller) <= 3
        && let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &RETURN_OPP)?
    {
        ops.push(Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        });
    }
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-023",
    name: "ダイブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed Blue·Yellow Lv.4 cost-3 = TWO single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Pulsemon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Pulsemon),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] If this Digimon has [Pulsemon] in its text, by trashing the top card of your security stack, unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]このデジモンに「パルスモン」の記述があるなら、自分のセキュリティを上から1枚破棄することで、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］若此數碼寶貝有記載「脈衝獸」，從我方安全區最上面廢除1張卡片，並將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]若此数码宝贝记述有“脉冲兽”，则可丢弃我方安防区最上方的1张卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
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
                "[On Play] [When Digivolving] If you have 3 or more security cards, unsuspend 1 of your Digimon. If you have 3 or fewer, return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck.",
                "【登場時】【進化時】自分のセキュリティが3枚以上なら、自分のデジモン1体をアクティブにする。自分のセキュリティが3枚以下なら、Lv.4以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】若我方安全區卡片有3張以上，將我方1隻數碼寶貝置為活動狀態。若我方安全區卡片在3張以下，將對方1隻Lv.4以下的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】若我方持有3张或更多安防卡牌，则将我方的1只数码宝贝转换为活跃状态。若我方持有的安防卡牌不多于3张，则将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PULSEMON_EOA_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LV4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    /// A top that HAS [Pulsemon] in its text — §4-23-2: a Digimon's text is its top card's, so
    /// this is what makes the buried inherited box's own condition true.
    static PULSE_TOP: CardDef = CardDef {
        number: "BT16-047", // Achillesmon — on the [Pulsemon] text list, not named for it
        name: "アキレウスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving] at EXACTLY 3 security → BOTH branches: unsuspend yours + return opp ≤Lv4.
    #[test]
    fn exactly_three_security_fires_both_branches() {
        // CARRIER (T-CAR) must be registered — it's the digivolve source's card def; without it the
        // source has no known def and `digivolve_costs` finds no satisfied line → digivolve no-ops.
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_LV4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // A suspended own Digimon to unsuspend (iid 1), and the digivolve source (iid 2).
        g.players[0].battle.push(inst(1, &["T-FILL"], true));
        g.players[0].battle.push(inst(2, &["T-CAR"], false)); // Lv.4 Blue source
        g.players[0].hand = vec!["BT16-023".into()];
        g.players[1].battle.push(inst(9, &["T-OPP4"], false));
        g.players[0].security = vec!["T-FILL".into(); 3]; // exactly 3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&UNSUSPEND_YOURS) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        !e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .suspended
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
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
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended,
            "own Digimon unsuspended (3+ branch)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "opp ≤Lv4 returned (≤3 branch)"
        );
        assert!(
            c.players[1].deck.iter().any(|x| x == "T-OPP4"),
            "returned to deck bottom"
        );
    }

    // 4 security → only the 3+ branch (unsuspend yours); no return.
    #[test]
    fn four_security_only_unsuspend_branch() {
        // CARRIER (T-CAR) must be registered as the digivolve source's def (else the digivolve no-ops).
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_LV4, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"], true));
        g.players[0].battle.push(inst(2, &["T-CAR"], false));
        g.players[0].hand = vec!["BT16-023".into()];
        g.players[1].battle.push(inst(9, &["T-OPP4"], false));
        g.players[0].security = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "opp NOT returned (4 security)"
        );
    }

    // inherited [End of Attack]: a suspended Pulsemon-carrier pays (trash sec) and unsuspends.
    #[test]
    fn inherited_eoa_unsuspends_by_trashing_security() {
        // The EoA-unsuspend inherited box is BT16-023 Divemon's OWN (`pulsemon_eoa_unsuspend`), so the
        // BURIED card must be BT16-023 (it also has [Pulsemon] in text by number). The T-CAR carrier
        // (4000) attacks a weaker suspended FILLER (3000) so it WINS the battle and survives — only
        // then can the End-of-Attack box unsuspend the (now post-attack suspended) carrier.
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_LV4, &CARRIER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-023", "BT16-047"], false));
        g.players[1].battle.push(inst(9, &["T-FILL"], true)); // 3000, suspended → legal target
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("attacker")
                .suspended,
            "the attacker unsuspended itself via the inherited EoA box"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "paid: trashed 1 security top"
        );
    }

    /// §4-23-2: the [Pulsemon] text sits on the BURIED card, so it is that card's text and not
    /// the Digimon's — the inherited box's own condition is not met and the attack ends quietly.
    #[test]
    fn a_buried_pulsemon_text_card_does_not_open_the_inherited_box() {
        // The EoA-unsuspend inherited box is BT16-023 Divemon's OWN (`pulsemon_eoa_unsuspend`), so the
        // BURIED card must be BT16-023 (it also has [Pulsemon] in text by number). The T-CAR carrier
        // (4000) attacks a weaker suspended FILLER (3000) so it WINS the battle and survives — only
        // then can the End-of-Attack box unsuspend the (now post-attack suspended) carrier.
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_LV4, &CARRIER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-023", "T-CAR"], false));
        g.players[1].battle.push(inst(9, &["T-FILL"], true)); // 3000, suspended → legal target
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            me.suspended,
            "the inherited box never opened, so nothing unsuspended it"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "and nothing was paid for it"
        );
    }

    // Its [Main] makes iid 1 attack the player WITHOUT suspending, so the carrier reaches the
    // [End of Attack] window already unsuspended.
    static DRIVER: CardDef = CardDef {
        number: "T-DRV",
        name: "Drivermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ForceAttack {
                            attacker: ctx.game.test_reference(1),
                            end_of_turn: false,
                            suspend: false,
                            digimon_only: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // §15-7-5: an already-unsuspended carrier is the benefit being empty — the cost's gate is still
    // offered, the security top is really trashed, and no "processing condition unmet" is reported.
    #[test]
    fn the_eoa_gate_is_offered_when_the_carrier_is_already_unsuspended() {
        let reg = Registry::new(vec![&CARD, &FILLER, &CARRIER, &DRIVER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-023", "BT16-047"], false)); // NOT suspended
        g.players[0].battle.push(inst(3, &["T-DRV"], false));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PULSEMON_EOA_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PULSEMON_EOA_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the EoA gate was still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the cost was really paid (1 security top trashed)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4 + §15-14-1: declining the gate pays nothing AND does not spend the [Once Per Turn] —
    // a second attack in the same turn is offered the gate again and can take it.
    #[test]
    fn declining_the_eoa_gate_pays_nothing_and_keeps_the_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &FILLER, &CARRIER, &DRIVER, &PULSE_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-023", "BT16-047"], false));
        g.players[0].battle.push(inst(3, &["T-DRV"], false));
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // Attack 1 — decline the gate.
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            2,
            "declining paid nothing"
        );
        // Attack 2 in the SAME turn — the gate must be offered again ([Once Per Turn] unspent).
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PULSEMON_EOA_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PULSEMON_EOA_GATE)
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the [Once Per Turn] was not spent by declining — the gate is offered again"
        );
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "the second offer really paid"
        );
    }

    // box0 [On Play] at exactly 3 security → BOTH branches: unsuspend yours + return opp ≤Lv4.
    #[test]
    fn on_play_exactly_three_security_fires_both_branches() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP_LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"], true)); // suspended, to unsuspend
        g.players[0].hand = vec!["BT16-023".into()];
        g.players[1].battle.push(inst(9, &["T-OPP4"], false));
        g.players[0].security = vec!["T-FILL".into(); 3]; // exactly 3
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. }
                    if d.prompt.label.as_ref() == Some(&UNSUSPEND_YOURS) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        !e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .suspended
                    );
                    e.answer_choice(Answer::Iids(vec![9]))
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
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended,
            "own Digimon unsuspended (3+ branch)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "opp ≤Lv4 returned (≤3 branch)"
        );
    }
}
