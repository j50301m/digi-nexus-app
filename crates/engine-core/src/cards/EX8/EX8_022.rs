//! EX8-022 Frigimon（ユキダルモン） — Digimon / Blue·Yellow / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine /
//!   [Ice-Snow]/[LIBERATOR].
//! Digivolve: Blue/Yellow Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[Ice-Snow] trait: Cost 2.
//! [Effect]
//!   ＜Iceclad＞ (Other than against Security Digimon, compare the number of digivolution cards
//!     instead of DP in this Digimon's battles.)
//!   [On Play] [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's
//!     Digimon. Then, if your opponent has no Digimon with digivolution cards, gain 1 memory.
//! [Inherited]
//!   [When Attacking] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn.
//! [Security] (none)
//!
//! - digivolve: §4-24 printed Blue/Yellow Lv.3 = two single-colour OR lines; the special trait line
//!   "Lv.3 w/[Ice-Snow] trait: Cost 2" = a trait-scoped line, no colour gate (ST24-02 idiom).
//!
//! References: Q6042, §15-8-3-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_022::SEC_DEBUFF_PICK;
use crate::decision::prompt::catalog::ex8_022::TRASH_PICK;

/// `[On Play][When Digivolving]`: trash the bottom 2 dv cards of 1 opponent Digimon, then if the
/// opponent has no dv-card Digimon afterwards, gain 1 memory.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return gain_memory_if_opponent_has_no_dv(ctx);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: target,
            count: Declared::Fixed(2),
        }],
        |ctx, _applied| gain_memory_if_opponent_has_no_dv(ctx),
    ))
}

/// "Then, if your opponent has no Digimon with digivolution cards, gain 1 memory" — read on the
/// board as it stands when this step resolves (§15-8-3-7). Q6042 sibling: also met when the
/// opponent has no Digimon at all (vacuously true).
fn gain_memory_if_opponent_has_no_dv(ctx: &Ctx) -> RunResult {
    let opp_has_dv = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| digivolution_card_count(ctx.game, iid) >= 1);
    Ok(if opp_has_dv {
        Outcome::Nothing
    } else {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }])
    })
}

