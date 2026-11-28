//! EX11-067 Dokuson Aruba（或馬 読尊） — Tamer / Purple + Yellow / play cost 5 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [On Play] 1 of your Digimon with [Lucemon] in its text on the field may digivolve into a Digimon
//!     card with [Lucemon] in its name in the hand or trash without paying the cost.
//!   [Your Turn] When any of your Digimon digivolve into a Digimon card with [Lucemon] in its name, by
//!     suspending this Tamer, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5933 — "a Digimon on the field may digivolve" reaches the BREEDING area too ("field" = breeding
//!     ∪ battle).
//!   Q5934 — using [On Play] to digivolve a BREEDING-area Digimon does NOT fire that Digimon's
//!     [When Digivolving] (§3-4-7).
//!   Q5935 — using [On Play] to digivolve a BATTLE-area Digimon DOES fire the [Your Turn] box.
//!   Q5936 — using [On Play] to digivolve a BREEDING-area Digimon does NOT fire the [Your Turn] box.
//!   Q5937 — "[X] in its text" spans name / traits / effects / inherited / (Rule) / digivolve / DNA /
//!     DigiXros / burst / App-Fusion / Link / Assembly.

use crate::card_query::catalog::ex11_067 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_067::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_067::SOURCE_PICK;
use crate::decision::prompt::catalog::ex11_067::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex11_067::TARGET_PICK;

fn lucemon_in_text(d: &impl CardFacts) -> bool {
    crate::card_query::catalog::ex11_067::TEXT_LUCEMON.matches(d)
}

/// A Digimon card with [Lucemon] in its NAME.
fn lucemon_named_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && matches_lucemon_named_digimon(d)
}

fn field_lucemon_named_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && matches_lucemon_named_digimon(d)
}

fn matches_lucemon_named_digimon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

/// A hand or trash target card, with the zone it came from.
enum TargetSrc {
    /// `Op::BlastDigivolve` locates the hand card by its id, so the index is not carried.
    Hand(usize),
    Trash(usize),
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Turn]
    }
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[On Play]`: 1 of your [Lucemon]-text field Digimon (battle OR breeding) may digivolve into a
/// [Lucemon]-name card in the hand or trash without paying the cost.
fn on_play(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Sources: your field Digimon (battle ∪ breeding, Q5933) whose top has [Lucemon] in its text. A
    // breeding Digimon is a legal ＜Blast＞/from-trash digivolve target (both resolve via
    // `find_field_instance`), so enumerate both areas directly (no battle-only `Filter`).
    let sources: Vec<Iid> = ctx
        .game
        .battle(p)
        .chain(ctx.game.breeding(p))
        .filter(|i| {
            field_top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() && lucemon_in_text(&d))
        })
        .map(|i| i.iid())
        .collect();
    // Targets: [Lucemon]-name Digimon cards in the hand, then in the trash.
    let mut targets: Vec<(TargetSrc, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(|card| (lucemon_named_digimon)(&card))
        {
            targets.push((TargetSrc::Hand(i), c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx
            .registry
            .get(c)
            .is_some_and(|card| (lucemon_named_digimon)(&card))
        {
            targets.push((TargetSrc::Trash(i), c.clone()));
        }
    }
    // "may" → gate first, then the picks (skip if either side is empty).
    if sources.is_empty() || targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let pairs: Vec<_> = targets
            .iter()
            .enumerate()
            .flat_map(|(index, (from, _card))| {
                sources
                    .iter()
                    .filter(move |&source| match from {
                        TargetSrc::Hand(slot) => ctx
                            .effect_digivolve_candidates(
                                source,
                                CardZone::Hand,
                                &crate::effect_evolution::catalog::ex11_067::RESPECT.mode(),
                                LineScope::PrintedRequirements,
                                None,
                                &|d| lucemon_named_digimon(&d),
                            )
                            .contains(slot),
                        TargetSrc::Trash(slot) => ctx
                            .effect_digivolve_candidates(
                                source,
                                CardZone::Trash,
                                &crate::effect_evolution::catalog::ex11_067::RESPECT.mode(),
                                LineScope::PrintedRequirements,
                                None,
                                &|d| lucemon_named_digimon(&d),
                            )
                            .contains(slot),
                    })
                    .cloned()
                    .map(move |source| (index, source))
            })
            .collect();
        let Some((ti, source)) = ctx.pick_card_host_pair_from_zones_prompt(
            targets
                .iter()
                .map(|(from, card)| {
                    (
                        card.clone(),
                        match from {
                            TargetSrc::Hand(_) => CardZone::Hand,
                            TargetSrc::Trash(_) => CardZone::Trash,
                        },
                    )
                })
                .collect(),
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let op = match targets.get(ti).map(|(s, c)| (s, c.clone())) {
            // Hand: §16-26 free, reqs-respecting, name-keyed digivolve.
            Some((TargetSrc::Hand(index), _)) => Op::BlastDigivolve {
                target: source,
                hand_index: *index,
                payment: Payment::WithoutPaying, // free
            },
            // Trash: reqs-respecting digivolve into the trash card, payment waived (§2-3-5-2, Q4452).
            Some((TargetSrc::Trash(ti2), _)) => Op::EffectDigivolveFromTrash {
                controller: p,
                target: source,
                trash_index: *ti2,
                payment: Payment::WithoutPaying,
                requirements: crate::effect_evolution::catalog::ex11_067::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            },
            None => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Your Turn]` `When::WhenYouDigivolve`: when a friendly Digimon digivolves into a [Lucemon]-name
