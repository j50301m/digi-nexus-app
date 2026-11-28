//! BT24-087 Rei Katsura（桂レイ） — Tamer / Purple / play cost 3 / [App Driver]·[Appmon].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [Your Turn] When any of your Digimon get linked, by suspending this Tamer, ＜Draw 1＞ and trash
//!     1 card in your hand. Then, 1 of your Digimon may app fuse into a Digimon card with the
//!     [System], [Life] or [Transmutation] trait in the trash.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q5675 — the part after "then" (the app fusion) can only be processed if the "by suspending
//!   this Tamer" cost is paid; declining the suspend skips it.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_087::HAND_TRASH_PICK;
use crate::decision::prompt::catalog::bt24_087::SUSPEND_GATE;

use crate::decision::prompt::catalog::bt24_087::FUSE_PICK;

/// "[System]/[Life]/[Transmutation] trait" — the trash app-fusion into-card trait gate.
fn sys_life_transmute(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt24_087::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_087::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_087::TRAIT_EXACT_3.matches(&d)
}

/// The legal trash-sourced App Fusion triples `(trash_index, target, link_from, fusion card)` for the
/// controller, validated by the single-source `Reader::app_fusion_match_from` (Some ⇒ legal). Only
/// TRASH Digimon that declare App-Fusion requirements AND carry a [System]/[Life]/[Transmutation]
/// trait are scanned; every ordered pair of the controller's battle Digimon is a candidate.
fn trash_app_fusion_candidates(ctx: &Ctx) -> Vec<(usize, Iid, Iid, CardId)> {
    let p = ctx.controller;
    let my_iids: Vec<Iid> = ctx.game.battle(p).map(|i| i.iid()).collect();
    let mut out: Vec<(usize, Iid, Iid, CardId)> = Vec::new();
    for (ti, card) in ctx.game.trash(p).iter().enumerate() {
        let eligible = ctx
            .registry
            .get(card)
            .is_some_and(|d| d.has_app_fusion() && sys_life_transmute(d));
        if !eligible {
            continue;
        }
        for target in &my_iids {
            for link_from in &my_iids {
                if ctx.app_fusion_payment_allows(
                    AppFuseSource::Trash { trash: ti },
                    target,
                    link_from,
                ) {
                    out.push((ti, target.clone(), link_from.clone(), card.clone()));
                }
            }
        }
    }
    out
}

