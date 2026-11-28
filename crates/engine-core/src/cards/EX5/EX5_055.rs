//! EX5-055 HeavyLeomon（ヘヴィーレオモン） — Digimon / Black·Green / Lv.6 / DP 13000 / play 13 / Mega / Vaccine /
//!   [Machine].
//! Digivolve: Black·Green Lv.5: Cost 5 (§4-24 dump row `["black","green"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] Lv.5 w/[Leomon] in name: Cost 4.
//! [Effect]
//!   ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card without
//!     paying the cost.)
//!   [When Digivolving][On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, return 1
//!     of their 6000 DP or lower Digimon to the bottom of the deck.
//!   [End of Attack][Once Per Turn] Return 1 of your opponent's 4000 DP or lower Digimon to the bottom
//!     of the deck. If you didn't, unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3648, §15-15-5, §16-13, §16-27.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_055::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex5_055::RETURN4_PICK;
use crate::decision::prompt::catalog::ex5_055::RETURN6_PICK;

/// `[When Digivolving]`/`[On Deletion]`: ＜De-Digivolve 1＞ 1 opponent Digimon, then return 1
/// opponent Digimon with DP ≤ 6000 to the deck bottom. Both mandatory do-what-you-can.
fn dedigivolve_then_return(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
        ops.push(Op::DeDigivolve { iid: t, max: 1 });
    }
    if ops.is_empty() {
        return_small_digimon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            return_small_digimon(ctx)
        }))
    }
}

