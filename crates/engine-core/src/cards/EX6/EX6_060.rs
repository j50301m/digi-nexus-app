//! EX6-060 Belphemon: Rage Mode（ベルフェモン：レイジモード） — Digimon / Purple·Green / Lv.6 / DP 13000 / play cost 13 / Mega /
//!   Virus / [Demon Lord] · [Seven Great Demon Lords].
//! Digivolve: Purple·Green Lv.5: Cost 5.
//! [Special Digivolution Condition] [Digivolve] [Belphemon: Sleep Mode]: Cost 1.
//! [Effect]
//!   [On Play] [When Digivolving] You may trash up to 3 cards in your hand. For each one, suspend 1
//!     of your opponent's level 5 or lower Digimon. Then, delete all of their lowest play cost
//!     suspended Digimon.
//!   [All Turns] When this Digimon would leave the battle area other than by battle, place 1
//!     [Seven Great Demon Lords] trait card from your trash as the bottom digivolution card of your
//!     [Gate of Deadly Sins] in the breeding area.
//! [Inherited] (none) / [Security] (none)
//!
//! Q&A:
//!   Q3801/Q3802 — "would leave other than by battle" = trash (not by battle) / hand-deck / security
//!     / breeding / placed under a card; the LEAVING Digimon itself is NOT a candidate for the Gate.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_060::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex6_060::TRASH_HAND;

/// `[On Play] [When Digivolving]`: trash up to 3 hand cards, suspend 1 opp Lv.≤5 Digimon per trashed
/// card, then delete all lowest-cost suspended opponent Digimon.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let hand_len = ctx.game.own_hand().len();
    let cap = 3.min(hand_len) as u8;
    let trashed: Vec<usize> = if cap == 0 {
        Vec::new()
    } else {
        ctx.pick_cards_prompt(p, CardZone::Hand, 0, cap, &TRASH_HAND)?
    };
    if trashed.is_empty() {
        return suspend_then_delete(ctx, 0);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: trashed,
        }],
        |ctx, applied| suspend_then_delete(ctx, applied.count(0)),
    ))
}

fn suspend_then_delete(ctx: &Ctx, trashed: usize) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_level(5).suspended(false));
    let count = trashed.min(cands.len()).min(u8::MAX as usize) as u8;
    if count == 0 {
        return delete_lowest_suspended(ctx);
    }
    let targets = ctx.pick_from_iids_prompt(cands, count, count, &SUSPEND_PICK)?;
    Ok(Outcome::then_sequence(
        Simultaneous::Suspend { targets }.into_ops(),
        |ctx, _| delete_lowest_suspended(ctx),
    ))
}