/// card, by suspending this Tamer, gain 1 memory.
const ON_YOUR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        // "your Digimon" — the digivolved instance must be the controller's (battle-area, by observer scope).
        if find_instance(ctx.game, &iid).map(|(p, _)| p) != Some(ctx.controller) {
            return false;
        }
        // "into a Digimon card with [Lucemon] in its name" — the NEW top's name.
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| field_lucemon_named_digimon(&d))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer" (fail-closed).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-067",
    name: "或馬 読尊",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] 1 of your Digimon with [Lucemon] in its text on the field may digivolve into a Digimon card with [Lucemon] in its name in the hand or trash without paying the cost.",
                "【登場時】エリアの「ルーチェモン」の記述がある自分のデジモン1体を手札/トラッシュの名称に「ルーチェモン」を含むデジモンカードにコストを支払わずに進化できる。",
                "【登場時】我方區域1隻有記載「光明獸」的數碼寶貝不需耗費消耗值即可進化成手牌/廢卡區中名稱包含「光明獸」的數碼寶貝卡。",
                "【登场时】可以不支付费用将我方区域中1只记述有“光明兽”的数码宝贝进化成手牌/废弃区中的名称中包含“光明兽”的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a Digimon card with [Lucemon] in its name, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分のデジモンが名称に「ルーチェモン」を含むデジモンカードに進化したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方數碼寶貝進化成名稱包含「光明獸」的數碼寶貝卡時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方数码宝贝进化成名称中包含“光明兽”的数码宝贝卡牌时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_YOUR_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Digimon with [Lucemon] in its NAME, digivolving from a Lv.3 for cost 3.
    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 SOURCE with [Lucemon] in its TEXT (use EX10-004 Cupimon's number — it's in the allowlist).
    static CUPIMON: CardDef = CardDef {
        number: "EX10-004",
        name: "キュピモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn dual_color_and_data() {
        assert_eq!(CARD.colors, &[Color::Purple, Color::Yellow]);
        assert_eq!(CARD.play_cost, 5);
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free. Its own [On Play] finds
    // no [Lucemon]-text Digimon on the field, so it adds nothing.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &LUCEMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-LUCE"], false));
        g.players[0].security = vec![SecCard::down("EX11-067".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-067")),
            "Dokuson Aruba entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Start of Your Turn]: memory ≤ 2 sets it to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-067"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [On Play]: a [Lucemon]-text battle Digimon digivolves for FREE into a [Lucemon]-name hand card;
    // then the [Your Turn] box may suspend Dokuson to gain 1 memory (Q5935 — a battle digivolve fires it).
    #[test]
    fn on_play_free_digivolve_from_hand_then_gains_memory() {
        let reg = Registry::new(vec![&CARD, &LUCEMON, &CUPIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // free digivolve; the [Your Turn] gain then bumps memory
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX10-004"], false)); // the [Lucemon]-text source
        g.players[0].hand = vec!["EX11-067".into(), "T-LUCE".into()]; // play Dokuson; T-LUCE is the target
        g.players[0].deck = vec!["T-LUCE".into(); 3];
        let mem_after_play = -5; // playing Dokuson (cost 5) from memory 0 → -5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play Dokuson
        let mut guard = 0;
        let mut digivolved = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // source
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .unwrap();
                    digivolved = true;
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(digivolved, "a target card was chosen");
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source survives");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-LUCE"),
            "digivolved into the [Lucemon]-name card"
        );
        // Free digivolve (§8-1-3 draw aside) then +1 from the [Your Turn] box: memory > the post-play value.
        assert!(
            c.memory > mem_after_play,
            "the [Your Turn] box gained 1 memory off the digivolve"
        );
    }

    #[test]
    fn real_breeding_evolution_uses_hand_or_trash_without_battle_triggers() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt18_034::CARD,
            &crate::cards::card_bt18_082::CARD,
        ]);
        for from_trash in [false, true] {
            for (source, eligible) in [("BT18-034", true), ("BT18-082", false)] {
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 3;
                g.memory = 10;
                g.next_iid = 30;
                g.players[0].breeding = vec![inst(1, &[source], false)];
                g.players[0].hand = vec!["EX11-067".into()];
                if from_trash {
                    g.players[0].trash.push("BT18-082".into());
                } else {
                    g.players[0].hand.push("BT18-082".into());
                }
                g.players[0].deck = vec!["BT18-034".into(); 3];
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
                let mut offered = false;
                for _ in 0..10 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    r = match e
                        .decision()
                        .expect("decision")
                        .kind
                        .selection_kind()
                        .clone()
                    {
                        DecisionKind::ChooseGrouped { locations, .. } => {
                            assert!(eligible, "the same Lv.5 Lucemon cannot evolve into itself");
                            offered = true;
                            let host = locations
                                .iter()
                                .position(|location| {
                                    location.as_ref().is_some_and(|location| location.iid == 1)
                                })
                                .unwrap();
                            e.answer_choice(Answer::Indices(vec![0, host]))
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            e.answer_choice(Answer::Bool(true))
                        }
                        other => {
                            panic!("breeding evolution must not trigger battle effects: {other:?}")
                        }
                    };
                }
                assert_eq!(r, StepResult::Idle);
                assert_eq!(offered, eligible);
                let c = e.committed();
                let breeding = c.players[0].breeding.first().unwrap();
                assert_eq!(breeding.stack().len(), if eligible { 2 } else { 1 });
                assert_eq!(breeding.stack_top().map(String::as_str), Some("BT18-082"));
                assert_eq!(c.memory, 5, "only Tamer play pays; Q5936 grants no memory");
                assert_eq!(c.players[0].deck.len(), if eligible { 2 } else { 3 });
                assert!(
                    c.players[0].security.is_empty(),
                    "Q5934: no recovery from When Digivolving"
                );
                assert!(!c.players[0].battle[0].suspended, "Q5936: no Tamer trigger");
            }
        }
    }

    // [On Play] negative: no [Lucemon]-text source → the digivolve is not offered.
    #[test]
    fn on_play_no_source_no_op() {
        let reg = Registry::new(vec![&CARD, &LUCEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-067".into(), "T-LUCE".into()];
        g.players[0].deck = vec!["T-LUCE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    panic!("no [Lucemon]-text source — no digivolve gate")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
    }
}
