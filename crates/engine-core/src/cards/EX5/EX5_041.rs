//! EX5-041 Ebonwumon ACE（シェンウーモンACE） — Digimon / Green·Purple / Lv.6 / DP 12000 / play 7 / Mega / Vaccine /
//!   [Holy Beast]·[Four Sovereigns].
//! Digivolve: Green·Purple Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5
//!   w/[Deva] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] For each of your Digimon with the [Deva] or [Four Sovereigns] trait,
//!     suspend 1 of your opponent's Digimon. Then, during your opponent's next unsuspend phase, all
//!     of their Digimon can't unsuspend.
//!   [On Deletion] Delete 1 of your opponent's suspended Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the battle area or under a card to
//!   another area, lose 4 memory.)
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_041::DELETE_SUSPENDED_PICK;
use crate::decision::prompt::catalog::ex5_041::SUSPEND_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX5-041");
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

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon per your [Deva]/[Four Sovereigns]
/// Digimon, then lock the opponent's board from unsuspending during their next unsuspend phase.
fn suspend_per_trait_then_lock(ctx: &Ctx) -> RunResult {
    // N = the controller's Digimon whose top has [Deva] or [Four Sovereigns] (Ebonwumon counts).
    let n = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                crate::card_query::catalog::ex5_041::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::ex5_041::TRAIT_EXACT_2.matches(&d)
            })
        })
        .count();
    let mut ops: Vec<Op> = Vec::new();
    // §15-10-2-1 counts chosen cards, including already-suspended ones.
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    let want = n.min(cands.len());
    if want > 0 {
        let w = u8::try_from(want).unwrap_or(u8::MAX);
        let batch_targets = ctx.pick_from_iids_prompt(cands, w, w, &SUSPEND_PICK)?;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    // "Then, during your opponent's next unsuspend phase, all of their Digimon can't unsuspend."
    ops.push(Op::SetNextUnsuspendPhaseLock {
        player: 1 - ctx.controller,
        digimon_only: true,
        max_dp: None,
    });
    Ok(Outcome::Sequence(ops))
}

