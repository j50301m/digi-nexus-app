//! EX11-055 Chitose Horaiji（蓬来寺 チトセ） — Tamer / Red,Purple / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [On Play] [Start of Your Main Phase] By trashing 1 [Composite] or [Wicked God] trait card from
//!     your hand, ＜Draw 1＞ and gain 1 memory.
//!   [All Turns] When any of your [Composite] or [Wicked God] trait Digimon are deleted, by
//!     suspending this Tamer, you may play 1 [Gazimon] or [Gizamon] from your hand without paying the
//!     cost.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! (no official Q&A)
//!
//! - effect[3] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-7-4.

use crate::card_query::catalog::ex11_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_055::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_055::TRASH_COST_GATE;
use crate::decision::prompt::catalog::ex11_055::TRASH_COST_PICK;

/// The "[Composite] or [Wicked God] trait" predicate (a hand-card trash-cost candidate; a field
/// Digimon deleted-check candidate).
fn composite_or_wicked_god(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex11_055::PRINTED_1.matches(&d)
        || crate::card_query::catalog::ex11_055::PRINTED_2.matches(&d)
}

/// The "[Gazimon] or [Gizamon]" free-play candidate (by name).
fn gazimon_or_gizamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_GAZIMON.matches(&d) || query::NAME_EXACT_GIZAMON.matches(&d))
}

/// effect[0]/[1] `[On Play]`/`[Start of Your Main Phase]`: by trashing a [Composite]/[Wicked God]
/// hand card, ＜Draw 1＞ and gain 1 memory.
const TRASH_THEN_DRAW_GAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| composite_or_wicked_god(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::Sequence(vec![
            Op::Draw { player: p, n: 1 },
            Op::GainMemory {
                player: p,
                delta: 1,
            },
        ]))
    }),
});

