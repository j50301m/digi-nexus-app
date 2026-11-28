//! EX5-029 Reppamon（レッパモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Champion / Vaccine / [Holy Beast].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Effect]
//!   [When Attacking] By trashing the top card of your security stack, for the turn, when one of your
//!     Digimon would next digivolve, reduce the digivolution cost by 2.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If there're 6 or fewer total cards in both players' security
//!     stacks, 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//!
//! - effect[0] `[When Attacking]`: an OPTIONAL §15-7 "by trashing the top of your security" cost
//!   (JA「〜することで」= a player-choice cost → labeled yes/no gate,). Unpayable with an
//!   EMPTY security stack (§15-7-2) ⇒ not offered. On yes: `Op::TrashSecurityTop{ n: 1 }` (cost),
//!   then `Op::AddNextDigivolveDiscount{ delta: 2 }` — the ST12-15 ＜Delay＞ one-shot: "the next time
//!   one of your Digimon would digivolve this turn, reduce the digivolution cost by 2" (applied in
//!   `Sim::digivolve_costs`, floored at 0, consumed by the next standard digivolve, reset at turn
//!   end). Not gated on a digivolve being currently possible — the discount is a turn-long one-shot.
//! - inherited `[When Attacking][Once Per Turn]`: the ≤6-total-security gate (both players' stacks,
//!   read live), then a MANDATORY pick of 1 opponent Digimon → -2000 DP for the turn
//!   (`Op::ModifyDp{ThisTurn}`); skipped when the opponent has no Digimon. Same box as EX5-028's
//!   inherited (whole-card ownership — not centralised to avoid parallel-authoring conflict).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_029::COST_GATE;
use crate::decision::prompt::catalog::ex5_029::DEBUFF_PICK;

/// "6 or fewer total cards in BOTH players' security stacks" — read live, out-of-range safe.
fn total_security(ctx: &Ctx) -> usize {
    (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum::<usize>()
}

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let p = ctx.controller;

        let has_security = ctx.game.security_len(p) > 0;
        if !has_security {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|_ctx, _| {
            Ok(Outcome::Sequence(vec![Op::AddNextDigivolveDiscount {
                delta: 2,
            }]))
        }),
    }),
};

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    if total_security(ctx) > 6 {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000,
            duration: Duration::ThisTurn,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX5-029",
    name: "レッパモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing the top card of your security stack, for the turn, when one of your Digimon would next digivolve, reduce the digivolution cost by 2.",
                "【アタック時】自分のセキュリティを上から1枚破棄することで、ターン終了まで、次に自分のデジモンが進化するとき、支払う進化コスト-2。",
                "【攻擊時】從我方安全區最上面廢除1張卡片，在回合結束前，我方要進化數碼寶貝時，耗費進化消耗值-2。",
                "【攻击时】可丢弃我方安防区最上方的1张卡牌，直到回合结束为止，当下次我方的数码宝贝将要进化时，需支付的进化费用-2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If there're 6 or fewer total cards in both players' security stacks, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】［ターンに1回］お互いのセキュリティ合計が6枚以下なら、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］若雙方安全區卡片合計6張以下，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]若双方的安防卡牌合计不多于6张，则直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 hand target whose printed line accepts a Lv.4 Yellow source (cost 4).
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard {
            card: (card.to_string()).into(),
            faceup: false,
        }
    }

    // [When Attacking]: pay 1 security to bank a -2 next-digivolve discount; a subsequent digivolve
    // of a Lv.5 (cost 4) then costs 4 − 2 = 2. Revert-proof: without AddNextDigivolveDiscount the
    // digivolve would cost the full 4.
    #[test]
    fn discounts_next_digivolve_by_two() {
        let reg = Registry::new(vec![&CARD, &LV5, &BASE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        // Attacker = Reppamon over a base (so it can attack the player).
        let mut atk = inst(1, &["T-BASE", "EX5-029"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-LV5".into()];
        g.players[0].security = vec![sec("T-BASE"), sec("T-BASE")];
        g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into()]; // §8-1-3 draw
        // A weak security Digimon so Reppamon (4000) survives the §13-1-8-3 battle and can digivolve.
        g.players[1].security = vec![sec("T-BASE")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            e.committed().players[0].security.len(),
            1,
            "1 security trashed as cost"
        );
        // Now digivolve Reppamon into the Lv.5: cost 4 − 2 = 2 (discount consumed).
        let before = e.committed().memory;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            before - 2,
            "digivolve cost 4 reduced to 2"
        );
    }

    // Empty security: the [When Attacking] cost is unpayable ⇒ no gate offered.
    #[test]
    fn no_offer_with_empty_security() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        let mut atk = inst(1, &["T-BASE", "EX5-029"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].security = vec![]; // empty
        g.players[1].security = vec![sec("T-FOE")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("empty security ⇒ no cost gate should be offered");
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
    }

    // Inherited [When Attacking] with ≤6 total security: debuff 1 opponent Digimon by 2000.
    #[test]
    fn inherited_debuffs_when_low_security() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Attacker = Ultimate over Reppamon (Reppamon's inherited box live).
        let mut atk = inst(1, &["EX5-029", "T-FOE"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].security = vec![sec("T-BASE"); 2];
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        g.players[1].security = vec![sec("T-BASE"); 2]; // 4 total ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // effect[0] (Reppamon's own [When Attacking]) is inherited-only here (buried), so the
                // only pause is the inherited debuff pick.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 5),
            3000,
            "5000 − 2000 debuff"
        );
    }
}
