//! BT17-073 DexDorugoramon（デクスドルゴラモン） — Digimon / Purple·Black / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Undead]/[X Antibody]/[SoC].
//! Digivolve: Purple/Black Lv.5: Cost 5.
//! Special Digivolution Condition: [Digivolve] [Dorugoramon]: Cost 2
//! Effect: [Trash] [All Turns] When one of your [Dorugoramon] would be deleted, by digivolving it into
//!           this card without paying the cost, prevent that deletion.
//!         [When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, if [Dorugoramon] is
//!           in this Digimon's digivolution cards or this digivolved from the trash, delete all of
//!           your opponent's Digimon with the lowest level.
//!         [All Turns] [Once Per Turn] When another Digimon is deleted, you may unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q2838 — the `[Trash][All Turns]` effect triggers ONLY while THIS card sits in the trash and your
//!     [Dorugoramon] would be deleted (the N1 trash-zone prevent-leave window).
//!   Q2839 — it can prevent a DP-0 deletion; the DP reduction carries over, so a still-0-DP Digimon is
//!     re-deleted by the §17 rule check after the digivolve.

use crate::card_query::catalog::bt17_073 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_073::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt17_073::TRASH_PREVENT;
use crate::decision::prompt::catalog::bt17_073::UNSUSPEND_GATE;

static TRASH_PREVENT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_PREVENT),
    payment: CostPlan::One(CostPart::Digivolve {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                common::trash_prevent_targets(ctx, &crate::card_query::catalog::bt17_073::PRINTED_1)
            },
            prompt: &common::TRASH_PREVENT_PICK,
            auto_single: true,
        },
        card: CostEvolutionCard::ThisTrash,
        payment: &Payment::WithoutPaying,
    }),
    benefit: &EffectStage::Process(|_, input| {
        let Some(target) = input.paid().and_then(|paid| paid.field_target(0)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::replace(Replace::PreventLeaves {
            targets: vec![target],
        }))
    }),
});

/// "[Dorugoramon] is in this Digimon's digivolution cards".
fn dorugoramon_in_stack(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.battle(ctx.controller).find(|i| i.iid() == me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::PRINTED_1.matches(&d))
}

/// "or this digivolved from the trash" — an independent OR branch: a card effect can put this
/// onto a stack that never held a [Dorugoramon].
fn digivolved_from_trash(ctx: &Ctx) -> bool {
    matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    )
}

/// "Then, if [Dorugoramon] is in this Digimon's digivolution cards or this digivolved from the
/// trash, delete all of your opponent's Digimon with the lowest level."
///
/// Read on the POST-＜De-Digivolve＞ board (§15-8-3-7 — an unspecified reference during
/// processing uses the state at processing time). The peel is what CHANGES a target's level, and
/// how far it peels is the controller's §16-12 declaration, so the pre-op minimum this used to take
/// was a forecast of the card's own op. "Lowest level" is over LEVELLED opponent Digimon only (a
/// level-less card can't be "lowest level" — ST16-12/ST22-14/BT12-110 precedent).
fn delete_lowest_level_opponents(ctx: &Ctx, me: Iid) -> Outcome {
    if !dorugoramon_in_stack(ctx, me) && !digivolved_from_trash(ctx) {
        return Outcome::Nothing;
    }
    let min_level = CardNumber::lowest(
        ctx.all_digimons(Filter::opponent_digimon())
            .into_iter()
            .map(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
            }),
    );
    if !min_level.exists() {
        return Outcome::Nothing;
    }
    let ops: Vec<Op> = Simultaneous::Delete {
        targets: ctx.all_digimons(
            Filter::opponent_digimon()
                .min_level(min_level)
                .max_level(min_level),
        ),
    }
    .into_ops();
    if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    }
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // ＜De-Digivolve 3＞ 1 of your opponent's Digimon.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        // No target: an empty step 1 is not a legal `Outcome::then_sequence`, and there is no peel to read
        // after, so the "Then" clause runs on the board as it stands.
        return Ok(delete_lowest_level_opponents(ctx, me));
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve {
            iid: target,
            max: 3,
        }],
        move |ctx, _applied| Ok(delete_lowest_level_opponents(ctx, me)),
    ))
}

