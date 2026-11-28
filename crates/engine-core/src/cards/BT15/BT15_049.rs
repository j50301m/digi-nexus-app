//! BT15-049 MegaKabuterimon ACE（アトラーカブテリモンACE） — Digimon / Green / Lv.5 / DP 7000 / play 4 / digivolve Green 3
//!   from Lv.4 / Ultimate / Vaccine
//! Traits: Insectoid
//! [Effect]
//!   {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] 1 of your Digimon gets +3000 DP until the end of your opponent's
//!     turn. Then, if one of their Digimon is attacking, you may switch the target of attack to this
//!     Digimon.
//!   [All Turns] While this Digimon is suspended, it isn't affected by the effects of your
//!     opponent's Digimon.
//!   [Special Rule] ＜Overflow (-3)＞ (As this card moves from the battle area or under a card to
//!     another area, lose 3 memory.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2527/Q2528 — the [All Turns] suspended immunity negates opponent "can't unsuspend" locks
//!   and opponent Security-Digimon [Security] effects (both being opponent Digimon effects).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_049::BUFF_PICK;
use crate::decision::prompt::catalog::bt15_049::SWITCH_GATE;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT15-049");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// Whether `iid` is one of the opponent's (the controller's foe) field instances.
fn is_opponents(ctx: &Ctx, iid: Iid) -> bool {
    crate::find_instance(ctx.game, iid).is_some_and(|(p, _)| p != ctx.controller)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? else {
        return maybe_redirect(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: until_their_turn_end(ctx),
        }],
        |ctx, _| maybe_redirect(ctx),
    ))
}

fn maybe_redirect(ctx: &Ctx) -> RunResult {
    if let (Some(me), Some(atk)) = (ctx.self_iid.clone(), ctx.game.current_attack())
        && is_opponents(ctx, atk.attacker)
        && ctx.pick_yesno_prompt(&SWITCH_GATE)?
    {
        return Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(me),
        }]));
    }
    Ok(Outcome::Nothing)
}

/// `[All Turns]` while THIS Digimon is suspended → immune to opponent Digimon effects (Q2527/Q2528).
fn while_suspended_immune_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .is_some_and(|instance| instance.suspended())
}