fn return_small_digimon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(6000),
        false,
        &RETURN6_PICK,
    )? {
        ops.push(Op::ReturnToDeckBottom { iid: t, top: false });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[End of Attack][Once Per Turn]`: return 1 opponent Digimon with DP ≤ 4000 to the deck bottom; if
/// you didn't (no legal target, or the chosen target could not be returned), unsuspend this Digimon.
fn end_of_attack_return_or_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(4000),
        false,
        &RETURN4_PICK,
    )?
    else {
        // "If you didn't" — no ≤4000 target existed ⇒ unsuspend this Digimon instead.
        return Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]));
    };
    // "If you didn't" — read from the applied report of the return.
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToDeckBottom { iid: t, top: false }],
        move |_ctx, applied| {
            Ok(if applied.took_effect(0) {
                Outcome::Nothing
            } else {
                Outcome::Sequence(vec![Op::Unsuspend { iid: me }])
            })
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-055",
    name: "ヘヴィーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // Printed "Black·Green Lv.5 cost 5" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Leomon] in name: Cost 4 (name-CONTAINS, §2-3-1-3).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            name: Some("レオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving][On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving][On Deletion] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, return 1 of their 6000 DP or lower Digimon to the bottom of the deck.",
                "【進化時】【消滅時】相手のデジモン1体を≪退化1≫。その後、DP6000以下の相手のデジモン1体をデッキの下に戻す。",
                "【進化時】【消滅時】將對方1隻數碼寶貝《退化1》。之後，將對方1隻DP值6000以下的數碼寶貝放回卡組下面。",
                "【进化时】【消灭时】将对方的1只数码宝贝《退化1》。此后，将对方1只DP不高于6000的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】［ターンに1回］",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] Return 1 of your opponent's 4000 DP or lower Digimon to the bottom of the deck. If you didn't, unsuspend this Digimon.",
                "【アタック終了時】［ターンに1回］DP4000以下の相手のデジモン1体をデッキの下に戻す。この効果で戻らなかったなら、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］將對方1隻DP值4000以下的數碼寶貝放回卡組下面。若以此效果沒有放回卡組，將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]将对方1只DP不高于4000的数码宝贝放回到其卡组最下方。若通过此效果没有放回，则将此数码宝贝转换为活跃状态。",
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
                run: |ctx| dedigivolve_then_return(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_then_return(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_attack_return_or_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Lv.4 (8000) over a Lv.3 under-card — a De-Digivolve target (peels to Lv.3).
    static OPP_UNDER3: CardDef = CardDef {
        number: "T-OU3",
        name: "Under3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP4: CardDef = CardDef {
        number: "T-OT4",
        name: "Top4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A small opponent Digimon (3000) — a ≤6000 and a ≤4000 return target.
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OSM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A mid opponent Digimon (5000) — the End-of-Attack attack target; above 4000 so not a return
    // candidate after it is deleted in battle.
    static OPP_MID: CardDef = CardDef {
        number: "T-OMD",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that deletes iid 1 to drive HeavyLeomon's [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Black Lv.5 body with no [Leomon] in its name: it matches ONLY the printed Black Lv.5 line,
    // so the digivolve asks no line-choice question of its own.
    static SRC_LV5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 0): the shared De-Digivolve-then-return body off a real
    // Black Lv.5 digivolution.
    #[test]
    fn when_digivolving_dedigivolves_then_returns() {
        let reg = Registry::new(vec![&CARD, &OPP_UNDER3, &OPP_TOP4, &OPP_SMALL, &SRC_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX5-055".into()];
        g.players[0].deck = vec!["T-B5".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OU3", "T-OT4"])); // De-Digivolve target
        g.players[1].battle.push(inst(11, &["T-OSM"])); // 3000 ≤ 6000 → return target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .stack()
                .len(),
            1
        );
        assert!(
            matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, .. } if options.contains(&10))
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-OU3".to_string()]),
            "the Lv.4 top was peeled off, leaving its Lv.3 under-card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤6000 Digimon left the battle area"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OSM"),
            "…to the BOTTOM of its owner's deck"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            7 - 5,
            "the Black Lv.5 line cost 5"
        );
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 5)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(5) && r.cost == 5)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("レオモン") && r.cost == 4)
        );
        assert!(CARD.properties.contains(&Property::Fortitude));
    }

    // [On Deletion]: deleting a 1-card HeavyLeomon (no digivolution cards → ＜Fortitude＞ doesn't fire)
    // De-Digivolves the opponent's Lv.4 (peels to its Lv.3 under-card) then returns their small
    // (3000 ≤ 6000) Digimon to the deck bottom.
    #[test]
    fn on_deletion_dedigivolves_then_returns_small() {
        let reg = Registry::new(vec![&CARD, &DELETER, &OPP_UNDER3, &OPP_TOP4, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-055"])); // 1-card stack → no ＜Fortitude＞ replay
        g.players[0].battle.push(inst(9, &["T-DEL"]));
        g.players[1].battle.push(inst(10, &["T-OU3", "T-OT4"])); // Lv.4 over Lv.3 → De-Dig target
        g.players[1].battle.push(inst(11, &["T-OSM"])); // 3000 → return target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        // The two picks (De-Digivolve then return) share the same candidate set [10, 11], so
        // distinguish them by ORDER, not by options: the first ChooseDigimon is the De-Digivolve.
        let mut dedigi_done = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if !dedigi_done => {
                    dedigi_done = true;
                    e.answer_choice(Answer::Iids(vec![10])) // De-Digivolve iid 10
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10),
                        "peeled 3000 DP is a fresh return candidate"
                    );
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .stack()
                            .len(),
                        1
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 survives De-Dig");
        assert_eq!(
            opp10.stack().len(),
            1,
            "iid 10 was De-Digivolved (Lv.4 top peeled to the Lv.3 under-card)"
        );
        assert_eq!(
            opp10.stack_top().map(String::as_str),
            Some("T-OU3"),
            "…now topped by its Lv.3"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 3000 opponent was returned"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OSM"),
            "…to the bottom of the deck"
        );
    }

    // [End of Attack]: HeavyLeomon attacks; with a ≤4000 opponent Digimon it returns it to the deck
    // bottom (does NOT unsuspend itself).
    #[test]
    fn end_of_attack_returns_small_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_MID, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-055"]));
        let mut mid = inst(20, &["T-OMD"]);
        mid.suspended = true; // a legal attack target (5000, deleted in battle by the 13000 attacker)
        g.players[1].battle.push(mid);
        g.players[1].battle.push(inst(10, &["T-OSM"])); // 3000 → the End-of-Attack return target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3000 opponent was returned at End of Attack"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OSM"),
            "…to the deck bottom"
        );
        // A return happened, so HeavyLeomon was NOT unsuspended (it stays suspended from its attack).
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "with a return target, ＜this Digimon＞ is not unsuspended"
        );
    }

    // [End of Attack]: with NO ≤4000 opponent Digimon, HeavyLeomon unsuspends itself instead ("If you
    // didn't"). Revert-proof: without the `Op::Unsuspend`, the attacker stays suspended.
    #[test]
    fn end_of_attack_unsuspends_self_when_no_small_target() {
        let reg = Registry::new(vec![&CARD, &OPP_MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-055"]));
        let mut mid = inst(20, &["T-OMD"]);
        mid.suspended = true; // 5000 attack target, deleted in battle → opponent has no ≤4000 Digimon
        g.players[1].battle.push(mid);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 5000 target lost the battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "no ≤4000 target ⇒ HeavyLeomon unsuspended itself"
        );
    }

    // (§15-15-5, Q1814's family for the return shape): the only ≤4000 target can't be
    // returned by effects — the pick is still mandatory, the return is blocked, and "if you didn't"
    // is read from the applied report ⇒ HeavyLeomon unsuspends itself.
    #[test]
    fn end_of_attack_unsuspends_self_when_the_only_target_is_return_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::ReturnByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_MID, &IMMUNE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-055"]));
        let mut mid = inst(20, &["T-OMD"]);
        mid.suspended = true; // 5000 attack target, deleted in battle by the 13000 attacker
        g.players[1].battle.push(mid);
        g.players[1].battle.push(inst(10, &["T-IMM"])); // 3000 ⇒ the forced return target, immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut picked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune target is still offered");
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            picked,
            "the return pick is mandatory even for an immune target"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 5000 target lost the battle"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target stays on the field"
        );
        assert!(
            c.players[1].deck.is_empty(),
            "nothing was returned to the deck bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "chosen but not returned ⇒ HeavyLeomon unsuspended itself"
        );
    }
}
