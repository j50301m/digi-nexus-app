//! BT22-087 Torajiro Asuka（飛鳥虎次郎） — Tamer / Yellow / play cost 3 / [App Driver]·[Appmon].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your Digimon get linked, by suspending this Tamer, 1 of your opponent's
//!     Digimon gets -2000 DP for the turn. Then, 1 of your Digimon may app fuse into a Digimon card in
//!     the hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4957 — a Digimon dropped to 0 DP by this effect is NOT deleted mid-resolution; the §17 rule
//!   check deletes 0-DP Digimon after the whole effect resolves.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_087::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt22_087::SUSPEND_GATE;

use crate::decision::prompt::catalog::bt22_087::FUSE_PICK;

/// The legal effect-driven App Fusion triples `(hand_index, target, link_from, fusion card)` for the
/// controller, validated by the shared `ctx.app_fusion_match` (Some ⇒ legal). Only hand cards that
/// declare App-Fusion requirements are scanned; every ordered pair of the controller's battle Digimon
/// is a candidate (BT21-084 Haru idiom).
fn app_fusion_candidates(ctx: &Ctx) -> Vec<(usize, Iid, Iid, CardId)> {
    let p = ctx.controller;
    let my_iids: Vec<Iid> = ctx.game.battle(p).map(|i| i.iid()).collect();
    let mut out: Vec<(usize, Iid, Iid, CardId)> = Vec::new();
    for (hi, card) in ctx.game.own_hand().iter().enumerate() {
        let is_fusion = ctx.registry.get(card).is_some_and(|d| d.has_app_fusion());
        if !is_fusion {
            continue;
        }
        for target in &my_iids {
            for link_from in &my_iids {
                if ctx.app_fusion_payment_allows(AppFuseSource::Hand(hi), target, link_from) {
                    out.push((hi, target.clone(), link_from.clone(), card.clone()));
                }
            }
        }
    }
    out
}

/// `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Your Turn]` `When::AnyLinked` board observer: by suspending this Tamer, 1 opponent Digimon gets
/// -2000 DP for the turn; then 1 of your Digimon may app fuse into a hand card.
const ON_ANY_LINKED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        if !matches!(ctx.event.clone(), Event::Linked { .. }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending this Tamer" cost needs an unsuspended, un-locked Tamer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: whether the opponent has a Digimon to debuff, and whether an app fusion is available,
        // are the benefit's business — both are read in the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // "1 of your opponent's Digimon gets -2000 DP for the turn."
            if let Some(t) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
            {
                ops.push(Op::ModifyDp {
                    iid: t,
                    delta: -2000,
                    duration: Duration::ThisTurn,
                });
            }
            if ops.is_empty() {
                app_fuse(ctx)
            } else {
                Ok(Outcome::then_sequence(ops, |ctx, _| app_fuse(ctx)))
            }
        }),
    }),
};