/// effect[2] `[All Turns]`: when one of your [Composite]/[Wicked God] Digimon is deleted, by
/// suspending this Tamer, you may play 1 [Gazimon]/[Gizamon] from hand for free.
const ON_ALLY_DELETION_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.as_ref().is_some_and(|f| {
                    f.is_digimon
                        && (f.matches_trait(&query::PRINTED_1)
                            || f.matches_trait(&query::PRINTED_2))
                })
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer" fail-closed; the whole "you may play" is optional, so the
        // suspend gate doubles as the optional gate. §15-7-5: whether the hand holds a [Gazimon]/
        // [Gizamon] is the benefit's business, read after the suspend is paid.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // The suspend is paid → the play is mandatory (already opted in); the helper still lets
            // the player pick WHICH [Gazimon]/[Gizamon].
            play_one_card_from_zones(ctx, &[Zone::Hand], gazimon_or_gizamon)
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-055",
    name: "蓬来寺 チトセ",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Purple],
    play_cost: CardNumber::new(4),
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
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [Start of Your Main Phase]",
                "【登場時】【自分のメインフェイズ開始時】",
                "【登場時】【我方主要階段開始時】",
                "【登场时】【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[On Play] [Start of Your Main Phase] By trashing 1 [Composite] or [Wicked God] trait card from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【登場時】【自分のメインフェイズ開始時】自分の手札から、特徴に「合成型」/「邪神型」を持つカード1枚を破棄することで、≪1ドロー≫し、メモリー+1。",
                "【登場時】【我方主要階段開始時】從我方手牌中，廢除1張擁有「合成型」/「邪神型」特徵的卡片，《1抽》、記憶體+1。",
                "【登场时】【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“合成型”/“邪神型”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Composite] or [Wicked God] trait Digimon are deleted, by suspending this Tamer, you may play 1 [Gazimon] or [Gizamon] from your hand without paying the cost.",
                "【お互いのターン】特徴に「合成型」/「邪神型」を持つ自分のデジモンが消滅したとき、このテイマーをレストさせることで、自分の手札から、「ガジモン」/「ギザモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】我方擁有「合成型」/「邪神型」特徵的數碼寶貝消滅時，使此馴獸師休息，從我方手牌中，1張「加支獸」/「基剎獸」不需耗費消耗值即可登場。",
                "【双方的回合】当我方拥有“合成型”/“邪神型”特征的数码宝贝被消灭时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，不支付费用登场1张“加支兽”/“锯齿兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_DRAW_GAIN_STAGES,
            },
        ),
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_THEN_DRAW_GAIN_STAGES,
            },
        ),
        Effect::staged(
            When::OnAnyDeletion,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_ALLY_DELETION_STAGES,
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

    fn deleted_facts(
        game: &Game,
        registry: &Registry,
        owner: Pid,
        iid: crate::Iid,
        top: &str,
    ) -> Option<crate::state::CardAtEvent> {
        let mut before = game.clone();
        for player in &mut before.players {
            player.battle.retain(|i| i.iid != iid);
        }
        before.players[owner]
            .battle
            .push(Instance::new(iid, vec![top.into()]));
        Some(
            crate::state::CardAtEvent::capture(&before, registry, iid).expect("deleted card facts"),
        )
    }

    // A [Composite]-trait card that can sit in hand (a Digimon so it can also be on the field).
    static COMPO: CardDef = CardDef {
        number: "T-COMPO",
        name: "Compomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static GAZIMON: CardDef = CardDef {
        number: "T-GAZI",
        name: "ガジモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A unique deck card so a Draw is distinguishable from the trashed hand [Composite].
    static DRAWN: CardDef = CardDef {
        number: "T-DRAWN",
        name: "Drawnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // A Tamer whose [Main] deletes iid 2 — an ally [Composite] Digimon dying on the board.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [Start of Your Main Phase] (effect index 1): the same trash-cost body on the phase hook.
    #[test]
    fn start_of_main_trashes_composite_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &COMPO, &DRAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing out of Breeding opens Main
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-055"], false));
        g.players[0].hand = vec!["T-COMPO".into()];
        g.players[0].deck = vec!["T-DRAWN".into(); 2];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-COMPO".to_string()],
            "the [Composite] hand card paid the cost"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-DRAWN".to_string()],
            "＜Draw 1＞ replaced it"
        );
        assert_eq!(c.memory, 6, "…and gained 1 memory");
        assert_eq!(c.phase, Phase::Main, "the Main phase opened");
    }

    // [All Turns] (effect index 2) end-to-end: an ally [Composite] Digimon really dies, Chitose
    // really suspends, and the [Gazimon] really enters play.
    #[test]
    fn ally_deletion_end_to_end_suspends_and_plays_gazimon() {
        let reg = Registry::new(vec![&CARD, &COMPO, &GAZIMON, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-055"], false)); // Chitose, unsuspended
        g.players[0].battle.push(inst(2, &["T-COMPO"], false)); // the ally that dies
        g.players[0].battle.push(inst(3, &["T-KILL"], false));
        g.players[0].hand = vec!["T-GAZI".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 3 },
            &[
                Answer::Bool(true),       // suspend Chitose and play
                Answer::Indices(vec![0]), // the sole [Gazimon]
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the ally [Composite] Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Chitose suspended as the cost"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAZI")),
            "the [Gazimon] entered play"
        );
        assert_eq!(c.memory, 5, "the play was free");
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &COMPO, &GAZIMON, &DRAWN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-COMPO"], false));
        g.players[0].security = vec![SecCard::down("EX11-055".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-055")),
            "Chitose entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [On Play]: trash a [Composite] hand card → Draw 1 + gain 1 memory.
    #[test]
    fn on_play_trashes_composite_draws_and_gains() {
        let reg = Registry::new(vec![&CARD, &COMPO, &DRAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // A UNIQUE deck card so the Draw is distinguishable from the trashed hand [Composite].
        g.players[0].hand = vec!["EX11-055".into(), "T-COMPO".into()];
        g.players[0].deck = vec!["T-DRAWN".into()];
        let deck_before = g.players[0].deck.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The hand [Composite] was trashed as the cost.
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-COMPO".to_string()),
            "the [Composite] card was trashed"
        );
        // Drew 1 (the unique deck card) + gained 1 memory (p0's turn → higher internal memory).
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DRAWN".to_string()),
            "drew 1 from the deck"
        );
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "the deck shrank by 1 (Draw 1)"
        );
        // Playing this Tamer costs 4 memory (`pay_cost` deducts it), then the [On Play] box gains 1:
        // 5 (before) - 4 (play cost) + 1 (gain) = 2. Assert the exact net so the +1 gain is verified.
        assert_eq!(
            c.memory,
            mem_before - 4 + 1,
            "gained 1 memory (net of the 4-cost play)"
        );
    }

    // [All Turns]: an ally [Composite] Digimon is deleted → suspend Chitose → play a [Gazimon] free.
    // Driven via a synthetic `Event::Deleted` + scripted answers (yes-gate → the [Gazimon] pick).
    #[test]
    fn ally_composite_deletion_plays_gazimon() {
        let reg = Registry::new(vec![&CARD, &COMPO, &GAZIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-055"], false)); // Chitose (unsuspended)
        g.players[0].hand = vec!["T-GAZI".into()];
        // Answers: yes to the suspend/play gate, then pick the sole [Gazimon] (index 0).
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),                 // self = Chitose
            Some("EX11-055".into()), // source
            0,                       // controller
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 2, // the just-deleted ally [Composite] Digimon
                    top: "T-COMPO".into(),
                    owner: 0,
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 2, "T-COMPO"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let out = CARD.effects[2]
            .test_run(&ctx)
            .expect("no pause (all answers scripted)");
        match crate::OutcomeData::Sequence(flatten_paid(&ctx, out)) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "Chitose suspended as the cost"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::PlayCardFromZone {
                            payment: Payment::WithoutPaying,
                            zone: Zone::Hand,
                            ..
                        }
                    )),
                    "a [Gazimon] is played from hand for free, got {ops:?}"
                );
            }
            other => panic!("expected the suspend + free play, got {other:?}"),
        }
    }

    // §15-7-5 (裁決 99): the [Gazimon]/[Gizamon] to play is the BENEFIT, so an empty hand does not
    // close the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_gazimon_in_hand() {
        let reg = Registry::new(vec![&CARD, &COMPO, &GAZIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-055"], false));
        g.players[0].hand = vec![]; // nothing to play — the benefit is empty
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-055".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 2,
                    top: "T-COMPO".into(),
                    owner: 0,
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 0, 2, "T-COMPO"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let out = CARD.effects[2]
            .test_run(&ctx)
            .expect("no pause (the gate is the only question)");
        let ops = flatten_paid(&ctx, out);
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
            "the suspend cost is still paid, got {ops:?}"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::PlayCardFromZone { .. })),
            "…and nothing was played, got {ops:?}"
        );
    }

    // §15-7-4: the trash cost opens with a labeled gate, and declining it costs nothing.
    #[test]
    fn declining_the_trash_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &COMPO, &DRAWN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-055".into(), "T-COMPO".into()];
        g.players[0].deck = vec!["T-DRAWN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&TRASH_COST_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&TRASH_COST_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the trash cost was offered as a labeled gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-COMPO".to_string()],
            "declined — the [Composite] stayed in hand and nothing was drawn"
        );
        assert_eq!(
            c.memory,
            5 - 4,
            "declined — only the play cost moved memory"
        );
    }

    // Negative: an OPPONENT's [Composite] Digimon deletion does NOT fire ("any of YOUR Digimon").
    #[test]
    fn opponent_composite_deletion_no_trigger() {
        let reg = Registry::new(vec![&CARD, &COMPO, &GAZIMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-055"], false));
        g.players[0].hand = vec!["T-GAZI".into()];
        let answers: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-055".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 9,
                    top: "T-COMPO".into(),
                    owner: 1, // the OPPONENT's Digimon
                    cause: Cause::Battle,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: deleted_facts(&g, &reg, 1, 9, "T-COMPO"),
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an opponent's Digimon deletion does not trigger this box"
        );
    }
}