fn delete_lowest_suspended(ctx: &Ctx) -> RunResult {
    let suspended = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    let min_cost = CardNumber::lowest(
        suspended
            .iter()
            .map(|iid| ctx.game.effective_play_cost(ctx.registry, iid)),
    );
    if min_cost.exists() {
        return Ok(ops_or_nothing(
            Simultaneous::Delete {
                targets: suspended
                    .into_iter()
                    .filter(|iid| ctx.game.effective_play_cost(ctx.registry, iid) == min_cost)
                    .collect(),
            }
            .into_ops(),
        ));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-060",
    name: "ベルフェモン：レイジモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // "Purple·Green Lv.5: Cost 5" — §4-24 OR → two single-colour lines (ST10-04 convention).
        DigivolveReq {
            colors: &[Color::Purple],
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
        // [Special Digivolution Condition] [Digivolve] [Belphemon: Sleep Mode]: Cost 1 — a §2-3-1-2
        // bare-bracket name condition (exact name, alias-aware), colour/level-agnostic.
        DigivolveReq {
            name_exact: Some("ベルフェモン：スリープモード"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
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
                "[On Play] [When Digivolving] You may trash up to 3 cards in your hand. For each one, suspend 1 of your opponent's level 5 or lower Digimon. Then, delete all of their lowest play cost suspended Digimon.",
                "【登場時】【進化時】自分の手札を3枚まで破棄できる。この効果で破棄した1枚ごとに、Lv.5以下の相手のデジモン1体をレストさせる。その後、最も登場コストの低いレスト状態の相手のデジモン全てを消滅させる。",
                "【登場時】【進化時】可以廢除我方手牌至多3張。以此效果每廢除1張卡片，使對方1隻Lv.5以下的數碼寶貝休息。之後，消滅對方全數登場消耗值最低休息狀態的數碼寶貝。",
                "【登场时】【进化时】可以丢弃我方的最多3张手牌。通过此效果每丢弃1张卡牌，将对方1只等级不高于Lv.5的数码宝贝转换为休息状态。此后，消灭对方所有登场费用最低且处于休息状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by battle, place 1 [Seven Great Demon Lords] trait card from your trash as the bottom digivolution card of your [Gate of Deadly Sins] in the breeding area.",
                "【お互いのターン】このデジモンがバトル以外でバトルエリアを離れるとき、自分のトラッシュから、特徴に「七大魔王」を持つカード1枚を育成エリアの自分の「大罪の門」の進化元の下に置く。",
                "【雙方回合】此數碼寶貝因對戰以外的原因離開戰鬥區時，從我方廢卡區中，將1張擁有「七大魔王」特徵的卡片放置在我方育成區「大罪之門」的進化元下面。",
                "【双方的回合】当此数码宝贝因战斗以外的方式将要离开战斗区时，从我方的废弃区中，将1张拥有“七大魔王”特征的卡牌置于我方养成区中“大罪之门”的进化源最下方。",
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
        // [All Turns] would-leave-self (not by battle): place 1 [Seven Great Demon Lords] card from
        // the trash under the controller's [Gate of Deadly Sins] in breeding. Shared Demon-Lord box.
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    demon_lord_leave_to_gate(
                        ctx,
                        &crate::card_query::catalog::ex6_060::NAME_EXACT_1,
                        &crate::card_query::catalog::ex6_060::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 purple source to digivolve Belphemon: Rage Mode from (fires [When Digivolving]).
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static SLEEP: CardDef = CardDef {
        number: "T-SLEEP",
        name: "ベルフェモン：スリープモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HC",
        name: "Handcard",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Opponent Lv.≤5 Digimon with differing play costs, to check the lowest-cost mass delete.
    static OPP_C3: CardDef = CardDef {
        number: "T-OC3",
        name: "OppC3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_C5: CardDef = CardDef {
        number: "T-OC5",
        name: "OppC5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A high-level opponent Digimon (Lv.6): never a suspend target (Lv.>5), so never deleted here.
    static OPP_L6: CardDef = CardDef {
        number: "T-OL6",
        name: "OppL6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &SRC5, &SLEEP, &HANDCARD, &OPP_C3, &OPP_C5, &OPP_L6,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // A [Seven Great Demon Lords] card in the trash + the breeding [Gate of Deadly Sins] host + a
    // [Main] deleter — the would-leave box's board.
    static SGDL_TRASH: CardDef = CardDef {
        number: "T-SGDL",
        name: "Demonlordmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    static GATE_EGG: CardDef = CardDef {
        number: "T-GATE",
        name: "大罪の門",
        card_type: CardType::DigiEgg,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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

    // [On Play] (effect index 0): the same trash-then-suspend-then-delete body off a from-hand play.
    #[test]
    fn on_play_suspends_then_deletes_lowest_cost() {
        let reg = reg();
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["EX6-060".into(), "T-HC".into()];
        g.players[1].battle = vec![
            inst(2, &["T-OC3"]), // cost 3, Lv.4
            inst(3, &["T-OC5"]), // cost 5, Lv.5
            inst(4, &["T-OL6"]), // Lv.6 — never a suspend target
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // trash the lone remaining hand card
                Answer::Iids(vec![2]),    // suspend the cost-3 opponent
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the suspended cost-3 (lowest) opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the un-suspended cost-5 opponent survived"
        );
        assert_eq!(c.memory, 10 - 13, "the printed play cost was paid");
    }

    // [All Turns] would-leave (effect index 2) END-TO-END: an effect deletion (not a battle) places
    // an SGDL from the trash under the [Gate of Deadly Sins] in the breeding area.
    #[test]
    fn effect_deletion_places_sgdl_under_the_gate() {
        let reg = Registry::new(vec![&CARD, &SGDL_TRASH, &GATE_EGG, &DELETER]);
        let mut g = base();
        g.players[0].battle = vec![inst(1, &["EX6-060"]), inst(9, &["T-DEL"])];
        g.players[0].breeding.push(inst(2, &["T-GATE"]));
        g.players[0].trash = vec!["T-SGDL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 9 },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Belphemon: Rage Mode left the battle area"
        );
        assert_eq!(
            c.players[0]
                .breeding
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-SGDL".to_string(), "T-GATE".to_string()]),
            "the trash SGDL became the Gate's BOTTOM digivolution card"
        );
    }

    // Trash 2 hand cards → suspend 2 opponent Lv.≤5 Digimon (the cost-3 and cost-5) → then delete
    // the LOWEST-cost suspended (cost-3 only). The cost-5 stays suspended but alive; the Lv.6 is
    // untouched (never a suspend target).
    #[test]
    fn suspend_then_delete_lowest_cost() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-060".into(), "T-HC".into(), "T-HC".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[1].battle = vec![
            inst(2, &["T-OC3"]), // cost 3, Lv.4
            inst(3, &["T-OC5"]), // cost 5, Lv.5
            inst(4, &["T-OL6"]), // cost 12, Lv.6 (never a suspend target)
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&TRASH_HAND) => {
                    // Trash the two T-HC copies (hand indices 1 and 2; EX6-060 was at 0, now played).
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&SUSPEND_PICK) =>
                {
                    assert_eq!(options, vec![2, 3]);
                    e.answer_choice(Answer::Iids(vec![2, 3]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the cost-3 (lowest) suspended Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the cost-5 suspended Digimon survived (not the lowest)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 4),
            "the Lv.6 Digimon was never suspended nor deleted"
        );
    }

    // Trashing 0 cards → no suspend, and (with no pre-suspended opponent Digimon) no delete.
    #[test]
    fn trash_zero_is_clean_noop() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-060".into(), "T-HC".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        g.players[1].battle = vec![inst(2, &["T-OC3"])]; // unsuspended → not a delete candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&TRASH_HAND) => {
                    e.answer_choice(Answer::Indices(vec![])) // trash nothing
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "no trash → no suspend → the unsuspended opponent Digimon is untouched"
        );
    }

    #[test]
    fn trash_zero_still_deletes_a_preexisting_lowest_suspended_digimon() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-060".into(), "T-HC".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        let mut suspended = inst(2, &["T-OC3"]);
        suspended.suspended = true;
        g.players[1].battle = vec![suspended];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![])],
        );
        assert!(e.committed().players[1].battle.is_empty());
    }

    // A PRE-suspended opponent Digimon (not suspended by this effect) is still in the "lowest cost
    // suspended" delete pool. Trash 1 → suspend the cost-5; the pre-suspended cost-3 is the lowest,
    // so IT is deleted (the cost-5 survives).
    #[test]
    fn preexisting_suspended_in_delete_pool() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX6-060".into(), "T-HC".into()];
        g.players[0].battle = vec![inst(1, &["T-SRC5"])];
        let mut c3 = inst(2, &["T-OC3"]); // cost 3, pre-suspended
        c3.suspended = true;
        g.players[1].battle = vec![c3, inst(3, &["T-OC5"])]; // cost 5, unsuspended → will suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&TRASH_HAND) => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&SUSPEND_PICK) =>
                {
                    // Only the unsuspended cost-5 (iid 3) is a suspend candidate.
                    assert_eq!(options, vec![3], "only the unsuspended Lv.≤5 is offered");
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the pre-suspended cost-3 (lowest) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the freshly-suspended cost-5 survived"
        );
    }

    #[test]
    fn blocked_low_cost_suspend_uses_the_actual_suspended_pool() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM060",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::OpponentAllEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &HANDCARD, &OPP_C5, &IMMUNE]);
        let mut g = base();
        g.players[0].hand = vec!["EX6-060".into(), "T-HC".into()];
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[1].battle.push(inst(2, &["T-IMM060"]));
        let mut suspended = inst(3, &["T-OC5"]);
        suspended.suspended = true;
        g.players[1].battle.push(suspended);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0]), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 2));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 3));
    }

    #[test]
    fn has_special_digivolve_and_demon_lord_leave_box() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ベルフェモン：スリープモード") && r.cost == 1),
            "special digivolve from [Belphemon: Sleep Mode] cost 1"
        );
        assert!(CARD.effects.iter().any(|e| e.when == When::WouldLeaveSelf));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"七大魔王")
        );
    }
}
