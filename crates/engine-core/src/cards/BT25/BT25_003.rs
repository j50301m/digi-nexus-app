//! BT25-003 Frimon（フリモン） — Digi-Egg / Yellow / Lv.2 / In-Training / [Lesser]/[Glowing Dawn]/[BEATBREAK].
//! Effect: (none)
//! Inherited: [When Attacking] [Once Per Turn] By trashing your top security card, this Digimon
//!            may digivolve into a [Glowing Dawn] trait card in the hand with the cost reduced
//!            by 1.
//! Security: (none)
//! JA: 【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄することで、このデジモンを手札の
//!     特徴「グローイングドーン」を持つカードに支払うコスト-1で進化できる。
//! Q&A: none available (official Q&A site down at authoring time).
//!
//! References: Q6255, §15-14-1, §15-7-2, §15-7-5, §8-1-3, §8-1-2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_003::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_003::DIGIVOLVE_PICK;

/// Hand [Glowing Dawn] cards the host can digivolve into (dedupe by id — `Op::BlastDigivolve`
/// takes the first hand copy of `into` anyway). A host that can't digivolve (§15-1-3) simply has
/// no candidate.
fn digivolve_targets(ctx: &Ctx, host: Iid) -> Vec<usize> {
    if ctx.restricted(&host, Restriction::Digivolve) {
        return Vec::new();
    }
    let mut cands: Vec<usize> = Vec::new();
    for i in ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| {
        crate::card_query::catalog::bt25_003::TRAIT_EXACT_1.matches(&d)
    }) {
        cands.push(i);
    }
    cands
}

