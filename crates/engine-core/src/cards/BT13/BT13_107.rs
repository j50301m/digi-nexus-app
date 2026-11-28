//! BT13-107 Vulcan Crusher（ヴォルケンクラッツァー） — Option / Green / play 4
//! [Effect]
//!   [Main] Choose 1 of your Digimon. Return 1 of your opponent's suspended Digimon with DP less than
//!     or equal to that Digimon to the hand. Then, by returning the top card of one of your
//!     [Leopardmon: Leopard Mode] to the hand, unsuspend all of your Digimon.
//! [Inherited] (none)
//! [Security] [Security] Suspend 1 of your opponent's Digimon. Then, add this card to the hand.
//! Q&A: Q2359 a [Leopardmon: Leopard Mode] with NO digivolution cards CANNOT have "the top card"
//!   returned (a card with no under-cards has nothing stacked under it) — so we gate the unsuspend
//!   cost on `stack.len() >= 2`. Q2360 a Leopardmon:LM with only a Lv.2 Digi-Egg under it CAN return
//!   its top; the egg-only remnant is then trashed by the rules (no DP).
//!
//! References: §17.

use crate::card_query::catalog::bt13_107 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_107::CHOOSE_PICK;
use crate::decision::prompt::catalog::bt13_107::RETURN_OPP_PICK;
use crate::decision::prompt::catalog::bt13_107::SEC_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt13_107::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt13_107::UNSUSPEND_HOST_PICK;

/// Your battle-area [Leopardmon: Leopard Mode] WITH digivolution cards (Q2359 — can return its top).
fn leopardmon_lm_with_under(ctx: &Ctx) -> Vec<Iid> {
    let me = ctx.controller;
    {
        ctx.game
            .battle(me)
            .filter(|inst| {
                common::digivolution_card_count(ctx.game, inst.iid()) >= 1
                    && top_card_def(ctx.game, ctx.registry, inst.iid())
                        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
            })
            .map(|inst| inst.iid())
            .collect()
    }
}

static MAIN_VULCAN_CRUSHER_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // "Choose 1 of your Digimon." — its effective DP is the return cap.
        let Some(mine) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &CHOOSE_PICK)?
        else {
            return Ok(vec![]);
        };
        let cap = ctx.dp(&mine);
        // "Return 1 of your opponent's SUSPENDED Digimon with DP ≤ that Digimon to the hand."
        let targets = ctx.all_digimons(Filter::opponent_digimon().suspended(true).max_dp(cap));
        if !targets.is_empty()
            && let Some(t) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &RETURN_OPP_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::ReturnToHand { iid: t });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::ReturnTopToHand {
            host: CostPlacementHost::Field {
                candidates: leopardmon_lm_with_under,
                prompt: &UNSUSPEND_HOST_PICK,
                auto_single: false,
            },
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2: once paid, unsuspend ALL of your Digimon (mass, no pick) — INCLUDING the
            // de-formed host (it survives; an egg-only remnant is harmlessly unsuspended before the
            // §17 rule check trashes it).
            Ok(ops_or_nothing(
                Simultaneous::Unsuspend {
                    targets: ctx.all_digimons(Filter::your_digimon()),
                }
                .into_ops(),
            ))
        }),
    }),
};

