//! BT11-097 Crimson Flare（クリムゾンフレア） — option / red / Lv.— / DP — / play 5 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP8000以下の相手のデジモン1体を消滅させる。その後、赤の自分のテイマーがいるとき、特徴に「ワクチン種」を持つ赤の自分のデジモン1体の【消滅時】効果1つを発揮させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_097::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_097::ON_DELETION_TARGET;

/// Whether `player` has a red Tamer in play (a battle-area top that is a red Tamer).
fn has_red_tamer<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player).any(|i| {
        top_card_def(game, registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    })
}

/// The live red Vaccine host must hold an invocable OnDeletion box, including inherited
/// and granted boxes. Existence is distinct from predicting the invoked body's result.
fn red_vaccine_with_on_deletion(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, &iid).is_some_and(|d| {
        d.is_digimon()
            && d.has_color(Color::Red)
            && crate::card_query::catalog::bt11_097::TRAIT_EXACT_1.matches(&d)
            && ctx.has_invocable_held_effect(&iid, When::OnDeletion)
    })
}

fn main_or_security(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 of your opponent's Digimon with 8000 DP or less" (mandatory when a target exists).
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid: t });
    }
    if ops.is_empty() {
        invoke_after_delete(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            invoke_after_delete(ctx)
        }))
    }
}

