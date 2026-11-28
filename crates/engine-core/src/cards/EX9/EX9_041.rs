//! EX9-041 ExTyrannomon（エクスティラノモン） — Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate, Puppet/DM/Ver.5,
//!   Vaccine.
//! Digivolve: Green cost 4 from Lv.4.
//! [Special Digivolution Condition] [Digivolve] [Raremon]: Cost 3 / Lv.4 w/[DM] trait: Cost 4.
//! Effect: When any of your [Ver.5] trait Digimon would digivolve into this card, for each of their
//!         face-down digivolution cards, reduce the digivolution cost by 1.
//!         ＜Fortitude＞
//!         [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, by trashing this
//!         Digimon's bottom face-down digivolution card, return 1 of your opponent's suspended
//!         Digimon with the lowest DP to the hand.
//! Inherited: [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in
//!            battle, trash their top security card.
//! Security: (none)
//!
//! References: Q4794, §15-7-2, §16-27, §2-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_041::RETURN_LOWEST;
use crate::decision::prompt::catalog::ex9_041::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex9_041::TRASH_COST;

/// effect[0]: a [Ver.5] source digivolving into this card reduces the cost by its face-down count.
fn cost_reduce_ver5(ctx: &IncomingDigivolutionCtx) -> RunResult {
    common::cost_reduce_per_facedown_by_trait(
        ctx,
        &crate::card_query::catalog::ex9_041::TRAIT_EXACT_1,
    )
}

/// effect[1] `[On Play][When Digivolving]`: suspend 1 opponent Digimon; then (by trashing the bottom
/// face-down dvc) return 1 of the opponent's suspended Digimon with the lowest DP to the hand.
static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // (1) MANDATORY: suspend 1 of your opponent's Digimon (pick if any candidate).
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if !opps.is_empty()
            && let Some(iid) = ctx
                .pick_from_iids_prompt(opps, 1, 1, &SUSPEND_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::Suspend { iid });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_COST),
        payment: CostPlan::One(CostPart::TrashBottomFacedown {
            host: CostPlacementHost::This,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // "return 1 of your opponent's SUSPENDED Digimon with the lowest DP to the hand" —
            // read on the board step 1's suspend left, so the Digimon it just suspended is in.
            let suspended_opp = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
            let min_dp = CardNumber::lowest(suspended_opp.iter().map(|i| ctx.dp(i)));
            if !min_dp.exists() {
                return Ok(Outcome::Nothing);
            }
            let ties: Vec<Iid> = suspended_opp
                .into_iter()
                .filter(|i| ctx.dp(i) == min_dp)
                .collect();
            // A single lowest is auto-taken; only a DP tie is a real choice.
            let target = if ties.len() == 1 {
                ties.first().cloned()
            } else {
                ctx.pick_from_iids_prompt(ties, 1, 1, &RETURN_LOWEST)?
                    .first()
                    .cloned()
            };
            let Some(iid) = target else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
        }),
    }),
};

