//! AD1-014 MetalGarurumon（メタルガルルモン） — Digimon / Blue·Purple / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Cyborg]/[ADVENTURE]/[Hero].
//! Digivolve (standard): Blue·Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.5 w/[Garurumon] in name or w/[ADVENTURE]/[Hero] trait: Cost 3
//! [Effect]
//!   ＜Blocker＞ ＜Evade＞
//!   [On Play] [When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's
//!     level 5 or lower Digimon. Then, for every 2 of your Tamers' colors, 1 of your opponent's
//!     Digimon or Tamers can't suspend until their turn ends.
//! [Inherited Effect]
//!   [When Attacking] [Once Per Turn] If this Digimon has [Garurumon] or [Omnimon] in its name,
//!     1 of your opponent's Digimon or Tamers can't suspend until their turn ends.
//! [Security] (none)
//! Q&A: (no official Q&A for this card)
//!
//! References: §15-14, §4-13.

use crate::card_query::catalog::ad1_014 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_014::DELETE_PICK;
use crate::decision::prompt::catalog::ad1_014::INH_LOCK_PICK;
use crate::decision::prompt::catalog::ad1_014::LOCK_PICK;
use crate::decision::prompt::catalog::ad1_014::UNSUSPEND_GATE;

/// The opponent's face-up Digimon or Tamers — a card-type OR pool the AND-only `Filter` can't
/// express (the EX12-051 idiom). Suspended
/// instances stay in: locking one still bites after their unsuspend phase.
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// box1 (all three timings, one shared OPT key): mandatory delete of 1 opponent Lv.≤5 Digimon;
/// THEN, for every 2 of the controller's Tamers' distinct colours, lock 1 opponent
/// Digimon-or-Tamer out of suspending until their turn ends.
fn delete_then_lock_suspends(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 of your opponent's level 5 or lower Digimon." — mandatory labeled pick.
    let deleted =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &DELETE_PICK)?;
    if let Some(t) = deleted {
        ops.push(Op::Delete { iid: t });
    }
    if ops.is_empty() {
        return lock_after_delete(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| lock_after_delete(ctx)))
}