fn app_fuse(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "Then, 1 of your Digimon may app fuse into a Digimon card in the hand." (optional)
    let fusion_cands = app_fusion_candidates(ctx);
    if !fusion_cands.is_empty()
        && let Some(&pos) = ctx
            .pick_from_cards_prompt(
                fusion_cands.iter().map(|(_, _, _, c)| c.clone()).collect(),
                0,
                1,
                &FUSE_PICK,
            )?
            .first()
        && let Some(&(hand_index, ref target, ref link_from, _)) = fusion_cands.get(pos)
    {
        ops.push(Op::AppFusionByEffect {
            player: p,
            target: target.clone(),
            source: AppFuseSource::Hand(hand_index),
            link_from: link_from.clone(),
        });
    }
    Ok(ops_or_nothing(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-087",
    name: "飛鳥虎次郎",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::APP_DRIVER, crate::TypeTrait::APPMON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon get linked, by suspending this Tamer, 1 of your opponent's Digimon gets -2000 DP for the turn. Then, 1 of your Digimon may app fuse into a Digimon card in the hand.",
                "【自分のターン】自分のデジモンがリンクしたとき、このテイマーをレストさせることで、ターン終了まで、相手のデジモン1体をDP-2000。その後、自分のデジモン1体を手札のデジモンカードにアプ合体できる。",
                "【我方回合】我方數碼寶貝連線時，使此馴獸師休息，在回合結束前，對方1隻數碼寶貝的DP值-2000。之後，我方1隻數碼寶貝可以APP合體手牌中的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝进行链接时，可将此驯兽师转换为休息状态，直到回合结束为止，对方1只数码宝贝的DP-2000。此后，可以将我方1只数码宝贝应用合体成手牌中的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::AnyLinked,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_ANY_LINKED_STAGES,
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

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Link] card in hand (an Appmon link with ＜Link＞).
    static LINKCARD: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: Some(3),
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // A Lv.4 link-target host that is also the App-Fusion `from_name`.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An App-Fusion Digimon: fuses onto "Hostmon" carrying "Linkmon" for cost 1.
    static APPFUSE: CardDef = CardDef {
        number: "T-AF",
        name: "AppFusemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        app_fusion: &[AppFusionReq {
            link_card: "Linkmon",
            from_name: "Hostmon",
            cost: 1,
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT22-087"], false));
        g.players[1].battle.push(inst(5, &["T-OPP"], false));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT22-087".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &[],
            0,
        );
        match start_of_main(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(
                    ops.as_slice(),
                    [crate::OpData::GainMemory {
                        player: 0,
                        delta: 1
                    }]
                ),
                "gains 1 memory, got {ops:?}"
            ),
            _ => panic!("expected a gain-memory op"),
        }
    }

    // [Start of Your Main Phase] (effect index 0), driven through the Engine: opponent has a Digimon
    // → gain 1 memory. (The direct pure-handler test above only exercises the predicate, not the
    // dispatch through `AdvancePhase` — see `start_of_main_gains_memory`.)
    #[test]
    fn start_of_main_gains_memory_via_engine() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main triggers [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-087"], false));
        g.players[1].battle.push(inst(5, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory (opponent has a Digimon)");
    }

    // [Your Turn] When your Digimon get linked: suspend Torajiro, -2000 to the opponent Digimon, then
    // app fuse the host into a hand App-Fusion card.
    #[test]
    fn link_suspends_debuffs_and_app_fuses() {
        let reg = Registry::new(vec![&CARD, &LINKCARD, &HOST, &APPFUSE, &OPP, &PLAIN]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 8;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT22-087"], false)); // Torajiro (board observer)
            g.players[0].battle.push(inst(2, &["T-HOST"], false)); // the link target (from_name = Hostmon)
            g.players[0].hand = vec!["T-LINK".into(), "T-AF".into()];
            g.players[0].deck = vec!["T-PLAIN".into(); 3];
            g.players[1].battle.push(inst(20, &["T-OPP"], false));
            let mut e = Engine::new(g, &reg);
            // Link Linkmon (hand idx 0) onto the host (iid 2).
            let mut r = e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 2,
            });
            let mut guard = 0;
            let mut fused = false;
            let mut saw_gate = false;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        saw_gate = true;
                        assert_eq!(crate::effective_dp(e.game(), &reg, 20), 3000);
                        assert!(
                            e.game().players[0]
                                .battle
                                .iter()
                                .find(|i| i.iid == 1)
                                .unwrap()
                                .suspended
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                        fused = accept;
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                    DecisionKind::ChooseCards { .. } => {
                        fused = true;
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| i.suspended),
                "Torajiro suspended as the cost"
            );
            assert_eq!(
                crate::effective_dp(c, &reg, 20),
                5000 - 2000,
                "-2000 to the opponent Digimon"
            );
            assert_eq!(r, StepResult::Idle);
            assert!(saw_gate, "legal App Fusion must be offered");
            assert_eq!(fused, accept);
            assert_eq!(c.memory, if accept { 7 } else { 8 });
            {
                let host = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("host survives");
                assert_eq!(
                    host.stack_top().map(String::as_str),
                    Some(if accept { "T-AF" } else { "T-HOST" }),
                    "the host app-fused"
                );
            }
        }
    }

    // §15-7-5: with no opponent Digimon to debuff and no app fusion available, the suspend is still
    // offered — suspending this Tamer is itself worth doing.
    #[test]
    fn the_suspend_gate_is_offered_with_no_debuff_and_no_fusion() {
        let reg = Registry::new(vec![&CARD, &LINKCARD, &HOST, &OPP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-087"], false));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        // No App-Fusion card in hand and no opponent Digimon: the suspend buys nothing.
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to buy");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Torajiro suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security]: play the Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT22-087".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-087")),
            "Torajiro played from security for free"
        );
    }
}