/// Inherited `[All Turns][Once Per Turn]` `When::WhenWinningBattle`: on a battle where the carrier
/// deleted an opponent's Digimon AND survived, trash the opponent's top security card.
fn inherited_battle_win_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-041",
    name: "エクスティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Raremon]: Cost 3.
        DigivolveReq {
            name_exact: Some("レアモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DM] trait: Cost 4.
        DigivolveReq {
            level: Some(4),
            cost: 4,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    properties: &[Property::Fortitude],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, by trashing this Digimon's bottom face-down digivolution card, return 1 of your opponent's suspended Digimon with the lowest DP to the hand.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、このデジモンの裏向きの進化元を下から1枚破棄することで、最もDPの低いレスト状態の相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，從下面廢除此數碼寶貝背面朝上的進化元卡1張，並將對方1隻DP值最低休息狀態的數碼寶貝放回手牌。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，可丢弃此数码宝贝最下方的1张正面朝下的进化源，并将对方1只DP最低且处于休息状态的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When any of your [Ver.5] trait Digimon would digivolve into this card, for each of their face-down digivolution cards, reduce the digivolution cost by 1.",
                "特徴に「Ver.5」を持つ自分のデジモンがこのカードに進化するとき、そのデジモンの裏向きの進化元1枚ごとに、支払う進化コスト-1。",
                "我方擁有「Ver.5」特徵的數碼寶貝進化成這張卡片時，該數碼寶貝每有1張背面朝上的進化元卡，耗費進化消耗值-1。",
                "当我方拥有“Ver.5”特征的数码宝贝将要进化成此卡牌时，该数码宝贝每持有1张正面朝下的进化源，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cost_reduce_ver5(ctx),
        }),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        // Inherited [All Turns][Once Per Turn]: battle-win → trash the opponent's top security.
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_win_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ver.5] Lv.4 source whose printed line accepts a Lv.3 green host — for the off-field reducer.
    static VER5_SRC: CardDef = CardDef {
        number: "T-V5S",
        name: "Ver5src",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            crate::TypeTrait::PUPPET,
            crate::TypeTrait::DM,
            crate::TypeTrait::VER_5,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A low-DP opponent (the lowest-DP return target).
    static OPP_LOW: CardDef = CardDef {
        number: "T-OL",
        name: "OppLow",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A high-DP opponent (NOT the lowest).
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OH",
        name: "OppHigh",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0]: a [Ver.5] source with 2 face-down cards digivolving into ExTyrannomon → cost 4 − 2.
    #[test]
    fn ver5_source_gets_cost_reduced_by_facedown_count() {
        let reg = Registry::new(vec![&CARD, &VER5_SRC, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        let mut src = inst(1, &["T-V5S"]);
        src.set_facedown_digivolution(vec!["T-JUNK".into(), "T-JUNK".into()]);
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-041".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Green") && labels[1].en.contains("DM"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            // Accept/skip any prompts (no opponent Digimon → the [When Digivolving] suspend is a no-op).
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("EX9-041"),
            "digivolved into ExTyrannomon"
        );
        assert_eq!(
            c.memory,
            6 - 2,
            "line cost 4 reduced by 2 face-down cards → 2 paid"
        );
    }

    // effect[1] pure handler: suspend the (only) opponent Digimon, then trash the bottom face-down
    // dvc to return the lowest-DP SUSPENDED opponent (here the just-suspended one) to the hand.
    // [On Play] (effect index 1) end-to-end: a freshly PLAYED ExTyrannomon has no face-down
    // digivolution card, so only the mandatory suspend lands.
    #[test]
    fn on_play_end_to_end_suspends_only() {
        let reg = Registry::new(vec![&CARD, &VER5_SRC, &OPP_LOW, &OPP_HIGH, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-041".into()];
        g.players[1].battle.push(inst(10, &["T-OL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
        assert!(
            c.players[1].hand.is_empty(),
            "no face-down digivolution card → the return half never runs"
        );
        assert_eq!(c.memory, 9 - 8, "the printed play cost was paid");
    }

    // [When Digivolving] (effect index 2) end-to-end: the source carries a face-down digivolution
    // card up, so the return half is payable and the suspended opponent goes back to hand.
    #[test]
    fn when_digivolving_end_to_end_suspends_then_returns() {
        let reg = Registry::new(vec![&CARD, &VER5_SRC, &OPP_LOW, &OPP_HIGH, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        let mut src = inst(1, &["T-V5S"]);
        src.set_facedown_digivolution(vec!["T-JUNK".into()]);
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-041".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OL"])); // 3000 — the lowest DP
        g.players[1].battle.push(inst(11, &["T-OH"])); // 9000
        let declined_game = g.clone();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Green") && labels[1].en.contains("DM"))
        );
        r = e.answer_choice(Answer::Number(0));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended lowest-DP opponent left the battle area"
        );
        assert_eq!(
            c.players[1].hand,
            vec!["T-OL".to_string()],
            "…back to its owner's hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 one stayed"
        );
        let mut declined = Engine::new(declined_game, &reg);
        let mut r = declined.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = declined.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Green") && labels[1].en.contains("DM"))
        );
        r = declined.answer_choice(Answer::Number(0));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            declined.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            declined.answer_choice(Answer::Bool(false)),
            StepResult::Idle
        );
        assert!(
            declined.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended)
        );
        assert_eq!(
            declined.committed().players[0].battle[0]
                .facedown_digivolution()
                .len(),
            1,
            "declining keeps the cost card"
        );
        assert!(declined.committed().players[1].hand.is_empty());
    }

    #[test]
    fn suspend_is_resolved_before_the_cost_is_built() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &JUNK]);
        for stored in [false, true] {
            let mut g = Game::new();
            let mut me = inst(1, &["EX9-041"]);
            if stored {
                me.set_facedown_digivolution(vec!["T-JUNK".into()]);
            }
            g.players[0].battle.push(me);
            g.players[1].battle.push(inst(11, &["T-OL"]));
            let answers = [Answer::Iids(vec![11])];
            let ctx = Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("EX9-041".into()),
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 1 },
                When::OnPlay,
                None,
                None,
                None,
                &answers,
                0,
            );
            let crate::OutcomeData::ThenSequence { ops: first, .. } = CARD.effects[1]
                .test_run(&ctx.clone().test_activation())
                .unwrap()
            else {
                panic!("the suspend must precede the cost query");
            };
            assert!(matches!(&(first.as_slice()), [crate::OpData::Suspend {
                    iid: expected_instance_0
                }] if expected_instance_0.eq(&11)));
        }
    }

    // Inherited [All Turns][Once Per Turn]: winning a battle trashes the opponent's top security.
    #[test]
    fn winning_a_battle_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacker: ExTyrannomon (8000, inherited under a copy top so the box is live) vs a
        // suspended 3000 target.
        g.players[0].battle.push(inst(1, &["EX9-041", "EX9-041"]));
        let mut tgt = inst(10, &["T-OL"]);
        tgt.suspended = true;
        g.players[1].battle.push(tgt);
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30);
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "target deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "winner survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the inherited effect trashed the top security card"
        );
    }
}
