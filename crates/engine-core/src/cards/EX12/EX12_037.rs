//! EX12-037 Omnimon（オメガモン） — Digimon / Blue·Yellow·Red / Lv.7 / DP 15000 / play 15 / Mega / Vaccine /
//!   [Holy Warrior]/[Royal Knight]/[ME]/[VB].
//! Digivolve (standard): Blue·Yellow·Red Lv.6: Cost 5 (§4-24 tri-colour = THREE single-colour
//!   OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.6 w/[ME]/[VB] trait: Cost 5
//!   [DNA Digivolve] Blue/yellow Lv.6 + red/black Lv.6: Cost 0
//! [Effect]
//!   ＜Piercing＞ ＜Blocker＞ ＜Barrier＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon.
//!     Then, for every 5 of this Digimon's digivolution cards, activate 1 of the effects below:
//!     ・1 of your opponent's Digimon gets -13000 DP until their turn ends.
//!     ・Trash your opponent's top security card. Then, ＜Recovery +1＞.
//! [Inherited] / [Security] (none)
//! Q&A: Q6795 (the SAME mode may be chosen multiple times), Q6796 (choose → resolve → choose the
//!   next), Q6797 (N is SNAPSHOTTED at activation — later count changes don't alter the number
//!   of activations), Q6798 (a 0-DP Digimon is deleted only at the rule check AFTER the whole
//!   effect resolves, all at once), Q7191 (2026-08-18: if this card LEAVES the battle area
//!   during the delete, the "for every 5" half can't be processed — a departed card's
//!   digivolution cards can't be referenced, so the Q6797 snapshot does not survive it).
//!
//! References: §15-14-1, §15-4-1, §15-8-3-7, §16-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_037::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_037::DELETE_PICK;
use crate::decision::prompt::catalog::ex12_037::MODE_DP_MINUS;
use crate::decision::prompt::catalog::ex12_037::MODE_PICK;
use crate::decision::prompt::catalog::ex12_037::MODE_RECOVERY;

/// `[When Digivolving][When Attacking][OPT]`: delete 1 opponent Digimon (step 1), then for
/// every 5 of this Digimon's digivolution cards activate one of the two modes, one step each
/// (repeats allowed, Q6795; each chosen after the previous resolved, Q6796).
fn delete_then_per_five(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q6797: the activation count is referenced AT ACTIVATION — read once, before anything
    // applies, and carried through the steps.
    let n = digivolution_card_count(ctx.game, &me) / 5;
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let Some(t) = ctx
        .pick_from_iids_prompt(opps, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        // No opponent Digimon: nothing to delete, straight to the modes.
        return activate_modes(ctx, n);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: t }],
        move |ctx, _| {
            // Q7191: if THIS Digimon left the battle area during step 1 (an immediate-type
            // "when ... would leave" reaction), its digivolution cards can no longer be
            // referenced, so the "for every 5 of this Digimon's digivolution cards" half can't
            // be processed at all — the snapshotted N does not survive the host's departure.
            // (Contrast Q7192: a "then" half that doesn't read the departed card still resolves.)
            if crate::find_instance(ctx.game, me).is_none() {
                return Ok(Outcome::Nothing);
            }
            activate_modes(ctx, n)
        },
    ))
}