fn lock_after_delete(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Then, for every 2 of your Tamers' colors, 1 of your opponent's Digimon or Tamers can't
    // suspend until their turn ends." — one mass pick of n distinct targets (see header note);
    // all candidates and Tamer colors come from the actual post-deletion board.
    let colors = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true);
    let n = colors / 2;
    if n > 0 {
        let cands = opponent_digimon_or_tamers(ctx);
        let k = n.min(cands.len());
        if k > 0 {
            let duration = until_their_turn_end(ctx);
            let k = u8::try_from(k).unwrap_or(u8::MAX);
            let mut picked = ctx.pick_from_iids_prompt(cands, k, k, &LOCK_PICK)?;
            picked = picked.into_iter().fold(Vec::new(), |mut unique, iid| {
                if !unique.contains(&iid) {
                    unique.push(iid);
                }
                unique
            });
            {
                let batch_targets = picked;
                ops.extend(
                    Simultaneous::Restrict {
                        targets: batch_targets.clone(),
                        restriction: Restriction::Suspend,
                        duration,
                    }
                    .into_ops(),
                );
            }
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// box2 `[All Turns][OPT]` (`When::WhenSuspended` broadcast): when any of the controller's own
/// field Digimon suspend (any cause, self included), this Digimon may unsuspend.
fn your_digimon_suspended_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

/// Inherited `[When Attacking][OPT]`: if the HOST's live name contains [Garurumon] or
/// [Omnimon], 1 opponent Digimon-or-Tamer can't suspend until their turn ends (mandatory pick).
fn inherited_lock_one(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_GARURUMON)
        && !ctx.matches_name(&me, &query::NAME_CONTAINS_OMNIMON)
    {
        return Ok(Outcome::Nothing);
    }
    let cands = opponent_digimon_or_tamers(ctx);
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &INH_LOCK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-014",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::ADVENTURE,
        crate::TypeTrait::HERO,
    ],
    digivolve: &[
        // §4-24: the printed Blue·Purple line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.5 w/[Garurumon] in name or w/[ADVENTURE]/[Hero] trait: Cost 3 — three OR lines
        // (the EX12-035 sibling encoding).
        DigivolveReq {
            name: Some("ガルルモン"),
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["アドベンチャー"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ヒーロー"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Blocker, Property::Evade],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon suspend, this Digimon may unsuspend.",
                "【お互いのターン】[ターンに1回]自分のデジモンがレストしたとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］我方數碼寶貝休息時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's level 5 or lower Digimon. Then, for every 2 of your Tamers' colors, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【登場時】【進化時】【アタック時】[ターンに1回]Lv.5以下の相手のデジモン1体を消滅させる。その後、相手のターン終了まで、自分のテイマーの色2色ごとに、相手のデジモン/テイマー1体はレストできない。",
                "【登場時】【進化時】【攻擊時】［每回合1次］消滅對方1隻Lv.5以下的數碼寶貝。之後，在對方回合結束前，我方馴獸師每有2種顏色，對方1隻數碼寶貝/馴獸師無法休息。",
                "【登场时】【进化时】【攻击时】[每回合1次]消灭对方1只等级不高于Lv.5的数码宝贝。此后，直到对方的回合结束为止，我方的驯兽师每有2种颜色，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has [Garurumon] or [Omnimon] in its name, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【アタック時】[ターンに1回]このデジモンが名称に「ガルルモン」/「オメガモン」を含むなら、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【攻擊時】［每回合1次］若此數碼寶貝的名稱包含「加魯魯獸」/「奧米加獸」，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【攻击时】[每回合1次]若此数码宝贝的名称中包含“加鲁鲁兽”/“奥米加兽”，则直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_then_lock_suspends(ctx),
        };
        &[
            BOX_0.at(When::OnPlay),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::WhenSuspended,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| your_digimon_suspended_may_unsuspend(ctx),
                },
            ),
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| inherited_lock_one(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER_RB: CardDef = CardDef {
        number: "T-TRB",
        name: "Redblue Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER_GY: CardDef = CardDef {
        number: "T-TGY",
        name: "Greenyellow Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "Opposing Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Threemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A plain low-DP body (deck fill / security / attacker fodder).
    static FILL: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A [Garurumon]-named host top (the inherited gate's positive case).
    static WGARU: CardDef = CardDef {
        number: "T-WGA",
        name: "Wereガルルモン Test",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A host top with neither [Garurumon] nor [Omnimon] in its name.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &TAMER_RB, &TAMER_GY, &OPP_TAMER, &LV5, &LV3, &LV6, &FILL, &WGARU, &PLAIN,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 100;
        g
    }

    fn restricted_suspend(g: &Game, p: usize, iid: crate::Iid) -> bool {
        g.players[p]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .is_some_and(|i| {
                i.buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Suspend)))
            })
    }

    // box1 [On Play]: delete 1 Lv.≤5 opponent Digimon (Lv.6 not offered), then 4 distinct Tamer
    // colours → 2 lock targets (Digimon AND Tamer both targetable). The lock then bites: playing
    // at memory 2 hands the turn to the opponent, whose restricted Digimon cannot even DECLARE
    // an attack (§11-2-5 / N8) while an unrestricted one still can.
    #[test]
    fn on_play_deletes_lv5_then_locks_one_per_two_tamer_colors() {
        let reg = registry();
        let mut g = base();
        g.memory = 2; // 2 − 12 = −10: payable and hands over after the effect
        g.players[0].battle.push(inst(2, &["T-TRB"], false));
        g.players[0].battle.push(inst(3, &["T-TGY"], false));
        g.players[0].hand = vec!["AD1-014".into()];
        g.players[0].security = vec!["T-FIL".into()];
        g.players[1].battle.push(inst(10, &["T-LV5"], false));
        g.players[1].battle.push(inst(11, &["T-LV3"], false));
        g.players[1].battle.push(inst(12, &["T-LV6"], false));
        g.players[1].battle.push(inst(13, &["T-OTM"], false));
        g.players[1].deck = vec!["T-FIL".into(), "T-FIL".into()]; // the turn-start draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label == Some(DELETE_PICK.text().clone()) =>
                {
                    assert_eq!(
                        options,
                        vec![10, 11],
                        "only Lv.≤5 Digimon are delete candidates"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label == Some(LOCK_PICK.text().clone()) =>
                {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "deletion completes before choosing the locks"
                    );
                    // 4 Tamer colours → 2 targets; the deleted iid 10 is excluded, the Tamer is in.
                    assert_eq!(options, vec![11, 12, 13]);
                    e.answer_choice(Answer::Iids(vec![12, 13]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 Digimon was deleted"
        );
        assert!(restricted_suspend(c, 1, 12), "the Digimon lock landed");
        assert!(restricted_suspend(c, 1, 13), "the TAMER lock landed");
        assert!(
            !restricted_suspend(c, 1, 11),
            "the unpicked candidate is free"
        );
        assert_eq!(c.turn, 1, "memory crossed — the opponent's turn started");
        // §11-2-5 / N8 enforcement across the handover ("until their turn ends" =
        // UntilNextTurn survives into the opponent's turn): the locked Digimon can't declare.
        let mut r = e.act(Action::Attack {
            attacker: 12,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            // Any surfaced offer here is the defender's Block pick (min 0) — decline it.
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no security check — the attack was refused"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 12)
                .is_some_and(|i| !i.suspended),
            "the locked attacker never suspended"
        );
        // Control: the UNRESTRICTED Digimon attacks fine — the refusal above was the lock.
        let mut r = e.act(Action::Attack {
            attacker: 11,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 8 {
            guard += 1;
            // The only offer is the defender's Block pick (min 0) — decline it.
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            0,
            "the unrestricted attack checked security"
        );
    }

    // box1 [When Digivolving]: digivolving via the base Blue line also fires the shared handler
    // (box #1, not [On Play]'s #0 — a fresh game, since the three timings share one OPT key).
    #[test]
    fn when_digivolving_deletes_lv5_opponent() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5AD14",
            name: "T-SRC5AD14",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &LV5]);
        let mut g = base();
        g.memory = 4;
        g.players[0].battle.push(inst(1, &["T-SRC5AD14"], false));
        g.players[0].hand = vec!["AD1-014".into()];
        g.players[1].battle.push(inst(10, &["T-LV5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![10])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent was deleted"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-014"));
    }

    // box1 [When Attacking]: attacking the player also fires the shared handler (box #2).
    #[test]
    fn when_attacking_deletes_lv5_opponent() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-014"], false)); // entered_turn 0 != turn_count 5
        g.players[1].battle.push(inst(10, &["T-LV5"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Number(2),
                Answer::Bool(false), // box2's own [All Turns] "may unsuspend" (self-suspend on declare)
                Answer::Bool(false), // ditto (broadcast fires per suspending instance)
                Answer::Iids(vec![10]), // box1's mandatory delete pick
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent was deleted"
        );
    }

    // box2 [All Turns][OPT]: another of your Digimon suspends by attacking → this suspended
    // MetalGarurumon may unsuspend; the ONE key is then spent — its own later attack (a
    // self-suspend, which also qualifies as "any of your Digimon") gets no second offer.
    #[test]
    fn your_digimon_suspending_unsuspends_this_and_burns_the_key() {
        let reg = registry();
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["AD1-014"], true)); // suspended — the unsuspend target
        // The attacker that suspends — DP 8000 so the 2000-DP security battles never kill it.
        g.players[0].battle.push(inst(2, &["T-LV6"], false));
        g.players[1].security = vec!["T-FIL".into(), "T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                assert_eq!(
                    e.decision()
                        .unwrap()
                        .prompt
                        .processing_label
                        .as_ref()
                        .or(label.as_ref()),
                    Some(UNSUSPEND_GATE.text())
                );
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(label.as_ref(), Some(UNSUSPEND_GATE.text()));
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the attack's declaration suspend offered the unsuspend"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "MetalGarurumon unsuspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the attacker stayed suspended"
        );
        // Its own attack now: the self-suspend re-broadcasts, but the OPT key is spent — no
        // offer, it stays suspended (box1 is silent: no opponent Digimon, no Tamer colours).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("[Once Per Turn] spent — no second offer")
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "no second unsuspend the same turn"
        );
    }

    // Inherited [When Attacking][OPT]: buried under a [Garurumon]-named host, the attack locks 1
    // opponent Digimon-or-Tamer (the Tamer picked here) out of suspending until their turn ends.
    #[test]
    fn inherited_locks_one_when_garurumon_host_attacks() {
        let reg = registry();
        let mut g = base();
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, &["AD1-014", "T-WGA"], false));
        g.players[1].battle.push(inst(10, &["T-LV3"], true)); // suspended defender
        g.players[1].battle.push(inst(11, &["T-OTM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(label.as_ref(), Some(INH_LOCK_PICK.text()));
                    assert_eq!(options, vec![10, 11], "Digimon AND Tamer are candidates");
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            restricted_suspend(c, 1, 11),
            "the opponent's Tamer was locked"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the battle still resolved — the 2000-DP defender lost"
        );
    }

    // The inherited gate: a host with neither [Garurumon] nor [Omnimon] in its name stays silent.
    #[test]
    fn inherited_silent_without_matching_host_name() {
        let reg = registry();
        let mut g = base();
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, &["AD1-014", "T-PLN"], false));
        g.players[1].battle.push(inst(10, &["T-LV3"], true));
        g.players[1].battle.push(inst(11, &["T-OTM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&INH_LOCK_PICK) {
                panic!("the name gate failed — the inherited box must not fire");
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(!restricted_suspend(c, 1, 10));
        assert!(!restricted_suspend(c, 1, 11));
    }

    #[test]
    fn static_shape() {
        assert_eq!(
            CARD.digivolve.len(),
            5,
            "two §4-24 colour lines + three SDC alternative lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("ガルルモン") && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アドベンチャー"] && r.level == Some(5) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ヒーロー"] && r.level == Some(5) && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(CARD.properties.contains(&Property::Evade));
        assert!((1..3).all(|i| CARD.effects[0].shares_box_with(&CARD.effects[i])));
    }
    #[test]
    fn evaded_deletion_still_leaves_a_lock_candidate() {
        static EVADER: CardDef = CardDef {
            number: "T-AD14-EVADE",
            name: "Evader",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            properties: &[Property::Evade],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TAMER_RB, &EVADER, &LV6]);
        let mut g = base();
        g.memory = 10;
        g.players[0].battle.push(inst(2, &["T-TRB"], false));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle.push(inst(10, &[EVADER.number], false));
        g.players[1].battle.push(inst(11, &["T-LV6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_lock = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if d.prompt.label.as_ref() == Some(&LOCK_PICK) {
                        assert_eq!(options, vec![10, 11]);
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .unwrap()
                                .suspended
                        );
                        saw_lock = true;
                    }
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_lock);
        assert!(restricted_suspend(e.committed(), 1, 10));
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
                .push(self_gate_instance(1, &["AD1-014"], suspended));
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
                        assert_eq!(decision.prompt.source.as_deref(), Some("AD1-014"));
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
                assert_eq!(carrier.stack_top().map(String::as_str), Some("AD1-014"));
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