/// `[On Deletion]`: delete 1 of the opponent's suspended Digimon.
fn on_deletion_delete_suspended(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &DELETE_SUSPENDED_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-041",
    name: "シェンウーモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Green·Purple Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Green],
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
        // [Special Digivolution Condition] Lv.5 w/[Deva] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["デーヴァ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
    also_named: &["シェンウーモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's suspended Digimon.",
                "【消滅時】レスト状態の相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻休息狀態的數碼寶貝。《數據溢位《-4》》（若從戰鬥區或卡片下面被送到其他的區域時，記憶體-4）",
                "【消灭时】消灭对方1只休息状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] For each of your Digimon with the [Deva] or [Four Sovereigns] trait, suspend 1 of your opponent’s Digimon. Then, during your opponent's next unsuspend phase, all of their Digimon can't unsuspend.",
                "【登場時】【進化時】特徴に「デーヴァ」/「四聖獣」を持つ自分のデジモン1体ごとに、相手のデジモン1体をレストさせる。その後、次の相手のアクティブフェイズでは、相手のデジモン全てはアクティブにならない。",
                "【登場時】【進化時】我方每有1隻擁有「十二神將」/「四聖獸」特徵的數碼寶貝，使對方1隻數碼寶貝休息。之後，在對方下一個活動階段，對方數碼寶貝全體無法為活動狀態。",
                "【登场时】【进化时】我方场上每存在1只拥有“十二神将”/“四圣兽”特征的数码宝贝，将对方的1只数码宝贝转换为休息状态。此后，在下个对方的激活阶段中，对方的所有数码宝贝无法转换为活跃状态。",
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
                run: |ctx| suspend_per_trait_then_lock(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_per_trait_then_lock(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_delete_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A friendly [Deva] Digimon (adds to the suspend count N alongside Ebonwumon itself).
    static DEVA: CardDef = CardDef {
        number: "T-DEVA",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that deletes iid 1 (Ebonwumon) to drive its [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // A trait-less Green Lv.5 body: it matches ONLY the printed Green Lv.5 line and adds nothing
    // to the [Deva]/[Four Sovereigns] count.
    static PLAIN5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Blast digivolution may select the already-suspended attacker (§1-3-3).
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // memory on the turn player's side (§6-1-4)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // the Green Lv.5 blast source
        g.players[0].hand = vec!["EX5-041".into()];
        g.players[0].security = vec![SecCard::down("T-FOE".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-FOE"], false)); // the attacker
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX5-041"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // effect[2] [When Digivolving]: the same per-trait suspend + unsuspend lock off a real Green
    // Lv.5 digivolution (N = 1: Ebonwumon's own [Four Sovereigns]).
    #[test]
    fn when_digivolving_suspends_per_trait_and_locks_unsuspend() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // the digivolve source
        g.players[0].hand = vec!["EX5-041".into()];
        g.players[0].deck = vec!["T-G5".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.suspended),
            Some(true),
            "the single [Four Sovereigns] body suspended 1 opponent Digimon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            6 - 4,
            "the Green Lv.5 line cost 4"
        );
    }

    // Two trait-bearing allies require two targets from all three legal opponents.
    #[test]
    fn on_play_suspends_per_trait_and_locks_unsuspend() {
        let reg = Registry::new(vec![&CARD, &DEVA, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-041".into()];
        g.players[0].deck = vec!["T-DEVA".into(); 3];
        g.players[0].battle.push(inst(2, &["T-DEVA"], false)); // friendly [Deva] → N includes it
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // unsuspended → targetable
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // unsuspended → targetable
        g.players[1].battle.push(inst(12, &["T-FOE"], true)); // already suspended, still eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10, 11, 12]);
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "iid 10 suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "iid 11 suspended"
        );
        assert!(!crate::state::restriction_active(
            c,
            &reg,
            10,
            Restriction::Unsuspend
        ));
        let mut c2 = c.clone();
        c2.players[1].battle.push(inst(30, &["T-FOE"], true));
        c2.turn = 1;
        c2.turn_count += 1;
        c2.phase = Phase::Unsuspend;
        for iid in [10, 11, 12, 30] {
            assert!(
                crate::state::restriction_active(&c2, &reg, iid, Restriction::Unsuspend),
                "every opponent Digimon, including the later arrival, skips the phase"
            );
        }
    }

    // [On Deletion]: deleting Ebonwumon deletes 1 of the opponent's SUSPENDED Digimon (the
    // unsuspended one is not a target).
    #[test]
    fn on_deletion_deletes_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-041"], false));
        g.players[0].battle.push(inst(9, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended → targetable
        g.players[1].battle.push(inst(11, &["T-FOE"], false)); // unsuspended → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = *options.first().expect("has an option");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unsuspended opponent stays"
        );
    }

    #[test]
    fn player_phase_lock_allows_cyclonic_kick_after_phase() {
        let registry = crate::card_registry();
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(10, 100);
            for player in &mut game.players {
                player.deck = vec!["ST1-03".into(); 12];
            }
            game.players[0].hand.push("EX5-041".into());
            game.players[1]
                .battle
                .push(Instance::new(10, vec!["BT3-054".into()]));
            game.players[1]
                .battle
                .push(Instance::new(11, vec!["ST1-12".into()]).with_suspended(true));
            game.players[1].hand.push("BT4-108".into());
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            crate::cards::common::act_scripted(
                &mut engine,
                Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                },
                &[Answer::Iids(vec![10])],
            );
            assert_eq!(engine.act(Action::Pass), StepResult::Idle);
            assert_eq!(
                (engine.game().turn, engine.game().phase),
                (1 - seat, Phase::Main)
            );
            assert!(
                engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "Digimon skips the phase"
            );
            assert!(
                !engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 11)
                    .unwrap()
                    .suspended,
                "Tamer is outside the printed restriction"
            );
            crate::cards::common::act_scripted(
                &mut engine,
                Action::UseOption {
                    player: 1 - seat,
                    hand_idx: 0,
                },
                &[Answer::Iids(vec![10]), Answer::Iids(vec![100])],
            );
            assert!(
                !engine.game().players[1 - seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "Cyclonic Kick can unsuspend after the named phase"
            );
        }
    }

    #[test]
    fn resting_selection_does_not_force_suspending_an_active_alternative() {
        use crate::card_deadline_test_support::{act, answer, mixed_suspension_game};
        let registry = crate::card_registry();
        for owner in 0..2 {
            let mut game = mixed_suspension_game(owner);
            game.players[1 - owner].battle[1] =
                crate::card_deadline_test_support::instance(11, &["ST1-03"]);
            game.players[owner].hand = vec![CARD.number.into()];
            game.players[owner]
                .battle
                .push(crate::card_deadline_test_support::instance(1, &["EX5-009"]));
            game.players[1 - owner].battle.push(
                crate::card_deadline_test_support::instance(12, &["ST5-02"]).with_suspended(true),
            );
            let mut engine = Engine::new(game, &registry);
            let mut result = act(
                &mut engine,
                &registry,
                Action::PlayFromHand {
                    player: owner,
                    idx: 0,
                },
            );
            assert_eq!(result, StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref(),
                Some(&*SUSPEND_PICK)
            );
            result = answer(&mut engine, &registry, Answer::Iids(vec![10, 12]));

            assert_eq!(
                result,
                StepResult::Idle,
                "unexpected remaining decision: {:?}",
                engine.decision()
            );
            let active = engine.committed().players[1 - owner]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap();
            assert!(
                !active.suspended,
                "a legal resting target must not force a different active target"
            );
            assert!(
                engine.events().iter().all(|event| !matches!(
                    event,
                    crate::ClientEvent::SuspendChanged {
                        suspended: true,
                        ..
                    }
                )),
                "choosing an already-resting target creates no new suspension"
            );
            assert_eq!(act(&mut engine, &registry, Action::Pass), StepResult::Idle);
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "the independent next-phase restriction survives a suspension no-op"
            );
        }
    }
}
