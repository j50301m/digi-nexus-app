//! BT17-088 Willis（ウォレス） — Tamer / Green / play cost 4.
//! [Effect]
//!   [Start of Your Main Phase] [On Play] 1 of your green Digimon gets +2000 DP until the end of your
//!     opponent's turn.
//!   [Your Turn] When one of your Digimon with [Terriermon] or [Lopmon] in its name is played, by
//!     suspending this Tamer, 1 of your such Digimon may digivolve into a Digimon card in the hand with
//!     the digivolution cost reduced by 2.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q2871 — the [Your Turn] effect may digivolve a Digimon OTHER than the one that was played (any of
//!     your [Terriermon]/[Lopmon]-named Digimon, not just the trigger).
//!
//! - effect[0] `[Start of Your Main Phase][On Play]` (one body on two events): give 1 of your green
//!   Digimon +2000 DP until the end of your opponent's turn.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::card_query::catalog::bt17_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_088::DP_PICK;
use crate::decision::prompt::catalog::bt17_088::DV_SOURCE_PICK;
use crate::decision::prompt::catalog::bt17_088::DV_TARGET_PICK;
use crate::decision::prompt::catalog::bt17_088::SUSPEND_GATE;

fn buff_green_dp(ctx: &Ctx) -> RunResult {
    // "1 of your green Digimon gets +2000 DP until the end of your opponent's turn."
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::your_digimon().color(Color::Green), false, &DP_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 2000,
        duration: until_their_turn_end(ctx),
    }]))
}

fn when_terriermon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR Digimon"
        }
        // The played Digimon must be a [Terriermon]/[Lopmon]-named Digimon (read its effective name).
        if !ctx.matches_name(iid, &query::NAME_CONTAINS_TERRIERMON)
            && !ctx.matches_name(iid, &query::NAME_CONTAINS_LOPMON)
        {
            return false;
        }
        true
    })
}