/// effect[0] `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || ctx.all_digimons(Filter::opponent_digimon()).is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// effect[1] `[Your Turn]` (`When::AnyLinked`): by suspending this Tamer → ＜Draw 1＞ + trash 1 hand
/// card; then 1 of your Digimon may app fuse into a trash [System]/[Life]/[Transmutation] card.
const ON_ANY_LINKED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // Board observer: "when your Digimon get linked" (the sweep only scans the linking player's own
        // board, so any delivered link event is "yours"); require the link event shape.
        if !matches!(ctx.event.clone(), Event::Linked { .. }) {
            return false;
        }
        // §15-7 "by suspending this Tamer" (optional; fail-closed). Q5675: declining skips the "then".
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
            let p = ctx.controller;

            Ok(Outcome::then_sequence(
                vec![Op::Draw { player: p, n: 1 }],
                move |ctx, _| {
                    let mut ops = Vec::new();
                    // "and trash 1 card in your hand" — mandatory; skipped only on an empty hand.
                    let hand = ctx.game.own_hand().to_vec();
                    if !hand.is_empty()
                        && let Some(&pick) = ctx
                            .pick_from_cards_prompt(hand, 1, 1, &HAND_TRASH_PICK)?
                            .first()
                    {
                        ops.push(Op::TrashFromHand {
                            player: p,
                            indices: vec![pick],
                        });
                    }
                    let fuse = move |ctx: &Ctx| -> RunResult {
                        let mut ops = Vec::new();
                        // "Then, 1 of your Digimon may app fuse into a … Digimon card in the trash."
                        let cands = trash_app_fusion_candidates(ctx);
                        if !cands.is_empty()
                            && let Some(&pos) = ctx
                                .pick_from_cards_prompt(
                                    cands.iter().map(|(_, _, _, c)| c.clone()).collect(),
                                    0,
                                    1,
                                    &FUSE_PICK,
                                )?
                                .first()
                            && let Some(&(trash_index, ref target, ref link_from, _)) =
                                cands.get(pos)
                        {
                            ops.push(Op::AppFusionByEffect {
                                player: p,
                                target: target.clone(),
                                source: AppFuseSource::Trash { trash: trash_index },
                                link_from: link_from.clone(),
                            });
                        }
                        Ok(ops_or_nothing(ops))
                    };
                    if ops.is_empty() {
                        fuse(ctx)
                    } else {
                        Ok(Outcome::then_sequence(ops, move |ctx, _| fuse(ctx)))
                    }
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT24-087",
    name: "桂レイ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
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
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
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
                "[Your Turn] When any of your Digimon get linked, by suspending this Tamer, ＜Draw 1＞ and trash 1 card in your hand. Then, 1 of your Digimon may app fuse into a Digimon card with the [System], [Life] or [Transmutation] trait in the trash.",
                "【自分のターン】自分のデジモンがリンクしたとき、このテイマーをレストさせることで、≪1ドロー≫し、自分の手札1枚を破棄する。その後、自分のデジモン1体をトラッシュの特徴に「システム」/「ライフ」/「変化」を持つデジモンカードにアプ合体できる。",
                "【我方回合】我方數碼寶貝連線時，使此馴獸師休息，《1抽》、廢除我方手牌1張。之後，我方1隻數碼寶貝可以APP合體廢卡區中擁有「系統」/「生活」/「變化」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝进行链接时，可将此驯兽师转换为休息状态，并《抽1张卡》，且丢弃我方的1张手牌。此后，可以将我方的1只数码宝贝应用合体成废弃区中拥有“系统”/“生活”/“变化”特征的数码宝贝卡牌。",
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

    // A [Link] card in hand (an Appmon link).
    static LINKCARD: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
    // A Lv.4 link-target host.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A trash App-Fusion Digimon WITH a [System] trait: fuses onto "Hostmon" carrying "Linkmon", cost 1.
    static APPFUSE: CardDef = CardDef {
        number: "T-AF",
        name: "AppFusemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[],
        attribute: Attribute::System,
        app_fusion: &[AppFusionReq {
            link_card: "Linkmon",
            from_name: "Hostmon",
            cost: 1,
        }],
        ..CardDef::EMPTY
    };
    // A trash App-Fusion Digimon WITHOUT the trait gate → never a candidate.
    static APPFUSE_NOTRAIT: CardDef = CardDef {
        number: "T-AFN",
        name: "AppFuseNomon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: +1 memory only while the opponent has a Digimon.
    #[test]
    fn start_of_main_gains_memory_only_with_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-087"], false));
        g.players[1].battle.push(inst(2, &["T-OPP"], false));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT24-087".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &[],
            0,
        );
        let out = start_of_main(&ctx).expect("runs");
        assert!(
            matches!(out, crate::OutcomeData::Sequence(ref ops) if ops.iter().any(|o| matches!(o, crate::OpData::GainMemory { delta: 1, .. }))),
            "+1 memory with an opponent Digimon"
        );
        // Remove the opponent Digimon → no memory gain.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.next_iid = 30;
        g2.players[0].battle.push(inst(1, &["BT24-087"], false));
        let ctx2 = Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("BT24-087".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::StartOf(Phase::Main),
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                start_of_main(&ctx2).expect("runs"),
                crate::OutcomeData::Nothing
            ),
            "no opponent Digimon → no gain"
        );
    }

    // M17 + Q5675: linking → suspend Tamer, draw 1, trash 1 hand card, then app fuse the host into a
    // TRASH [System] fusion card (the no-trait trash fusion is never offered).
    #[test]
    fn link_triggers_draw_trash_and_trash_sourced_app_fusion() {
        for take in [true, false] {
            let reg = Registry::new(vec![
                &CARD,
                &LINKCARD,
                &HOST,
                &APPFUSE,
                &APPFUSE_NOTRAIT,
                &PLAIN,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT24-087"], false)); // Rei (board observer)
            g.players[0].battle.push(inst(2, &["T-HOST"], false)); // the link target (from_name = Hostmon)
            g.players[0].hand = vec!["T-LINK".into(), "T-PLAIN".into()];
            g.players[0].deck = vec!["T-PLAIN".into(), "T-PLAIN".into(), "T-AF".into()]; // draw + §8-4-3-3 fusion draw source
            g.players[0].trash = vec!["T-AFN".into()]; // The matching fusion card will be drawn.
            let mut e = Engine::new(g, &reg);
            // Link Linkmon (hand idx 0) onto the host (iid 2).
            let mut r = e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 2,
            });
            let mut guard = 0;
            let mut fused = false;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                let label = e.decision().expect("d").prompt.label.clone();
                if label.as_ref() == Some(&HAND_TRASH_PICK) {
                    assert_eq!(e.game().players[0].deck.len(), 2);
                    assert!(e.game().players[0].hand.iter().any(|c| c == "T-AF"));
                }
                if label.as_ref() == Some(&FUSE_PICK) {
                    assert!(e.game().players[0].trash.iter().any(|c| c == "T-AF"));
                    assert!(!e.game().players[0].hand.iter().any(|c| c == "T-AF"));
                    e = Engine::restore(e.snapshot(), &reg);
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { options, .. } => {
                        let pos = options
                            .iter()
                            .position(|c| c == "T-AF")
                            .expect("fusion card");
                        if label.as_ref() == Some(&FUSE_PICK) {
                            fused = take;
                        }
                        e.answer_choice(Answer::Indices(
                            if label.as_ref() != Some(&FUSE_PICK) || take {
                                vec![pos]
                            } else {
                                vec![]
                            },
                        ))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            let c = e.committed();
            assert_ne!(r, StepResult::AwaitDecision);
            if !take {
                assert!(c.players[0].trash.iter().any(|c| c == "T-AF"));
                assert!(!c.players[0].hand.iter().any(|c| c == "T-AF"));
                assert!(
                    c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1 && i.suspended)
                );
                assert_eq!(c.players[0].deck.len(), 2);
                assert_eq!(c.memory, 8);
                continue;
            }

            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| i.suspended),
                "the Tamer suspended as the cost"
            );
            assert!(
                fused,
                "the trash fusion card was offered (only the [System] one, not the no-trait one)"
            );
            let host = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("host survives");
            assert_eq!(
                host.stack_top().map(String::as_str),
                Some("T-AF"),
                "the host app-fused into the TRASH fusion card"
            );
            assert!(
                !c.players[0].trash.iter().any(|x| x == "T-AF"),
                "the fusion card left the trash"
            );
            assert_eq!(c.memory, 7, "App Fusion still pays its printed cost 1");
        }
    }

    // Q5675: declining the suspend gate skips the whole effect (no draw, no fusion).
    #[test]
    fn declining_suspend_skips_everything() {
        let reg = Registry::new(vec![&CARD, &LINKCARD, &HOST, &APPFUSE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-087"], false));
        g.players[0].battle.push(inst(2, &["T-HOST"], false));
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        g.players[0].trash = vec!["T-AF".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the suspend gate
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "declined → the Tamer stays unsuspended"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-AF"),
            "declined → no fusion (card stays in trash)"
        );
    }

    // Box coverage: [Start of Your Main Phase] (effect[0]), driven end-to-end through the
    // engine — the pure-`Ctx::new` test above leaves no trace evidence.
    #[test]
    fn start_of_main_engine_driven_gains_memory_with_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-087"], false));
        g.players[1].battle.push(inst(2, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            3,
            "+1 memory at the start of Main with an opponent Digimon"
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
        g.players[0].security = vec!["BT24-087".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT24-087")),
            "Rei played from security for free"
        );
    }
}