fn invoke_after_delete(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, if you have a red Tamer in play, activate 1 of the [On Deletion] effects of 1 of your red
    // [Vaccine] Digimon." Read the red-Tamer condition and candidates after the delete attempt.
    if has_red_tamer(ctx.game, ctx.registry, ctx.controller) {
        // `Filter` can't express "attribute OR trait", so [Vaccine] is checked per-candidate below.
        let cands = ctx.all_digimons(Filter::your_digimon().color(Color::Red));
        let cands: Vec<Iid> = cands
            .into_iter()
            .filter(|iid| red_vaccine_with_on_deletion(ctx, iid.clone()))
            .collect();
        if let Some(target) = cands.first().cloned() {
            // "1 of your red [Vaccine] Digimon" — pick which one (a single auto-resolves). This is a
            // mandatory "activate" (no "may"); a present candidate set forces a pick.
            let chosen = if cands.len() == 1 {
                target
            } else {
                ctx.pick_from_iids_prompt(cands, 1, 1, &ON_DELETION_TARGET)?
                    .first()
                    .cloned()
                    .unwrap_or(target)
            };
            ops.push(Op::ActivateEffectBox {
                invocation: EffectInvocation {
                    as_this_effect: None,

                    all_boxes: false,
                    under_card: None,
                    optional: false,
                },
                target_iid: chosen,
                when: When::OnDeletion,
                include_under: false,
                only_bottom: false,
                only_top_under: false,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-097",
    name: "クリムゾンフレア",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(5),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's Digimon with 8000 DP or less. Then, if you have a red Tamer in play, activate 1 of the [On Deletion] effects of 1 of your red Digimon with [Vaccine] in its traits.",
                "【メイン】DP8000以下の相手のデジモン1体を消滅させる。その後、赤の自分のテイマーがいるとき、特徴に「ワクチン種」を持つ赤の自分のデジモン1体の【消滅時】効果1つを発揮させる。",
                "【主要】消滅對方1隻DP值8000以下的數碼寶貝。之後，場上存在我方紅色馴獸師時，發揮我方1隻擁有「疫苗種」特徵的紅色數碼寶貝1項【消滅時】的效果。",
                "【主要】消灭对方1只DP不高于8000的数码宝贝。此后，当我方的场上存在红色驯兽师时，发动我方1只拥有“疫苗种”特征的红色数码宝贝的1个【消灭时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_or_security(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_or_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red [Vaccine] Digimon whose [On Deletion] DRAWS 1 (the invoke canary).
    fn on_deletion_draw1(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }
    static VACCINE: CardDef = CardDef {
        number: "T-VAC",
        name: "Vaccmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // the attribute cell — §2-3-2 makes it a trait, as on every real card.
        attribute: Attribute::Vaccine,
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_draw1(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: delete the foe (7000 ≤ 8000), then with a red Tamer in play invoke the red [Vaccine]
    // Digimon's [On Deletion] → it draws 1.
    #[test]
    fn deletes_then_invokes_on_deletion_with_red_tamer() {
        let reg = Registry::new(vec![&CARD, &VACCINE, &RED_TAMER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-VAC"]));
        g.players[0].battle.push(inst(2, &["T-RTMR"]));
        g.players[0].hand = vec!["BT11-097".into()];
        g.players[0].deck = vec!["T-FOE".into(); 5];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted"
        );
        assert_eq!(
            deck_before - c.players[0].deck.len(),
            1,
            "the invoked [On Deletion] drew 1"
        );
    }

    // Without a red Tamer in play, the [On Deletion] invoke does NOT fire (delete still happens).
    #[test]
    fn no_red_tamer_skips_invoke() {
        let reg = Registry::new(vec![&CARD, &VACCINE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-VAC"]));
        g.players[0].hand = vec!["BT11-097".into()];
        g.players[0].deck = vec!["T-FOE".into(); 5];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was deleted"
        );
        assert_eq!(
            deck_before - c.players[0].deck.len(),
            0,
            "no red Tamer → [On Deletion] not invoked"
        );
    }

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A BLUE [Vaccine] Digimon with the same [On Deletion] canary — red only when an effect says so.
    static BLUE_VACCINE: CardDef = CardDef {
        number: "T-BVAC",
        name: "Bluevaccmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        attribute: Attribute::Vaccine,
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_draw1(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn run_invoke(reg: &Registry, vaccine: Instance, tamer: Instance) -> usize {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(vaccine);
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT11-097".into()];
        g.players[0].deck = vec!["T-FOE".into(); 5];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        deck_before - e.committed().players[0].deck.len()
    }

    // Regression: "a red Tamer in play" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the invoke fires.
    #[test]
    fn a_tamer_that_is_red_only_by_effect_opens_the_invoke() {
        let reg = Registry::new(vec![&CARD, &VACCINE, &BLUE_TAMER, &FOE]);
        let mut tamer = inst(2, &["T-BTMR"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        assert_eq!(
            run_invoke(&reg, inst(1, &["T-VAC"]), tamer),
            1,
            "the Tamer is red NOW ⇒ the [On Deletion] was invoked (drew 1)"
        );
    }

    // Regression: "your red Digimon with [Vaccine]" is the Digimon's CURRENT colour. A
    // printed-blue [Vaccine] Digimon an effect made red IS a candidate — its box is invoked.
    #[test]
    fn a_vaccine_digimon_that_is_red_only_by_effect_is_an_invoke_candidate() {
        let reg = Registry::new(vec![&CARD, &BLUE_VACCINE, &RED_TAMER, &FOE]);
        let mut vac = inst(1, &["T-BVAC"]); // printed BLUE
        vac.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        assert_eq!(
            run_invoke(&reg, vac, inst(2, &["T-RTMR"])),
            1,
            "the [Vaccine] Digimon is red NOW ⇒ its [On Deletion] was invoked (drew 1)"
        );
    }

    #[test]
    fn inherited_on_deletion_is_held_but_an_under_cards_printed_top_box_is_not() {
        static HOST: CardDef = CardDef {
            number: "T-464-RED-HOST",
            name: "Red host",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            attribute: Attribute::Vaccine,
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        static UNDER: CardDef = CardDef {
            number: "T-464-INHERITED-DELETE",
            card_type: CardType::Digimon,
            effects: &[Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| on_deletion_draw1(ctx),
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER, &VACCINE, &RED_TAMER, &FOE]);
        for (under, expected) in [(UNDER.number, 1), (VACCINE.number, 0)] {
            assert_eq!(
                run_invoke(
                    &reg,
                    inst(1, &[under, HOST.number]),
                    inst(2, &[RED_TAMER.number])
                ),
                expected
            );
        }
    }

    // [Security]: checking this card activates the [Main] body — deletes the attacker (≤8000 DP).
    #[test]
    fn security_activates_main_effect_deletes_attacker() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-FOE"])); // the attacker (DP 7000 <= 8000)
        g.players[1].security = vec!["BT11-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker (checker) was deleted by the [Security] activation of [Main]"
        );
    }
}