pub static CARD: CardDef = CardDef {
    number: "BT15-049",
    name: "アトラーカブテリモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    also_named: &["アトラーカブテリモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your Digimon gets +3000 DP until the end of your opponent's turn. Then, if one of their Digimon is attacking, you may switch the target of attack to this Digimon.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体をDP+3000。その後、相手のデジモンがアタック中なら、アタックの対象をこのデジモンに変更できる。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝的DP值+3000。之後，若對方的數碼寶貝在攻擊中，可將攻擊對象變為此數碼寶貝。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只数码宝贝的DP+3000。此后，若对方的数码宝贝在攻击中，则可以将攻击对象变更为此数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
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
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_suspended_immune_condition,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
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
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_and_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(crate::test_name_is(&CARD, "アトラーカブテリモン"));
        assert!(crate::test_name_is(&CARD, "アトラーカブテリモンACE"));
    }

    // [All Turns]: immune to opponent Digimon effects only while suspended.
    #[test]
    fn immune_only_while_suspended() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT15-049"], false));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
        g.players[0].battle[0].suspended = true;
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
    }

    // [On Play]: +3000 DP to a chosen own Digimon (no in-flight attack → the switch clause skips).
    #[test]
    fn on_play_buffs_own_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-049".into()];
        g.players[0].battle.push(inst(2, &["T-SRC4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            8000,
            "5000 + 3000 from the [On Play] buff"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞ during the opponent's attack: blast into MegaKabuterimon, then
    // +3000 DP, then switch the in-flight attack onto MegaKabuterimon (＜Overflow＞ is also declared).
    #[test]
    fn blast_counter_buffs_and_switches_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // p0 (the opponent of the blaster) is attacking
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FOE"], false)); // p0 attacker
        g.players[1].battle.push(inst(2, &["T-SRC4"], true)); // p1 Lv.4 green blast source (suspended → attackable)
        g.players[1].hand = vec!["BT15-049".into()]; // p1 {Hand}[Counter]
        g.players[1].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2])); // the single hand counter → blast source
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&BUFF_PICK) => {
                    e.answer_choice(Answer::Iids(vec![2])) // +3000 onto the just-blast MegaKabuterimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // switch the attack to self
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        let c = e.committed();
        let inst2 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst2.stack(),
            vec!["T-SRC4", "BT15-049"],
            "blast-digivolved into MegaKabuterimon ACE"
        );
        // The +3000 buff landed (7000 base + 3000 = 10000), so it survives the redirected battle vs
        // the 5000 attacker (the attack was switched onto it; the attacker is deleted).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the redirected attacker lost"
        );
        // Switching onto the Digimon that is ALREADY the target (the blast landed on
        // the attacked stack) is not a target change — no phantom switched re-announce.
        let declared: Vec<_> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::AttackDeclared {
                    target, switched, ..
                } => Some((target.as_ref().and_then(|t| t.iid), *switched)),
                _ => None,
            })
            .collect();
        assert_eq!(
            declared,
            vec![(Some(2), false)],
            "same-target switch is not re-announced"
        );
    }

    // A counter-window switch that CHANGES the target (player → the blast-digivolved
    // MegaKabuterimon) is re-announced — the switched AttackDeclared display fact + the
    // `TargetSwitched` broadcast, exactly like the `[When Attacking]`/＜Raid＞ windows.
    // (Revert the post-counter `announce_target_switch` in `run_attack` → fails.)
    #[test]
    fn counter_switch_from_player_attack_is_reannounced() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FOE"], false)); // p0 attacker
        g.players[1].battle.push(inst(2, &["T-SRC4"], false)); // p1 Lv.4 green blast source
        g.players[1].hand = vec!["BT15-049".into()]; // p1 {Hand}[Counter]
        g.players[1].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[1].security = vec![SecCard::down("T-SRC4".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2])); // the single hand counter → blast source
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&BUFF_PICK) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        crate::effective_dp(e.game(), &reg, 2),
                        10000,
                        "the DP boost lands before asking to redirect the attack"
                    );
                    let mut declined = Engine::restore(e.snapshot(), &reg);
                    assert_eq!(
                        declined.answer_choice(Answer::Bool(false)),
                        StepResult::Idle
                    );
                    assert_eq!(crate::effective_dp(declined.committed(), &reg, 2), 10000);
                    assert!(declined.committed().players[1].security.is_empty());
                    assert!(!declined.events().iter().any(|ev| matches!(
                        ev,
                        ClientEvent::AttackDeclared { switched: true, .. }
                    )));
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the attack fully resolved");
        let c = e.committed();
        // The redirected battle ran instead of the security check: 5000 attacker vs 10000
        // (7000 + 3000 buff) — the attacker is deleted, security untouched.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the redirected attacker lost"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no security check after the switch"
        );
        let declared: Vec<_> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::AttackDeclared {
                    target, switched, ..
                } => Some((target.as_ref().and_then(|t| t.iid), *switched)),
                _ => None,
            })
            .collect();
        assert_eq!(
            declared,
            vec![(None, false), (Some(2), true)],
            "the counter switch re-announces the in-flight target as switched"
        );
    }

    // The Q2627 interaction: the counter-window switch announce fires `TargetSwitched`, and the
    // ATTACKER's own reactor (BT16-032 Sheepmon "you may end the attack") resolves in that
    // settle — the ended attack must skip block/battle/security. (Revert the post-announce
    // `current_attack_ended` check in `run_attack` → the battle runs, Sheepmon dies → fails.)
    #[test]
    fn counter_switch_reactor_can_end_the_attack() {
        use crate::cards::card_bt16_032::CARD as SHEEPMON;
        let reg = Registry::new(vec![&CARD, &SHEEPMON, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-032"], false)); // ＜Collision＞ attacker
        g.players[1].battle.push(inst(2, &["T-SRC4"], false)); // Lv.4 green blast source
        g.players[1].hand = vec!["BT15-049".into()];
        g.players[1].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[1].security = vec![SecCard::down("T-SRC4".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2])); // the single hand counter → blast source
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // Both yes/no gates answer yes: p1's "switch the target?", then p0's
                // Sheepmon "end the attack?".
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        assert_eq!(r, StepResult::Idle, "the attack fully resolved");
        let c = e.committed();
        // Ended at the switch reactor: NO battle (the 5000 attacker would lose to the 10000
        // MegaKabuterimon) and NO security check.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attack ended before battle"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the switched target survives"
        );
        assert_eq!(c.players[1].security.len(), 1, "no security check");
    }
}