fn on_another_deleted(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-073",
    name: "デクスドルゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dorugoramon]: Cost 2
        DigivolveReq {
            name_exact: Some("ドルゴラモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜De-Digivolve 3＞ 1 of your opponent's Digimon. Then, if [Dorugoramon] is in this Digimon's digivolution cards or this digivolved from the trash, delete all of your opponent's Digimon with the lowest level.",
                "【進化時】相手のデジモン1体を≪退化3≫。その後、このデジモンの進化元に「ドルゴラモン」があるか、トラッシュから進化していたなら、最もLv.の低い相手のデジモン全てを消滅させる。",
                "【進化時】將對方1隻數碼寶貝《退化3》。之後，若此數碼寶貝的進化元中有「多路戰龍獸」，或從廢卡區中進化，消滅對方全數Lv.最低的數碼寶貝。",
                "【进化时】将对方的1只数码宝贝《退化3》。此后，若此数码宝贝的进化源中存在“多路战龙兽”，或从废弃区中进化，则消灭对方所有Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [All Turns]",
                "[トラッシュ]【お互いのターン】",
                "［廢卡區］【雙方回合】",
                "[废弃区]【双方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [All Turns] When one of your [Dorugoramon] would be deleted, by digivolving it into this card without paying the cost, prevent that deletion.",
                "[トラッシュ]【お互いのターン】自分の「ドルゴラモン」が消滅するとき、そのデジモンをこのカードにコストを支払わずに進化させることで、消滅しない。",
                "［廢卡區］【雙方回合】我方「多路戰龍獸」即將消滅時，不需耗費消耗值將該數碼寶貝進化成這張卡片，即不會消滅。",
                "[废弃区]【双方的回合】当我方的“多路战龙兽”将要被消灭时，可不支付费用将该数码宝贝进化成此卡牌，并使其不会被消灭。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When another Digimon is deleted, you may unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当其它数码宝贝被消灭时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_PREVENT_STAGES,
            },
        ),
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
                run: |ctx| on_another_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x_antibody_trait_is_hyphenated() {
        // Canonical [X Antibody] trait string is hyphenated ("X-Antibody"); the space form is a
        // silent no-op against every `base_traits` X-Antibody filter (130-file convention).
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    static DORUGORAMON: CardDef = CardDef {
        number: "T-DORA",
        name: "ドルゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        // a digivolution line so De-Digivolve has cards to peel.
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    #[test]
    fn special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ドルゴラモン") && r.cost == 2)
        );
    }

    // N1 [Trash][All Turns]: a [Dorugoramon] would be deleted by an effect → digivolve it into THIS
    // trash card to prevent the deletion. Then the [When Digivolving] De-Digivolve + delete-all-lowest
    // fires (a [Dorugoramon] is now buried). REVERT-PROOF.
    #[test]
    fn trash_prevent_then_dedigivolve_and_delete_lowest() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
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
        let reg = Registry::new(vec![&CARD, &DORUGORAMON, &DEL, &FOE3, &FOE5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-DORA"], false)); // the Dorugoramon (would be deleted)
        g.players[0].battle.push(inst(2, &["T-DEL"], false)); // the deleter
        g.players[0].deck = vec!["T-F3".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].trash = vec!["BT17-073".into()]; // the N1 trash responder
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // Lv3 = lowest → deleted
        g.players[1].battle.push(inst(11, &["T-F5"], false)); // Lv5 → survives the delete-lowest
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into prevent / unsuspend
                DecisionKind::ChooseDigimon { options, .. } => {
                    // De-Digivolve target: pick the Lv5 (it has digivolution cards to peel).
                    let pick = if options.contains(&11) {
                        11
                    } else {
                        *options.first().unwrap_or(&11)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                // The printed-line choice for the requirement-respecting trash digivolution.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Dorugoramon survived (now DexDorugoramon on top).
        let saved = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("survived");
        assert_eq!(
            saved.stack_top().map(String::as_str),
            Some("BT17-073"),
            "digivolved into DexDorugoramon"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT17-073"),
            "trash copy consumed"
        );
        // delete-all-lowest-level fired: the Lv3 opponent is gone.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-level (Lv3) opp deleted"
        );
    }

    // 「このデジモンの進化元に「ドルゴラモン」があるか、トラッシュから進化していたなら」 — two
    // independent conditions. Another card's effect can digivolve this out of the trash onto a
    // stack that never held a [Dorugoramon], and the from-trash branch alone satisfies the clause.
    #[test]
    fn digivolving_from_the_trash_deletes_without_a_buried_dorugoramon() {
        static OTHER5: CardDef = CardDef {
            number: "T-O5",
            name: "Other5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        // Stands in for BT20-097 and friends: a [Main] that digivolves iid 1 into the trash card.
        static TRASH_DIGIVOLVER: CardDef = CardDef {
            number: "T-TDV",
            name: "TrashDigivolver",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::EffectDigivolveFromTrash {
                                controller: ctx.controller,
                                target: ctx.game.test_reference(1),
                                trash_index: 0,
                                payment: Payment::WithoutPaying,
                                requirements: RequirementMode::test_respect(),
                                lines: LineScope::PrintedRequirements,
                                line_cost_cap: None,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER5, &TRASH_DIGIVOLVER, &FOE3, &FOE5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-O5"], false)); // no [Dorugoramon] anywhere in it
        g.players[0].battle.push(inst(2, &["T-TDV"], false));
        g.players[0].deck = vec!["T-F3".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].trash = vec!["BT17-073".into()];
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // Lv3 = lowest → deleted
        g.players[1].battle.push(inst(11, &["T-F5"], false)); // Lv5 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the unsuspend
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&11) {
                        11
                    } else {
                        *options.first().unwrap_or(&11)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the host stack");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT17-073"),
            "digivolved out of the trash"
        );
        assert_eq!(
            host.stack(),
            vec!["T-O5".to_string(), "BT17-073".to_string()],
            "no [Dorugoramon] in the digivolution cards — only the from-trash branch can fire"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-level (Lv3) opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv5 opponent is not the lowest level"
        );
    }

    // "delete all of your opponent's Digimon with the LOWEST level" is read on the
    // POST-＜De-Digivolve＞ board (§15-8-3-7). Peeling a Lv.5 top off a Lv.3 base moves the minimum
    // from 4 to 3, which changes WHICH Digimon the clause deletes. Reverting the clause to the
    // pre-op snapshot deletes the Lv.4 and spares the peeled one — the exact opposite board.
    #[test]
    fn the_peel_moves_the_lowest_level_before_the_delete_reads_it() {
        static FOE4: CardDef = CardDef {
            number: "T-F4",
            name: "Foe4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DORUGORAMON, &FOE3, &FOE4, &FOE5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-DORA"], false)); // a [Dorugoramon] to bury
        g.players[0].hand = vec!["BT17-073".into()];
        g.players[0].deck = vec!["T-F3".into(); 3];
        // The ＜De-Digivolve＞ target: Lv.5 on top of a Lv.3 base — Lv.5 now, Lv.3 after the peel.
        g.players[1].battle.push(inst(10, &["T-F3", "T-F5"], false));
        // Pre-peel this is the lowest level on the board (4 < 5); post-peel it is not (4 > 3).
        g.players[1].battle.push(inst(11, &["T-F4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the peeled Digimon became the lowest level, so it is the one deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 was only the lowest BEFORE the peel — a forecast would have deleted it"
        );
    }

    // [When Digivolving] WITHOUT a buried [Dorugoramon]: De-Digivolve only, no delete-all.
    #[test]
    fn when_digivolving_dedigivolve_only_without_dorugoramon() {
        static OTHER5: CardDef = CardDef {
            number: "T-O5",
            name: "Other5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER5, &FOE3, &FOE5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-O5"], false)); // NOT a Dorugoramon
        g.players[0].hand = vec!["BT17-073".into()];
        g.players[0].deck = vec!["T-F3".into(); 3];
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // Lv3
        g.players[1].battle.push(inst(11, &["T-F5", "T-F5"], false)); // Lv5 w/ a dv-card to peel
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                // The printed-line choice for the requirement-respecting trash digivolution.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // No buried Dorugoramon → no delete-all-lowest: the Lv3 opponent SURVIVES.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no delete-all (Lv3 survives)"
        );
    }

    // box2 [All Turns][OPT] `OnAnyDeletion`: ANOTHER Digimon (not this one) is deleted → you may
    // unsuspend this Digimon.
    #[test]
    fn on_any_deletion_unsuspends_when_another_digimon_dies() {
        static DEL: CardDef = CardDef {
            number: "T-DEL2",
            name: "Del2mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DEL, &FOE3]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-073"], true)); // suspended, on the board already
        g.players[0].battle.push(inst(2, &["T-DEL2"], false)); // the deleter
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // the victim (not `me`)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the unsuspend
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                // The printed-line choice for the requirement-respecting trash digivolution.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the victim was deleted"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("DexDorugoramon still on board")
                .suspended,
            "unsuspended by the OnAnyDeletion trigger"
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
                .push(self_gate_instance(1, &["BT17-073"], suspended));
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
                        assert_eq!(decision.prompt.source.as_deref(), Some("BT17-073"));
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
                assert_eq!(carrier.stack_top().map(String::as_str), Some("BT17-073"));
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
