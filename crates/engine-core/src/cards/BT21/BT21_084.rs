//! BT21-084 Haru Shinkai（新海ハル） — Tamer / Red / play cost 4 / [App Driver]·[Appmon]·[Hero].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When your Digimon get linked, by suspending this Tamer, ＜Draw 1＞. Then, 1 of your
//!     Digimon may app fuse into a Digimon card in the hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4599 — if this effect app-fuses the just-linked Digimon before its own `[When Linking]` effect
//!   activates, that `[When Linking]` can no longer activate (its link card became a digivolution card).
//!
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_084::SUSPEND_GATE;

use crate::decision::prompt::catalog::bt21_084::FUSE_PICK;

/// The legal effect-driven App Fusion triples `(hand_index, target, link_from, fusion card)` for the
/// controller, validated by the shared `ctx.app_fusion_match` (Some ⇒ legal). Only hand cards that
/// declare App-Fusion requirements are scanned; every ordered pair of the controller's battle Digimon
/// is a candidate (target = the Digimon the fusion card stacks onto, link_from = the one carrying the
/// link card — often the same Digimon).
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

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

fn app_fuse_after_draw(ctx: &Ctx) -> RunResult {
    let cands = app_fusion_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(&pos) = ctx
        .pick_from_cards_prompt(
            cands.iter().map(|(_, _, _, c)| c.clone()).collect(),
            0,
            1,
            &FUSE_PICK,
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(hand_index, ref target, ref link_from, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::AppFusionByEffect {
        player: ctx.controller,
        target: target.clone(),
        source: AppFuseSource::Hand(hand_index),
        link_from: link_from.clone(),
    }]))
}

const ON_ANY_LINKED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !matches!(ctx.event.clone(), Event::Linked { .. }) {
            return false;
        }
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
            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }],
                |ctx, _| app_fuse_after_draw(ctx),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-084",
    name: "新海ハル",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[
        crate::TypeTrait::APP_DRIVER,
        crate::TypeTrait::APPMON,
        crate::TypeTrait::HERO,
    ],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon get linked, by suspending this Tamer, ＜Draw 1＞. Then, 1 of your Digimon may app fuse into a Digimon card in the hand.",
                "【自分のターン】自分のデジモンがリンクしたとき、このテイマーをレストさせることで、≪1ドロー≫。その後、自分のデジモン1体を手札のデジモンカードにアプ合体できる。",
                "【我方回合】我方數碼寶貝連線時，使此馴獸師休息，《1抽》。之後，我方1隻數碼寶貝可以APP合體手牌中的數碼寶貝卡。",
                "【我方的回合】当我方的数码宝贝进行链接时，可将此驯兽师转换为休息状态，并《抽1张卡》。此后，可以将我方的1只数码宝贝应用合体成手牌中的数码宝贝卡牌。",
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
        colors: &[Color::Red],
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
        colors: &[Color::Red],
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
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        app_fusion: &[AppFusionReq {
            link_card: "Linkmon", // matched by NAME (name_is), not card number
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

    // [Start of Your Turn]: with ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // advancing out of Unsuspend fires [Start of Your Turn]
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-084"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().memory >= 3,
            "memory set to at least 3 from ≤2"
        );
    }

    // N7 + S1: linking onto a host → suspend Tamer, draw 1, then app fuse that host into a hand card.
    #[test]
    fn link_triggers_draw_and_app_fusion() {
        for accept in [false, true] {
            let reg = Registry::new(vec![&CARD, &LINKCARD, &HOST, &APPFUSE, &PLAIN]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT21-084"], false)); // Haru (board observer)
            g.players[0].battle.push(inst(2, &["T-HOST"], false)); // the link target (from_name = Hostmon)
            g.players[0].hand = vec!["T-LINK".into()];
            g.players[0].deck = vec!["T-PLAIN".into(), "T-AF".into()];
            let mut e = Engine::new(g, &reg);
            // Link Linkmon (hand idx 0) onto the host (iid 2).
            let mut r = e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 2,
            });
            let mut guard = 0;
            let mut fused = false;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => {
                        assert_eq!(e.game().players[0].deck.len(), 1);
                        assert!(
                            e.game().players[0]
                                .hand
                                .iter()
                                .any(|card| card.number() == APPFUSE.number)
                        );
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
                "the Tamer suspended as the cost"
            );
            if fused {
                let host = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("host survives");
                assert_eq!(
                    host.stack_top().map(String::as_str),
                    Some("T-AF"),
                    "the host app-fused into AppFusemon"
                );
            }
            assert_eq!(
                fused, accept,
                "the drawn AppFusion card remains an ordinary may benefit"
            );
            assert_eq!(c.memory, if accept { 7 } else { 8 });
            assert_eq!(
                c.players[0]
                    .hand
                    .iter()
                    .any(|card| card.number() == APPFUSE.number),
                !accept
            );
        }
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
        g.players[0].security = vec!["BT21-084".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-084")),
            "Haru played from security for free"
        );
    }
}
