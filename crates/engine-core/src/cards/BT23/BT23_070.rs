//! BT23-070 Belphemon (X Antibody)（ベルフェモンX抗体） — Digimon / Purple / Lv.6 / DP 14000 / play 14 / Mega / Virus /
//!   [Demon Lord]/[X Antibody]/[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 6.
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.6 w/[Belphemon] in name w/o [X Antibody] trait: Cost 2
//! [Effect]
//!   ＜Rush＞ ＜Piercing＞
//!   [When Digivolving] Delete all of your opponent's Digimon with the highest level. Then, if a
//!     card with [Belphemon] in its name is in this Digimon's digivolution cards, this Digimon
//!     attacks without suspending.
//!   [End of Attack] This Digimon may digivolve into [Belphemon: Sleep Mode] in the trash, ignoring
//!     digivolution requirements and without paying the cost.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q5341 — after processing the deletes, the attack is MANDATORY ("you must process as much of
//!   the [When Digivolving] effect as possible" — no decline). Q5342 — the attack may be declared
//!   even while this Digimon is ALREADY suspended.

use crate::card_query::catalog::bt23_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_070::SLEEP_GATE;
use crate::decision::prompt::catalog::bt23_070::SLEEP_PICK;

/// N10 pred: "Lv.6 … w/o [X Antibody] trait" — the level + negative-trait half of the special line
/// (the name half rides `from_name_contains`). Canonical trait spelling is HYPHENATED "X-Antibody".
fn lv6_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(6) && !crate::card_query::catalog::bt23_070::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: delete ALL opponent Digimon with the highest level; then, if a [Belphemon]
/// name sits in this Digimon's digivolution cards, this Digimon attacks without suspending
/// (mandatory, Q5341; declarable while suspended, Q5342).
fn wd_delete_highest_then_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "Delete all of your opponent's Digimon with the highest level" — every tied maximum, no pick.
    let max = CardNumber::highest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|i| {
                top_card_def(ctx.game, ctx.registry, i)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );

    if max.exists() {
        ops.extend(
            Simultaneous::Delete {
                targets: ctx.all_digimons(Filter::opponent_digimon().min_level(max)),
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        attack_if_belphemon_under(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            attack_if_belphemon_under(ctx, me)
        }))
    }
}

fn attack_if_belphemon_under(ctx: &Ctx, me: Iid) -> RunResult {
    let has_belphemon_under = ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    });
    if !has_belphemon_under {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker: me,
        end_of_turn: false,
        suspend: false,
        digimon_only: false,
    }]))
}