/// One "activate 1 of the effects below" iteration with `remaining` activations left, on the
/// board as it stands (the previous mode's ops have applied — Q6796). A mode with nothing to
/// do (no −13000 target) costs its activation and moves straight on.
fn activate_modes(ctx: &Ctx, remaining: usize) -> RunResult {
    if remaining == 0 {
        return Ok(Outcome::Nothing);
    }
    let ops = match ctx.pick_mode_prompt(&[&MODE_DP_MINUS, &MODE_RECOVERY], &MODE_PICK)? {
        0 => {
            let cands = ctx.all_digimons(Filter::opponent_digimon());
            match ctx
                .pick_from_iids_prompt(cands, 1, 1, &DEBUFF_PICK)?
                .first()
            {
                Some(t) => vec![Op::ModifyDp {
                    iid: t.clone(),
                    delta: -13000,
                    duration: until_their_turn_end(ctx),
                }],
                None => Vec::new(),
            }
        }
        _ => vec![
            Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: 1,
            },
            // ＜Recovery +1＞ (§16-6): the controller's own deck top → own security.
            Op::ToSecurityFromDeck {
                player: ctx.controller,
                n: 1,
            },
        ],
    };
    let rest = remaining.saturating_sub(1);
    if ops.is_empty() {
        return activate_modes(ctx, rest);
    }
    if rest == 0 {
        return Ok(Outcome::Sequence(ops));
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        activate_modes(ctx, rest)
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-037",
    name: "オメガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::ME,
        crate::TypeTrait::VB,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.6 w/[ME]/[VB] trait: Cost 5 (one line per trait).
        DigivolveReq {
            traits: &["ME"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["VB"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue/yellow Lv.6 + red/black Lv.6: Cost 0 — {B,Y}×{R,Bk} = 4 combos
    // (the EX9-045 idiom: the engine ORs across the slice, both orderings per req).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
    ],
    properties: &[Property::Piercing, Property::Blocker, Property::Barrier],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving] [When Attacking] [Once Per Turn]",
            "【進化時】【アタック時】[ターン1回]",
            "【進化時】【攻擊時】［每回合1次］",
            "【进化时】【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Digivolving] [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon. Then, for every 5 of this Digimon's digivolution cards, activate 1 of the effects below:・1 of your opponent's Digimon gets -13000 DP until their turn ends.・Trash your opponent's top security card. Then, ＜Recovery +1＞.",
            "【進化時】【アタック時】[ターン1回]相手のデジモン1体を消滅させる。その後、このデジモンの進化元5枚ごとに、以下の効果から1つを発揮する。・相手のターン終了まで、相手のデジモン1体をDP-13000。・相手のセキュリティを上から1枚破棄する。その後、≪リカバリー+1≫。",
            "【進化時】【攻擊時】［每回合1次］消滅對方1隻的數碼寶貝。之後，此數碼寶貝每有5張進化元卡，發揮以下其中1種効果。・在對方回合結束前，對方1隻數碼寶貝的DP值-13000。・從對方安全區最上面廢除1張卡片。之後，《復活+1》。",
            "【进化时】【攻击时】[每回合1次]消灭对方的1只数码宝贝。此后，此数码宝贝每持有5张进化源，发动以下的1个效果。\n・直到对方的回合结束为止，对方1只数码宝贝的DP-13000。\n・丢弃对方安防区最上方的1张卡牌。此后，《恢复+1》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolvingOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_then_per_five(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static FILL: CardDef = CardDef {
        number: "T-FILL37",
        name: "T-FILL37",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A BLACK Lv.6 [ME] — matches ONLY the SDC trait line (no colour-line ambiguity).
    static ME6: CardDef = CardDef {
        number: "T-ME6",
        name: "T-ME6",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ME],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL37",
        name: "T-SMALL37",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG14: CardDef = CardDef {
        number: "T-BIG37",
        name: "T-BIG37",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };

    // "[All Turns] when this Digimon would leave the battle area, delete iid 1" — the
    // ops-only self observer (`When::WouldLeaveSelf`), i.e. the Q7191 immediate-type reaction
    // that takes THIS card off the board mid-effect. iid 1 is the Omnimon in that test.
    static VANISH: CardDef = CardDef {
        number: "T-VANISH37",
        name: "T-VANISH37",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WouldLeaveSelf,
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

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FILL, &ME6, &SMALL, &BIG14])
    }

    // 10 digivolution cards after the digivolve → exactly 2 mode activations: one −13000 (the
    // 14000 survives at 1000 — Q6798: no mid-effect deletion) and one security-trash+Recovery.
    #[test]
    fn ten_digivolution_cards_grant_two_mode_activations() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        // 9 fillers under a Lv.6 [ME] top → after digivolving, 10 digivolution cards.
        let mut stack: Vec<&str> = vec!["T-FILL37"; 9];
        stack.push("T-ME6");
        g.players[0].battle.push(inst(1, &stack));
        g.players[0].hand = vec!["EX12-037".into()];
        g.players[0].deck = vec!["T-FILL37".into(); 3];
        g.players[1].battle = vec![inst(10, &["T-SMALL37"]), inst(11, &["T-BIG37"])];
        g.players[1].security = vec![
            SecCard::down("T-FILL37".into()),
            SecCard::down("T-FILL37".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // delete pick → mode 0 → debuff pick → mode 1 → done.
        let mut modes_offered = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(labels.len(), 2, "the two printed modes");
                    modes_offered += 1;
                    // First iteration: the −13000 mode; second: the security mode.
                    e.answer_choice(Answer::Number(if modes_offered == 1 { 0 } else { 1 }))
                }
                _ if label == Some(DELETE_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                _ if label == Some(DEBUFF_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(modes_offered, 2, "⌊10 / 5⌋ = exactly 2 activations (Q6797)");
        let c = e.committed();
        assert_eq!(c.memory, 5 - 5, "the [ME] SDC line costs 5");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the mandatory delete resolved"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            14000 - 13000,
            "−13000 until their turn ends; 1000 > 0 survives the rule check (Q6798)"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security trashed"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1＞ from the own deck"
        );
    }

    // The step-1 delete is BLOCKED (the target can't be deleted by effects), so the
    // target is still on the field when the −13000 mode resolves. The continuation reads the
    // real board: the survivor IS offered as a −13000 candidate (a candidate list that
    // excluded "the deleted one" by hand would drop it).
    #[test]
    fn blocked_delete_keeps_the_survivor_in_the_debuff_pool() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        let mut stack: Vec<&str> = vec!["T-FILL37"; 9];
        stack.push("T-ME6");
        g.players[0].battle.push(inst(1, &stack)); // 10 digivolution cards after the digivolve
        g.players[0].hand = vec!["EX12-037".into()];
        g.players[0].deck = vec!["T-FILL37".into(); 3];
        let mut immune = inst(10, &["T-SMALL37"]);
        immune.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle = vec![immune, inst(11, &["T-BIG37"])];
        g.players[1].security = vec![SecCard::down("T-FILL37".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut debuff_options = None;
        let mut modes_offered = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => {
                    modes_offered += 1;
                    e.answer_choice(Answer::Number(if modes_offered == 1 { 0 } else { 1 }))
                }
                _ if label == Some(DELETE_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label == Some(DEBUFF_PICK.text().clone()) =>
                {
                    debuff_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            debuff_options,
            Some(vec![10, 11]),
            "the blocked-delete survivor is a live −13000 candidate"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survived the step-1 delete"
        );
        assert_eq!(crate::effective_dp(c, &reg, 11), 14000 - 13000);
        assert_eq!(modes_offered, 2, "⌊10 / 5⌋ = 2 activations (Q6797)");
        assert!(
            c.players[1].security.is_empty(),
            "the second mode trashed their top security card"
        );
    }

    // 4 digivolution cards → ⌊4/5⌋ = 0 mode activations: just the mandatory delete.
    // Q7191 (2026-08-18): an immediate-type "when ... would leave" reaction on the deleted
    // victim removes THIS Digimon from the battle area during step 1. Its digivolution cards
    // can no longer be referenced, so the "for every 5" half is not processed at all — the
    // Q6797 activation snapshot (2 here) does NOT survive the host's departure.
    #[test]
    fn host_leaving_during_the_delete_cancels_the_per_five_half() {
        let reg = Registry::new(vec![&CARD, &FILL, &ME6, &SMALL, &BIG14, &VANISH]);
        let mut g = game();
        g.memory = 5;
        let mut stack: Vec<&str> = vec!["T-FILL37"; 9];
        stack.push("T-ME6");
        g.players[0].battle.push(inst(1, &stack)); // 10 digivolution cards after the digivolve
        g.players[0].hand = vec!["EX12-037".into()];
        g.players[0].deck = vec!["T-FILL37".into(); 3];
        g.players[1].battle = vec![inst(10, &["T-VANISH37"]), inst(11, &["T-BIG37"])];
        g.players[1].security = vec![SecCard::down("T-FILL37".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut modes_offered = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => {
                    modes_offered += 1;
                    e.answer_choice(Answer::Number(1))
                }
                _ if label == Some(DELETE_PICK.text().clone()) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            modes_offered, 0,
            "Q7191: the departed host can't be referenced"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the reaction really removed this Digimon"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no mode ran — the opponent's security is untouched"
        );
    }

    #[test]
    fn fewer_than_five_digivolution_cards_grant_no_modes() {
        let reg = registry();
        let mut g = game();
        g.memory = 5;
        let mut stack: Vec<&str> = vec!["T-FILL37"; 3];
        stack.push("T-ME6");
        g.players[0].battle.push(inst(1, &stack));
        g.players[0].hand = vec!["EX12-037".into()];
        g.players[0].deck = vec!["T-FILL37".into(); 2];
        g.players[1].battle = vec![inst(10, &["T-SMALL37"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 4 {
            guard += 1;
            let d = e.decision().expect("d");
            assert!(
                !matches!(d.kind, DecisionKind::ChooseMode { .. }),
                "no mode pick below 5 digivolution cards"
            );
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "only the delete resolved"
        );
    }
}
