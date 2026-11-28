//! BT16-045 MetallifeKuwagamon（メタリフェクワガーモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Insectoid].
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [On Play] [When Digivolving] You may suspend 1 Digimon. Then, 1 of your Digimon gets
//!           +3000 DP until the end of your opponent's turn.
//! Inherited: [Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the
//!           target of attack to 1 of your suspended Digimon with the [Insectoid] trait.
//! Security: (none)
//! Q&A: Q2637 — the inherited switch may target the Digimon whose digivolution cards CONTAIN this card
//!   (i.e. the host carrying this inherited box can itself be the suspended [Insectoid] redirect
//!   target). Reading "your suspended [Insectoid] Digimon" off the live board naturally includes the
//!   host, so no special-case is needed.
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (same body): "You may suspend 1 Digimon" — an
//!   OPTIONAL labeled yes/no gate then a labeled pick over ANY Digimon (yours or the opponent's). THEN
//!   (mandatory if a target exists) 1 of YOUR Digimon gets +3000 DP until the end of the opponent's
//!   turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_045::BUFF_PICK;
use crate::decision::prompt::catalog::bt16_045::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt16_045::SWITCH_GATE;
use crate::decision::prompt::catalog::bt16_045::SWITCH_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "You may suspend 1 Digimon" — OPTIONAL (any Digimon, yours or theirs). The candidates are any
    // unsuspended field Digimon; a labeled yes/no gate then a labeled pick.
    let candidates: Vec<Iid> = ctx.all_digimons(Filter::any_digimon().suspended(false));
    if !candidates.is_empty()
        && let Some(victim) = ctx
            .pick_from_iids_prompt(candidates, 0, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Suspend { iid: victim });
    }
    if ops.is_empty() {
        return buff_after_suspend(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        buff_after_suspend(ctx)
    }))
}

fn buff_after_suspend(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, 1 of your Digimon gets +3000 DP until the end of your opponent's turn" (mandatory if any).
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// Inherited `[Opponent's Turn][OPT]` (`When::WhenOpponentAttacks`): redirect the opponent's attack to
/// 1 of your suspended [Insectoid] Digimon. No "by suspending" cost.
fn inherited_on_opponent_attacks(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 of your suspended Digimon with the [Insectoid] trait" — the redirect candidates (Q2637: the
    // host carrying this inherited is itself a valid candidate, captured by reading the live board).
    let cands: Vec<Iid> = ctx.all_digimons(
        Filter::your_digimon()
            .with_trait(&crate::card_query::catalog::bt16_045::TRAIT_EXACT_1)
            .suspended(true),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SWITCH_GATE, |ctx| {
        let Some(new_target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(new_target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-045",
    name: "メタリフェクワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 1 Digimon. Then, 1 of your Digimon gets +3000 DP until the end of your opponent's turn.",
                "【登場時】【進化時】デジモン1体をレストできる。その後、相手のターン終了まで、自分のデジモン1体をDP+3000。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。之後，在對方回合結束前，我方1隻數碼寶貝的DP值+3000。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。此后，直到对方的回合结束为止，我方1只数码宝贝的DP+3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the target of attack to 1 of your suspended Digimon with the [Insectoid] trait.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を特徴に「昆虫型」を持つレスト状態の自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變為我方1隻擁有「昆蟲型」特徵休息狀態的數碼寶貝 。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只拥有“昆虫型”特征且处于休息状态的数码宝贝。",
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
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_opponent_attacks(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static INSECT: CardDef = CardDef {
        number: "T-INS",
        name: "Insectmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: suspend the opponent, then +3000 DP to your MetallifeKuwagamon.
    #[test]
    fn digivolving_suspends_then_buffs() {
        for accept_suspend in [true, false] {
            let reg = Registry::new(vec![&CARD, &SRC4, &OPP]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 6;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-SRC4"], false));
            g.players[0].hand = vec!["BT16-045".into()];
            g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
            g.players[1].battle.push(inst(10, &["T-OPP"], false)); // suspend target
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                if e.decision().unwrap().prompt.label.as_ref() == Some(&BUFF_PICK) {
                    assert_eq!(e.game().players[1].battle[0].suspended, accept_suspend);
                }
                let d = e.decision().expect("d");
                r = match d.kind.selection_kind().clone() {
                    // ordinary may
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                        e.answer_choice(Answer::Iids(if accept_suspend {
                            vec![10]
                        } else {
                            vec![]
                        })) // suspend the opponent
                    }
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                        e.answer_choice(Answer::Iids(vec![1])) // buff self
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                accept_suspend,
                "opponent follows the ordinary Suspend choice"
            );
            assert_eq!(
                crate::effective_dp(c, &reg, 1),
                7000 + 3000,
                "MetallifeKuwagamon +3000 DP"
            );
        }
    }

    // Inherited [Opponent's Turn][OPT]: opponent attacks the player → redirect to your suspended
    // [Insectoid] (the host carrying this inherited box, Q2637).
    #[test]
    fn inherited_switches_attack_to_suspended_insectoid() {
        let reg = Registry::new(vec![&CARD, &OPP, &INSECT]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 30;
        // p0: a suspended [Insectoid] (iid 3) whose stack carries MetallifeKuwagamon as inherited.
        g.players[0]
            .battle
            .push(inst(3, &["BT16-045", "T-INS"], true));
        g.players[1].battle.push(inst(1, &["T-OPP"], false)); // attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut redirected = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the switch
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    redirected = true;
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            redirected,
            "the host [Insectoid] was offered as the redirect target (Q2637)"
        );
        let c = e.committed();
        // 6000 attacker vs 3000+inherited [Insectoid] → the redirected Digimon is battled & deleted.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the redirected [Insectoid] was battled"
        );
    }

    // box0 [On Play]: playing MetallifeKuwagamon also may suspend a Digimon, then +3000 DP to itself.
    #[test]
    fn on_play_suspends_then_buffs() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-045".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // suspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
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
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent suspended"
        );
    }
}