fn security_suspend_then_add(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend 1 of your opponent's Digimon."
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: t });
    }
    // "Then, add this card to the hand."
    if ops.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]));
    }
    Ok(Outcome::then_sequence(
        ops,
        just(vec![Op::ReturnThisSecurityCard]),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-107",
    name: "ヴォルケンクラッツァー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Suspend 1 of your opponent's Digimon. Then, add this card to the hand.",
                "【セキュリティ】相手のデジモン1体をレストさせる。その後、このカードを手札に加える。",
                "【安全區】使對方1隻數碼寶貝休息。之後，將這張卡片加入手牌。",
                "【安防】将对方的1只数码宝贝转换为休息状态。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose 1 of your Digimon. Return 1 of your opponent's suspended Digimon with DP less than or equal to that Digimon to the hand. Then, by returning the top card of one of your [Leopardmon: Leopard Mode] to the hand, unsuspend all of your Digimon.",
                "【メイン】自分のデジモン1体を選ぶ。そのデジモンのDP以下のレスト状態の相手のデジモン1体を手札に戻す。その後、自分の「ドゥフトモン:レオパルドモード」に重ねられているカードを上から1枚手札に戻すことで、自分のデジモン全てをアクティブにする。",
                "【主要】選擇我方1隻數碼寶貝。將對方1隻DP值低於等於該數碼寶貝休息狀態的數碼寶貝放回手牌。之後，將1張疊放在我方「芳香獸：豹型態」上面的卡片放回手牌，並將我方數碼寶貝全體置為活動狀態。",
                "【主要】选择我方的1只数码宝贝。将对方1只DP不高于该数码宝贝DP且处于休息状态的数码宝贝放回到其手牌中。此后，可将重叠在我方“芳香兽：豹式形态”最上方的1张卡牌放回到手牌中，并将我方的所有数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_VULCAN_CRUSHER_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_suspend_then_add(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LMLM: CardDef = CardDef {
        number: "T-LMLM",
        name: "ドゥフトモン：レオパルドモード",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn suspended_inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    // [Main]: choose your 9000-DP Digimon → return a suspended 5000-DP opp Digimon; then return the
    // top of a Leopardmon:LM (with under-cards) → unsuspend all yours.
    #[test]
    fn main_returns_opp_then_unsuspends_via_lm() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &LMLM, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-BIG"])); // the "choose 1 of your Digimon" (9000 cap)
        let mut lm = suspended_inst(2, &["T-UND", "T-LMLM"]); // an LM with an under-card, suspended
        lm.suspended = true;
        g.players[0].battle.push(lm);
        g.players[0].hand = vec!["BT13-107".into()];
        g.players[1].battle.push(suspended_inst(10, &["T-SMALL"])); // suspended 5000 ≤ 9000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // choose-your-Digimon (iid 1) → return-opp (iid 10) → LM host (iid 2).
                    let pick = if options.contains(&1) {
                        1
                    } else if options.contains(&10) {
                        10
                    } else {
                        2
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[1].hand.iter().any(|c| c == "T-SMALL"),
                        "the opponent return is complete before the Leopardmon cost"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent suspended Digimon returned"
        );
        // GG6: the LM DE-FORMS — iid 2 SURVIVES, its top is now the under-card (T-UND, a live Lv.5),
        // and the LM top (T-LMLM) is in the hand.
        let lm = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("LM de-formed, still on field");
        assert_eq!(
            lm.stack(),
            vec!["T-UND".to_string()],
            "the LM top left, the under-card became the top"
        );
        assert!(!lm.suspended, "the de-formed host was unsuspended too");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LMLM"),
            "the LM top went to the hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "all your Digimon unsuspended"
        );
    }

    // [Main]: a Leopardmon:LM with NO under-cards → its top can't be returned (Q2359): the unsuspend
    // cost is unpayable, so no question is asked for it.
    #[test]
    fn lm_without_under_cards_cannot_pay_unsuspend() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL, &LMLM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-BIG"]));
        g.players[0].battle.push(suspended_inst(2, &["T-LMLM"])); // LM with NO under-cards
        g.players[0].hand = vec!["BT13-107".into()];
        g.players[1].battle.push(suspended_inst(10, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_unsuspend_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            if matches!(d.kind, DecisionKind::YesNo) {
                saw_unsuspend_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&1) { 1 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !saw_unsuspend_gate,
            "no LM with under-cards → the unsuspend cost is never offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the LM stayed suspended (unsuspend never happened)"
        );
    }

    // [Security]: suspend an opp Digimon, then add this card to the hand.
    #[test]
    fn security_suspends_and_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-SMALL"])); // p1 attacker (p0's opponent)
        g.players[0].security = vec!["BT13-107".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "opp suspended"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT13-107"),
            "Vulcan Crusher added to hand"
        );
    }
}
