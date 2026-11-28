//! BT23-079 Eri Karan（花嵐エリ） — Tamer / Blue / play cost 3 / [App Driver]·[Appmon].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your Digimon get linked, by suspending this Tamer, those Digimon get
//!     +3000 DP until your opponent's turn ends. Then, 1 of your Digimon may app fuse into a
//!     Digimon card in the hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5354 — the part after "then" can NOT be processed without meeting the "by" condition:
//!   if this Tamer is not suspended, the app fuse is not available either.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_079::SUSPEND_GATE;

use crate::decision::prompt::catalog::bt23_079::FUSE_PICK;

/// The legal effect-driven App Fusion triples `(hand_index, target, link_from, fusion card)` for
/// the controller, validated by the shared `ctx.app_fusion_match` (Some ⇒ legal) — the BT21-084 /
/// BT22-087 idiom. Only hand cards that declare App-Fusion requirements are scanned; every ordered
/// pair of the controller's battle Digimon is a candidate.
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

/// `[Your Turn]` `When::AnyLinked` board observer: by suspending this Tamer, the linked Digimon
/// gets +3000 DP until the opponent's turn ends; then 1 of your Digimon may app fuse (Q5354: both
/// halves sit behind the one suspend gate).
const ON_ANY_LINKED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Linked { members } = &ctx.event else {
            return false;
        };
        let mut hosts: Vec<_> = members
            .iter()
            .filter(|m| m.owner == ctx.controller)
            .map(|m| m.host.clone())
            .collect();
        hosts = hosts.into_iter().fold(Vec::new(), |mut unique, iid| {
            if !unique.contains(&iid) {
                unique.push(iid);
            }
            unique
        });
        if hosts.is_empty() {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending this Tamer" cost needs an unsuspended, un-locked Tamer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Linked { members } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let mut hosts: Vec<_> = members
                .iter()
                .filter(|m| m.owner == ctx.controller)
                .map(|m| m.host.clone())
                .collect();
            hosts = hosts.into_iter().fold(Vec::new(), |mut unique, iid| {
                if !unique.contains(&iid) {
                    unique.push(iid);
                }
                unique
            });

            Ok(Outcome::then_sequence(
                Simultaneous::ModifyDp {
                    targets: hosts,
                    delta: 3000,
                    duration: until_their_turn_end(ctx),
                }
                .into_ops(),
                |ctx, _| app_fuse_after_buff(ctx),
            ))
        }),
    }),
};

fn app_fuse_after_buff(ctx: &Ctx) -> RunResult {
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
        return Ok(Outcome::Sequence(vec![Op::AppFusionByEffect {
            player: ctx.controller,
            target: target.clone(),
            source: AppFuseSource::Hand(hand_index),
            link_from: link_from.clone(),
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT23-079",
    name: "花嵐エリ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Your Turn] When any of your Digimon get linked, by suspending this Tamer, those Digimon get +3000 DP until your opponent's turn ends. Then, 1 of your Digimon may app fuse into a Digimon card in the hand.",
                "【自分のターン】自分のデジモンがリンクしたとき、このテイマーをレストさせることで、相手のターン終了まで、そのデジモンをDP+3000。その後、自分のデジモン1体を手札のデジモンカードにアプ合体できる。",
                "【我方回合】我方數碼寶貝連線時，使此馴獸師休息，在對方回合結束前，該數碼寶貝的DP值+3000。之後，我方1隻數碼寶貝可以APP合體手牌中的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝进行链接时，可将此驯兽师转换为休息状态，直到对方的回合结束为止，该数码宝贝的DP+3000。此后，可以将我方1只数码宝贝应用合体成手牌中的数码宝贝卡牌。",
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
    // A [Link] card in hand (no link DP so the +3000 assert stays clean).
    static LINKCARD: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
    // A Lv.4 link host that is also the App-Fusion `from_name`.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
        colors: &[Color::Blue],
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
        g.players[0].battle.push(inst(1, &["BT23-079"], false));
        g.players[1].battle.push(inst(5, &["T-OPP"], false));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT23-079".into()),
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

    // Box coverage: the pure test above never applies its ops through the engine, so it
    // leaves no trace attribution — drive the box end-to-end via Action::AdvancePhase too.
    #[test]
    fn start_of_main_gains_memory_full_engine() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-079"], false));
        g.players[1].battle.push(inst(5, &["T-OPP"], false));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory - mem_before, 1, "+1 memory");
    }

    // [Your Turn] link → suspend Eri, +3000 to the LINKED Digimon (until the opponent's turn
    // ends), then app fuse the host into a hand App-Fusion card.
    #[test]
    fn link_suspends_buffs_linked_digimon_and_app_fuses() {
        let reg = Registry::new(vec![&CARD, &LINKCARD, &HOST, &APPFUSE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-079"], false)); // Eri (board observer)
        g.players[0].battle.push(inst(2, &["T-HOST"], false)); // the link target
        g.players[0].hand = vec!["T-LINK".into(), "T-AF".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut guard = 0;
        let mut fused = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&FUSE_PICK) {
                assert_eq!(crate::effective_dp(e.game(), &reg, 2), 8000);
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended
                );
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    fused = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Eri suspended as the cost"
        );
        // The app fusion re-tops iid 2 as AppFusemon (printed 7000), and the +3000 buff granted
        // BEFORE the fusion persists on the instance: 7000 + 3000.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            7000 + 3000,
            "+3000 to the linked (then app-fused) Digimon"
        );
        assert!(fused, "the app-fusion pick was offered after the gate");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host survives");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-AF"),
            "the host app-fused"
        );
    }

    // Q5354: declining the "by suspending" gate skips BOTH the +3000 and the app fuse.
    #[test]
    fn q5354_declined_gate_skips_buff_and_fuse() {
        let reg = Registry::new(vec![&CARD, &LINKCARD, &HOST, &APPFUSE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-079"], false));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        g.players[0].hand = vec!["T-LINK".into(), "T-AF".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut guard = 0;
        let mut card_pick_seen = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the suspend gate
                DecisionKind::ChooseCards { .. } => {
                    card_pick_seen = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Eri stays unsuspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            5000,
            "no +3000 without the suspend (Q5354)"
        );
        assert!(
            !card_pick_seen,
            "no app-fusion pick without the suspend (Q5354)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-HOST"),
            "the host did not fuse"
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
        g.players[0].security = vec![SecCard::down("BT23-079".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-079")),
            "Eri played from security for free"
        );
    }
}