/// Inherited `[When Attacking]`: give 1 opponent Digimon ＜Security A. -1＞ until the end of their turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-022",
    name: "ユキダルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        // §4-24: the printed Blue/Yellow Lv.3 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Ice-Snow] trait: Cost 2 (no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["氷雪型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ICE_SNOW, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Iceclad],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn.",
                "【アタック時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。",
                "【攻擊時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。",
                "【攻击时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。",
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
                "[On Play] [When Digivolving] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, gain 1 memory.",
                "【登場時】【進化時】相手のデジモン1体の進化元を下から2枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、メモリー+1。",
                "【登場時】【進化時】從下面廢除對方1隻數碼寶貝的進化元卡2張。之後，若場上不存在對方持有進化元的數碼寶貝，記憶體+1。",
                "【登场时】【进化时】丢弃对方1只数码宝贝最下方的2张进化源。此后，若对方场上不存在持有进化源的数码宝贝，则内存值+1。",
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
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow Lv.3 [Ice-Snow] — satisfies ONLY the trait special line.
    static ICE3: CardDef = CardDef {
        number: "T-ICE3",
        name: "Icethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ICE_SNOW],
        ..CardDef::EMPTY
    };
    // A blue Lv.5 host so Frigimon's inherited box is live (buried under-card).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    // The [Ice-Snow] trait special line: a YELLOW Lv.3 [Ice-Snow] digivolves in for cost 2.
    #[test]
    fn digivolves_via_ice_snow_trait_line() {
        let reg = Registry::new(vec![&CARD, &ICE3]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &["T-ICE3"])];
        g.players[0].hand = vec!["EX8-022".into()];
        g.players[0].deck = vec!["T-ICE3".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before - 2 + 1,
            "the [Ice-Snow] line costs 2, then gains 1 with an empty opponent board"
        );
    }

    // [When Digivolving]: trash the bottom 2 dv cards of 1 opponent Digimon; here 3 → 1 remains,
    // so NO memory gain. Revert-proof for the count arg and the memory-gate: step 1 is the trash
    // alone; the continuation, run over the post-trash board, adds nothing.
    #[test]
    fn trashes_bottom_two_no_memory_when_dv_remain() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-022"]));
        // Opponent Digimon with 3 dv cards → after trashing 2, 1 remains.
        g.players[1]
            .battle
            .push(inst(2, &["T-U", "T-U", "T-U", "T-OPP"]));
        let answers = [Answer::Iids(vec![2])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-022".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_or_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected a two-step effect");
        };
        assert!(
            matches!(&(ops.as_slice()), [crate::OpData::TrashBottomDigivolution {
                    iid: expected_instance_0,
                    count: Declared::Fixed(2),
                    ..
                }] if expected_instance_0.eq(&ctx.game.test_reference(2))),
            "step 1 trashes the bottom 2 dv cards of the chosen Digimon, got {ops:?}"
        );
        // The post-trash board: 1 dv card left on the opponent's Digimon.
        let mut g2 = g.clone();
        *g2.players[1].battle[0].stack_mut() = vec!["T-U".into(), "T-OPP".into()];
        let ctx2 = Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("EX8-022".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            1,
        );
        assert!(
            matches!(
                then(
                    &ctx2,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no memory gain while the opponent still has a dv-card Digimon"
        );
    }

    // [When Digivolving]: the only opponent Digimon has exactly 2 dv cards → after the trash it has
    // 0 → opponent has no dv-card Digimon → gain 1 memory. Revert-proof for the memory clause: the
    // continuation reads the bared target on the post-trash board.
    #[test]
    fn gains_memory_when_opponent_left_with_no_dv() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-022"]));
        g.players[1].battle.push(inst(2, &["T-U", "T-U", "T-OPP"])); // 2 dv → 0 after trash
        let answers = [Answer::Iids(vec![2])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX8-022".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_or_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected a two-step effect");
        };
        assert!(
            matches!(&(ops.as_slice()), [crate::OpData::TrashBottomDigivolution {
                    iid: expected_instance_0,
                    count: Declared::Fixed(2),
                    ..
                }] if expected_instance_0.eq(&ctx.game.test_reference(2))),
            "step 1 is the trash alone, got {ops:?}"
        );
        // The post-trash board: the opponent's Digimon is bare.
        let mut g2 = g.clone();
        *g2.players[1].battle[0].stack_mut() = vec!["T-OPP".into()];
        let ctx2 = Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("EX8-022".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            1,
        );
        match then(
            &ctx2,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause")
        {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::GainMemory {
                        player: 0,
                        delta: 1
                    }
                )),
                "gains 1 memory (opponent left with no dv-card Digimon), got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Box coverage: effect[1] `[When Digivolving]` driven through `Engine` — the siblings
    // build a `Ctx` by hand, and the one real digivolve test has no opponent Digimon, so the box
    // never produced anything inside a run.
    #[test]
    fn when_digivolving_through_engine_trashes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ICE3, &OPP, &UNDER]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &["T-ICE3"])];
        g.players[0].hand = vec!["EX8-022".into()];
        g.players[0].deck = vec!["T-ICE3".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(2, &["T-U", "T-U", "T-OPP"])); // 2 dv cards → 0 after the trash
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(0),     // the cheaper [Ice-Snow] trait line (cost 2)
                Answer::Iids(vec![2]), // the opponent Digimon to strip
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack()),
            Some(vec!["T-OPP".to_string()]),
            "the bottom 2 digivolution cards were trashed"
        );
        assert_eq!(
            c.memory,
            5 - 2 + 1,
            "line cost 2 paid, then +1 memory (the opponent has no dv-card Digimon left)"
        );
    }

    // Box coverage: effect[0] `[On Play]` — the same body on the play trigger.
    #[test]
    fn on_play_through_engine_trashes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.memory = 8; // play cost 5 → 3 left before the +1
        g.players[0].hand = vec!["EX8-022".into()];
        g.players[1].battle.push(inst(2, &["T-U", "T-U", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack()),
            Some(vec!["T-OPP".to_string()]),
            "the bottom 2 digivolution cards were trashed"
        );
        assert_eq!(c.memory, 8 - 5 + 1, "play cost 5 paid, then +1 memory");
    }

    // The trash is BLOCKED (the target's stacked cards can't be trashed by the opponent's
    // effects — BT21-060 / Q4563), so the opponent still has a dv-card Digimon when the "then"
    // clause resolves. The continuation reads the real board: NO memory is gained.
    #[test]
    fn blocked_trash_gains_no_memory() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.memory = 8; // play cost 5 → 3 left
        g.players[0].hand = vec!["EX8-022".into()];
        let mut shielded = inst(2, &["T-U", "T-U", "T-OPP"]); // exactly 2 dv cards
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(3),
            "the trash was blocked — both digivolution cards are still there"
        );
        assert_eq!(
            c.memory,
            8 - 5,
            "no +1 memory: the opponent still has a dv-card Digimon"
        );
    }

    // Inherited [When Attacking]: 1 opponent Digimon gains ＜Security A. -1＞ until their turn ends.
    #[test]
    fn inherited_grants_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &FILL]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["EX8-022", "T-HOST"])]; // Frigimon buried → inherited live
        g.players[1].battle = vec![inst(10, &["T-OPP"])];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 10, Property::SecurityAttack(-1)),
            "the chosen opponent Digimon has ＜Security A. -1＞"
        );
    }
}