/// `[End of Attack]`: this Digimon may digivolve into a trash [Belphemon: Sleep Mode], ignoring
/// requirements and paying nothing.
fn end_of_attack_sleep_mode(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt23_070::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_BELPHEMON_SLEEP_MODE.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SLEEP_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &SLEEP_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: me,
            trash_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt23_070::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-070",
    name: "ベルフェモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 6,
        ..DigivolveReq::EMPTY
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: None,
        from_name_contains: Some("ベルフェモン"),
        from_pred: Some(lv6_without_x_antibody),
        cost: 2,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    properties: &[Property::Rush, Property::Piercing],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete all of your opponent's Digimon with the highest level. Then, if a card with [Belphemon] in its name is in this Digimon's digivolution cards, this Digimon attacks without suspending.",
                "【進化時】最もLv.の高い相手のデジモン全てを消滅させる。その後、このデジモンの進化元に名称に「ベルフェモン」を含むカードがあるなら、このデジモンでレストせずにアタックする。",
                "【進化時】消滅對方全數Lv.最高的數碼寶貝。之後，若此數碼寶貝的進化元中有名稱包含「貝爾菲獸」的卡片，此數碼寶貝不置為休息狀態進行攻擊。",
                "【进化时】消灭对方所有Lv.数值最高的数码宝贝。此后，若此数码宝贝的进化源中存在名称中包含“贝尔菲兽”的卡牌，则不将此数码宝贝转换为休息状态而进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] This Digimon may digivolve into [Belphemon: Sleep Mode] in the trash, ignoring digivolution requirements and without paying the cost.",
                "【アタック終了時】このデジモンをトラッシュの「ベルフェモン：スリープモード」に進化条件を無視してコストを支払わずに進化できる。",
                "【攻擊結束時】此數碼寶貝可無視進化條件，不需耗費消耗值即可進化成廢卡區中的「貝爾菲獸：睡眠型態」。",
                "【攻击结束时】可以将此数码宝贝无视进化条件且不支付费用进化成废弃区中的“贝尔菲兽：沉睡形态”。",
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
                run: |ctx| wd_delete_highest_then_attack(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_sleep_mode(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 [Belphemon]-named source WITHOUT the X-Antibody trait (satisfies the special line).
    static RAGE: CardDef = CardDef {
        number: "T-RAGE",
        name: "ベルフェモン：レイジモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Belphemon]-named source WITH the hyphenated X-Antibody trait (excluded by the pred).
    static RAGE_XA: CardDef = CardDef {
        number: "T-RAGEXA",
        name: "ベルフェモン：レイジモード (X Antibody)",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::DEMON_LORD, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // A plain purple Lv.5 (the printed cost-6 line; NOT [Belphemon]-named).
    static PUR5: CardDef = CardDef {
        number: "T-PUR5",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SLEEP: CardDef = CardDef {
        number: "T-SLEEP",
        name: "ベルフェモン：スリープモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    static OPP6A: CardDef = CardDef {
        number: "T-O6A",
        name: "Oppsixamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP6B: CardDef = CardDef {
        number: "T-O6B",
        name: "Oppsixbmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    #[test]
    fn static_shape() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        let c = &CARD.conditional_digivolve_from[0];
        assert_eq!((c.from_name_contains, c.cost), (Some("ベルフェモン"), 2));
        // The pred keeps the non-X-Antibody Lv.6 in and excludes the X-Antibody / Lv.5 sources.
        assert!(lv6_without_x_antibody(&LiveCard::loose(&RAGE)));
        assert!(
            !lv6_without_x_antibody(&LiveCard::loose(&RAGE_XA)),
            "X-Antibody trait excluded (\"w/o\")"
        );
        assert!(
            !lv6_without_x_antibody(&LiveCard::loose(&SLEEP)),
            "a Lv.5 fails the level half"
        );
        assert!(CARD.properties.contains(&Property::Rush));
        assert!(CARD.properties.contains(&Property::Piercing));
        // The two name reads stay split: "(X Antibody)" is part of the printed name (§2-3-1-4 covers
        // `ACE` only), so name-CONTAINS matches while the exact-name read does not.
        assert!(
            crate::test_name_contains(&CARD, "ベルフェモン"),
            "the §2-3-1-3 name-contains read matches (which is why the special line needs the \
             explicit \"w/o [X Antibody] trait\" exclusion)"
        );
        assert!(
            !crate::test_name_is(&CARD, "ベルフェモン"),
            "no §2-3-1-4 alias: the exact-name read must NOT match"
        );
    }

    // Special line (cost 2) from a plain [Belphemon: Rage Mode]: deletes ALL tied highest-level
    // opponent Digimon, then the mandatory no-suspend attack fires (a Belphemon is now a
    // digivolution card) — Q5341/Q5342: no decline gate, the attacker ends unsuspended.
    #[test]
    fn wd_deletes_all_highest_then_forced_attack_without_suspending() {
        let reg = Registry::new(vec![&CARD, &RAGE, &OPP6A, &OPP6B, &OPP4, &SEC, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RAGE"]));
        g.players[0].hand = vec!["BT23-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-O6A"]));
        g.players[1].battle.push(inst(11, &["T-O6B"]));
        g.players[1].battle.push(inst(12, &["T-O4"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The only optional stop is the [End of Attack] gate — decline it here.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 4, "the special line costs 2 (6 − 2 = 4)");
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 || i.iid == 11),
            "BOTH tied Lv.6 opponent Digimon were deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the Lv.4 (not the highest level) stayed"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the mandatory attack really resolved (the security check happened)"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            !me.suspended,
            "\"attacks without suspending\" (Q5342 flavour)"
        );
    }

    // Printed purple Lv.5 line from a NON-[Belphemon] source: the deletes happen but no Belphemon
    // digivolution card exists → NO attack (the opponent's security is untouched).
    #[test]
    fn wd_no_attack_without_belphemon_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &PUR5, &OPP6A, &SEC, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PUR5"]));
        g.players[0].hand = vec!["BT23-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-O6A"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.memory, 0, "the printed line costs 6");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the highest-level Digimon was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no [Belphemon] digivolution card → no forced attack"
        );
    }

    // The X-Antibody-trait Lv.6 source is NOT offered the cost-2 line (N10 negative pred);
    // it satisfies no line at all (the printed line needs a Lv.5).
    #[test]
    fn x_antibody_source_has_no_line() {
        let reg = Registry::new(vec![&CARD, &RAGE_XA, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-RAGEXA"]));
        g.players[0].hand = vec!["BT23-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-RAGEXA")),
            "no legal line — the digivolve is a no-op"
        );
        assert_eq!(c.memory, 6, "no cost paid");
    }

    // [End of Attack]: after an attack resolves, this Digimon may digivolve into a trash
    // [Belphemon: Sleep Mode] for free, ignoring requirements (a Lv.6 → Lv.5 "digivolve").
    #[test]
    fn end_of_attack_digivolves_into_trash_sleep_mode() {
        let reg = Registry::new(vec![&CARD, &SLEEP, &SEC, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT23-070"]));
        g.players[0].trash = vec!["T-SLEEP".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-SLEEP"),
            "digivolved into the trash [Belphemon: Sleep Mode]"
        );
        assert!(
            c.players[0].trash.iter().all(|x| x != "T-SLEEP"),
            "the Sleep Mode left the trash"
        );
        assert_eq!(c.memory, 6, "cost 0 — nothing paid");
    }

    #[test]
    fn deletion_replacement_can_remove_the_attack_condition() {
        static REPLACER: CardDef = CardDef {
            number: "T-REPLACE",
            name: "ReplaceMon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            effects: &[Effect::new(
                When::WouldBeDeleted,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![crate::OpData::TrashDigivolutionAt {
                                iid: ctx.game.test_reference(1),
                                stack_indices: vec![0]
                                    .into_iter()
                                    .map(|position| {
                                        crate::SelectedUnderCardData::test_selected(
                                            ctx.game.test_reference(1),
                                            position,
                                        )
                                    })
                                    .collect(),
                                count: None,
                            }],
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RAGE, &REPLACER, &FILL, &SEC]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-RAGE"]).with_suspended(true));
        g.players[0].hand = vec!["BT23-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-REPLACE"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        for _ in 0..10 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { .. } => e.answer_choice(Answer::Number(0)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(e.committed().players[0].battle[0].stack(), &["BT23-070"]);
        assert!(e.committed().players[0].trash.iter().any(|c| c == "T-RAGE"));
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.committed().players[1].security.len(), 1);
        assert!(e.committed().players[0].battle[0].suspended);
    }

    #[test]
    fn empty_enemy_field_still_requires_an_attack_while_suspended() {
        let reg = Registry::new(vec![&CARD, &RAGE, &FILL, &SEC]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-RAGE"]).with_suspended(true));
        g.players[0].hand = vec!["BT23-070".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        for _ in 0..10 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(e.committed().players[1].security.is_empty());
        assert!(e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().memory, 4);
    }
}