/// Inherited `[When Attacking][OPT]`: by trashing your top security card, the host may
/// digivolve into a [Glowing Dawn] hand card at −1 digivolution cost.
const INHERITED_WHEN_ATTACKING_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Attacking { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // "this Digimon" (the carrier) is the attacker
        }
        let p = ctx.controller;
        if ctx.game.security_len(p) == 0 {
            return false; // §15-7-2: the cost must be payable
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(host) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = digivolve_targets(ctx, host.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // 「進化できる」: the digivolution may still be declined once the cost is paid (Q6255
            // for the same 「〜することで、〜できる」 shape).
            let Some(into) = ctx
                .pick_from_cards_prompt(
                    cands
                        .iter()
                        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                        .collect(),
                    0,
                    1,
                    &DIGIVOLVE_PICK,
                )?
                .first()
                .and_then(|&pick| cands.get(pick).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
                target: host,
                hand_index: into,
                payment: Payment::PrintedCost { discount: 1 },
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-003",
    name: "フリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[
        crate::TypeTrait::LESSER,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターン1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] By trashing your top security card, this Digimon may digivolve into a [Glowing Dawn] trait card in the hand with the cost reduced by 1.",
            "【アタック時】[ターン1回]自分のセキュリティを上から1枚破棄することで、このデジモンを手札の特徴「グローイングドーン」を持つカードに支払うコスト-1で進化できる。",
            "【攻擊時】［每回合1次］從我方安全區最上面廢除1張卡片，此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「灼熱黎明」特徵的卡片。",
            "【攻击时】[每回合1次]可丢弃我方安防区最上方的1张卡牌，并可以将此数码宝贝以需支付的费用-1进化成手牌中拥有“光辉黎明”特征的卡牌。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            stages: &INHERITED_WHEN_ATTACKING_DIGIVOLVE_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST3: CardDef = CardDef {
        number: "T-H3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Glowing Dawn] target: digivolves from a yellow Lv.3 for cost 3 (→ −1 = 2).
    static GD4: CardDef = CardDef {
        number: "T-GD4",
        name: "Glowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base(own_security: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT25-003", "T-H3"])); // attacker, Frimon buried
        g.players[0].hand = vec!["T-GD4".into()];
        g.players[0].deck = vec!["T-SEC".into(); 3];
        g.players[0].security = (0..own_security)
            .map(|_| SecCard::down("T-SEC".into()))
            .collect();
        g.players[1].security = vec![SecCard::down("T-SEC".into())];
        g.players[1].deck = vec!["T-SEC".into(); 3];
        g
    }

    fn drive(e: &mut Engine, mut r: StepResult, yes: bool) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo | DecisionKind::Confirm) => {
                    e.answer_choice(Answer::Bool(yes))
                }
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        r
    }

    // Attack → pay (trash own top security) → digivolve into the [Glowing Dawn] hand card at
    // cost 3 − 1 = 2, mid-attack (the attack then finishes against security).
    #[test]
    fn digivolves_at_discount_by_trashing_own_security() {
        let reg = Registry::new(vec![&CARD, &HOST3, &GD4, &SEC]);
        let mut e = Engine::new(base(1), &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r, true), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-GD4"),
            "digivolved into the [Glowing Dawn] hand card mid-attack"
        );
        assert_eq!(
            c.players[0].security.len(),
            0,
            "own top security trashed as the cost"
        );
        assert_eq!(c.memory, 6, "digivolution cost 3 − 1 = 2 paid");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "hand: used the target, drew the §8-1-3 bonus"
        );
    }

    // Declining the gate: nothing paid, nothing digivolved (and the OPT is not burned).
    #[test]
    fn declining_leaves_everything_intact() {
        let reg = Registry::new(vec![&CARD, &HOST3, &GD4, &SEC]);
        let mut e = Engine::new(base(1), &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(drive(&mut e, r, false), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-H3"),
            "no digivolve"
        );
        assert_eq!(c.players[0].security.len(), 1, "security intact");
        assert_eq!(c.memory, 8, "nothing paid");
    }

    // §15-7-4/-5: no [Glowing Dawn] card in hand → the gate is still offered; answering yes
    // really trashes the top security card and the digivolve is simply skipped.
    #[test]
    fn the_digivolve_gate_is_offered_with_no_hand_target() {
        let reg = Registry::new(vec![&CARD, &HOST3, &GD4, &SEC]);
        let mut g = base(1);
        g.players[0].hand = vec!["T-SEC".into()]; // no [Glowing Dawn] card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE)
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
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate was offered with no hand target");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            0,
            "the cost was really paid — the top security card was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-H3"),
            "no digivolve happened"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // §15-7-5: a `Restriction::Digivolve` on the host forbids the DIGIVOLVE, not the security
    // trash — the gate is still offered, and answering yes really trashes the top security card
    // while the digivolve half finds no candidate.
    #[test]
    fn the_digivolve_gate_is_offered_under_a_digivolve_restriction() {
        let reg = Registry::new(vec![&CARD, &HOST3, &GD4, &SEC]);
        let mut g = base(1);
        if let Some(host) = g.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            host.buffs_mut().push(Buff::rule(
                BuffKind::Restrict(Restriction::Digivolve),
                crate::DurationData::Permanent,
            ));
        }
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DIGIVOLVE_GATE)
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
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the gate was offered under the restriction");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            0,
            "the cost was really paid — the top security card was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-H3"),
            "the restriction kept the digivolve from happening"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GD4".to_string()),
            "the [Glowing Dawn] card stayed in hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // §15-7-2: with NO security card the cost is unpayable — the gate is never offered.
    #[test]
    fn no_security_means_no_offer() {
        let reg = Registry::new(vec![&CARD, &HOST3, &GD4, &SEC]);
        let mut e = Engine::new(base(0), &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // Any pause here would be the security battle only — answer "no" throughout.
        assert_eq!(drive(&mut e, r, false), StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-H3"),
            "no digivolve"
        );
        assert_eq!(c.memory, 8, "nothing paid");
    }

    // 「進化できる」: once the security card is trashed the digivolution may still be declined;
    // the cost stays paid and the [Once Per Turn] use is spent.
    #[test]
    fn paying_then_declining_the_digivolve_keeps_the_cost_paid() {
        let reg = Registry::new(vec![&CARD, &HOST3, &GD4, &SEC]);
        let mut e = Engine::new(base(1), &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut declined = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::YesNo | DecisionKind::Confirm) => {
                    e.answer_choice(Answer::Bool(true))
                }
                Some(DecisionKind::ChooseCards { min, .. })
                    if label.as_ref() == Some(&DIGIVOLVE_PICK) =>
                {
                    assert_eq!(min, 0, "the digivolution is optional after the cost");
                    declined = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(declined, "the digivolve pick was offered after the cost");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 0, "the cost stays paid");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-H3"),
            "no digivolution happened"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-GD4".to_string()],
            "the hand is untouched"
        );
    }
}