const WHEN_TERRIERMON_PLAYED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7 cost = suspend THIS Tamer; the digivolve is the post-cost benefit ("may digivolve").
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

            // §15-8-3-7: the sources and the hand targets are read on the post-cost board.
            // Q2871: the source = ANY of your [Terriermon]/[Lopmon] Digimon, not just the trigger.
            let sources: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    ctx.matches_name(iid, &query::NAME_CONTAINS_TERRIERMON)
                        || ctx.matches_name(iid, &query::NAME_CONTAINS_LOPMON)
                })
                .collect();
            // "a Digimon card in the hand" — the hand slots a source could digivolve into.
            let hand_targets = |source: Iid| {
                ctx.effect_digivolve_candidates(
                    &source,
                    CardZone::Hand,
                    &crate::effect_evolution::catalog::bt17_088::RESPECT.mode(),
                    LineScope::PrintedRequirements,
                    None,
                    &|d| d.printed_card_type() == CardType::Digimon,
                )
            };
            let eligible_sources: Vec<Iid> = sources
                .into_iter()
                .filter(|s| !hand_targets(s.clone()).is_empty())
                .collect();
            if eligible_sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(eligible_sources, 0, 1, &DV_SOURCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let valid_targets: Vec<usize> = hand_targets(source.clone());
            let opts: Vec<CardId> = valid_targets
                .iter()
                .filter_map(|&hi| ctx.game.own_hand().get(hi).cloned())
                .collect();
            let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &DV_TARGET_PICK)?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = valid_targets.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 2 },
                requirements: crate::effect_evolution::catalog::bt17_088::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-088",
    name: "ウォレス",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] 1 of your green Digimon gets +2000 DP until the end of your opponent's turn.",
                "【自分のメインフェイズ開始時】【登場時】相手のターン終了まで、緑の自分のデジモン1体をDP+2000。",
                "【我方主要階段開始時】【登場時】在對方回合結束前，我方1隻綠色數碼寶貝的DP值+2000。",
                "【我方的主要阶段开始时】【登场时】直到对方的回合结束为止，我方1只绿色数码宝贝的DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon with [Terriermon] or [Lopmon] in its name is played, by suspending this Tamer, 1 of your such Digimon may digivolve into a Digimon card in the hand with the digivolution cost reduced by 2.",
                "【自分のターン】名称に「テリアモン」/「ロップモン」を含む自分のデジモンが登場したとき、このテイマーをレストさせることで、名称に「テリアモン」/「ロップモン」を含む自分のデジモン1体を手札のデジモンカードに支払う進化コスト-2で進化できる。",
                "【我方回合】我方名稱包含「大耳獸」/「黑大耳獸」的數碼寶貝登場時，使此馴獸師休息，我方1隻名稱包含「大耳獸」/「黑大耳獸」的數碼寶貝可耗費進化消耗值-2進化成手牌中的數碼寶貝卡。",
                "【我方的回合】当我方名称中包含“梗犬兽”/“垂耳兔兽”的数码宝贝登场时，可将此驯兽师转换为休息状态，并可以将我方1只名称中包含“梗犬兽”/“垂耳兔兽”的数码宝贝以需支付的进化费用-2进化成手牌中的数码宝贝卡牌。",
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
                run: |ctx| buff_green_dp(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| buff_green_dp(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_terriermon_played_trigger)),
                stages: &WHEN_TERRIERMON_PLAYED_STAGES,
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

    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TERRIERMON: CardDef = CardDef {
        number: "T-TER",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 that digivolves from a Lv.3 green (printed cost 4 → discounted to 2).
    static GARGOMON: CardDef = CardDef {
        number: "T-GAR",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: +2000 DP to a green Digimon.
    #[test]
    fn on_play_buffs_green_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GRN"]));
        g.players[0].hand = vec!["BT17-088".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&1)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            6000,
            "+2000 DP to the green Digimon"
        );
    }

    // box1 [Start of Your Main Phase] (same handler as box0 [On Play]): +2000 DP to a green Digimon.
    #[test]
    fn start_of_main_buffs_green_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-088"]));
        g.players[0].battle.push(inst(2, &["T-GRN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![*options.first().unwrap_or(&2)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            6000,
            "+2000 DP to the green Digimon at Start of Main"
        );
    }

    // [Your Turn]: a [Terriermon] is played → suspend Willis, digivolve a [Terriermon] into a hand card cost −2.
    #[test]
    fn terriermon_played_suspend_digivolve_discount() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &GARGOMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT17-088"])); // Willis (the reactor)
        g.players[0].battle.push(inst(2, &["T-TER"])); // an existing [Terriermon] (the digivolve source, Q2871)
        g.players[0].hand = vec!["T-TER".into(), "T-GAR".into()]; // play the 2nd Terriermon; digivolve into Gargomon
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    *options.iter().find(|&&x| x == 2).unwrap_or(&2),
                ])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Willis suspended (cost)"
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the digivolve source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-GAR"),
            "digivolved into the hand card"
        );
        // Terriermon (played, free) cost 3 from hand; then Gargomon cost 4 −2 = 2. Net: 6 −3 −2 = 1.
        assert_eq!(
            c.memory,
            before - 3 - 2,
            "the digivolve cost was reduced by 2"
        );
    }

    #[test]
    fn paid_suspend_can_decline_digivolution_without_storing_discount() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON, &GARGOMON, &FILL]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT17-088"]));
        g.players[0].battle.push(inst(2, &["T-TER"]));
        g.players[0].hand = vec!["T-TER".into(), "T-GAR".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut declined = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { min, .. } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(DV_SOURCE_PICK.text()));
                    assert_eq!(min, 0);
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .suspended
                    );
                    declined = true;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert!(declined);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3);
        assert_eq!(c.next_digivolve_discount, 0);
        assert_eq!(c.players[0].hand, vec!["T-GAR"]);
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack(),
            &["T-TER"]
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-088".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-088")),
            "Willis was played from security for free"
        );
    }
}
