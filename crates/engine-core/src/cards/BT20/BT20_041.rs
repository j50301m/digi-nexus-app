//! BT20-041 Crowmon（ヤタガラモン） — Digimon / Green·Yellow (DUAL) / Lv.5 / DP 6000 / play cost 6 / Ultimate /
//!   Vaccine / [Mysterious Bird]·[ACCEL].
//! Digivolve: Green·Yellow Lv.4: Cost 4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[ACCEL] trait: Cost 3
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon and 1 of your Digimon gets
//!     +3000 DP for the turn. Then, 1 of your Digimon may attack.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! [Security] (none)
//!
//! - DUAL digivolve req: "GreenYellow 4 from Lv.4" = TWO single-colour OR-lines (§4-24: green Lv.4
//!   cost 4 OR yellow Lv.4 cost 4), NEVER `colors: &[Green, Yellow]`. The card's OWN `colors` stays
//!   the dual `&[Green, Yellow]`.
//!
//! - special line "[Digivolve] Lv.4 w/[ACCEL] trait: Cost 3": a Lv.4 + [ACCEL]-trait line (cost 3).
//!
//! Finish the mandatory steps before querying shared effect-attack legality.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_041::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt20_041::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt20_041::PUMP_PICK;
use crate::decision::prompt::catalog::bt20_041::SUSPEND_PICK;

fn able_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: suspend 1 opp Digimon, +3000 DP to 1 of yours, then 1 of your
/// Digimon may attack.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Clause 1: "Suspend 1 of your opponent's Digimon" (only an unsuspended one is a target).
    let susp_cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if let Some(iid) = ctx
        .pick_from_iids_prompt(susp_cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Suspend { iid });
    }
    if ops.is_empty() {
        pump_then_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| pump_then_attack(ctx)))
    }
}

fn pump_then_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PUMP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::ThisTurn,
        });
    }
    if ops.is_empty() {
        may_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| may_attack(ctx)))
    }
}

fn may_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let attackers = able_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -4000 DP for the turn.
fn inherited_attacking_minus4000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT20-041",
    name: "ヤタガラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Green, Yellow]).
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[ACCEL] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["アクセル"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYSTERIOUS_BIRD, crate::TypeTrait::ACCEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon and 1 of your Digimon gets +3000 DP for the turn. Then, 1 of your Digimon may attack.",
                "【登場時】【進化時】相手のデジモン1体をレストさせ、ターン終了まで、自分のデジモン1体をDP+3000。その後、自分のデジモン1体でアタックできる。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息，在回合結束前，我方1隻數碼寶貝的DP值+3000。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态，且直到回合结束为止，我方1只数码宝贝的DP+3000。此后，可以用我方的1只数码宝贝进行攻击。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| inherited_attacking_minus4000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アクセル"] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play]: suspend the opponent, +3000 DP to a friendly Digimon, then decline the attack.
    #[test]
    fn on_play_suspends_pumps_then_optional_attack_declined() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // a friendly Digimon to receive +3000 / attack
        g.players[0].hand = vec!["BT20-041".into()];
        g.players[0].deck = vec!["T-G4".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // an unsuspended opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the opponent
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .expect("suspended enemy")
                            .suspended
                    );
                    e.answer_choice(Answer::Iids(vec![1])) // +3000 to the friendly Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 8000);
                    e.answer_choice(Answer::Bool(false))
                } // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp")
                .suspended,
            "opp suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "friendly Digimon 5000 + 3000"
        );
    }

    // [On Play]: opting into "1 of your Digimon may attack" sends the friendly Digimon at the player.
    #[test]
    fn optional_attack_resolves() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // the attacker (unsuspended, no sickness)
        g.players[0].hand = vec!["BT20-041".into()];
        g.players[0].deck = vec!["T-G4".into()];
        g.players[1].security = vec![SecCard::down("T-OPP".into()); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // +3000 to / attack with the friendly Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The attack on the player resolved → it suspended (it attacked, no ＜Rush＞ waive).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("attacker")
                .suspended,
            "the attacker attacked"
        );
        assert_eq!(c.players[1].security.len(), 1);
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): suspend the opponent, +3000 DP to a
    // friendly Digimon, then decline the attack, via a real digivolve.
    #[test]
    fn when_digivolving_suspends_and_pumps() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G4"], false)); // the digivolve source
        g.players[0].hand = vec!["BT20-041".into()];
        g.players[0].deck = vec!["T-G4".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .expect("suspended enemy")
                            .suspended
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 1), 9000);
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp")
                .suspended,
            "opp suspended"
        );
        // Crowmon (iid 1, after digivolve) DP 6000 + 3000 = 9000.
        assert_eq!(crate::effective_dp(c, &reg, 1), 9000, "Crowmon 6000 + 3000");
    }

    // Inherited [When Attacking]: 1 opponent Digimon gets -4000 DP.
    #[test]
    fn inherited_attacking_debuffs_4000() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-041", "T-G4"], false)); // Crowmon under the attacker
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 20),
            1000,
            "5000 - 4000"
        );
    }
}
