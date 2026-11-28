//! BT7-040 Rasenmon（ラセンモン） — Yellow Digimon, Lv.6, DP 11000, play cost 11, Mega, [Beastkin], Data.
//! Digivolve: Yellow Lv.5: Cost 5.
//! Effect: When digivolving into this card from your hand, the memory cost of the digivolution is
//!         equal to the number of cards in your security stack. If you have 0 security cards, the
//!         memory cost is 1.
//!         [Main][Once Per Turn] ＜Digi-Burst up to 4＞ (Trash up to 4 of this Digimon's digivolution
//!         cards to activate the effect below.)
//!         ・1 of your opponent's Digimon gets -3000 DP for the turn for each card trashed by this
//!         card's effect.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1568, Q1569, Q1570, §16-14.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_040::BURST_COUNT;
use crate::decision::prompt::catalog::bt7_040::DP_PICK;

/// M3: the digivolve-into cost = the controller's security count, min 1 (Q1568 reductions apply on
/// top). `controller`'s security is read defensively (out-of-range player → 0 → cost 1).
fn security_count_cost(c: &PersistentCtx) -> i32 {
    let sec = c.game.security_len(c.controller) as i32;
    if sec == 0 { 1 } else { sec }
}

const MAIN_DIGI_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::DigiBurstUpTo {
        count: 4,
        prompt: &BURST_COUNT,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let k = input.paid().map_or(0, |paid| paid.applied().trashed_dv(me));
        if k == 0 {
            return Ok(Outcome::Nothing);
        }
        let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -3000 * k as i32,
            duration: Duration::ThisTurn,
        }]))
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-040",
    name: "ラセンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 5, // overridden at runtime by `dynamic_digivolve_cost`
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    dynamic_digivolve_cost: Some(security_count_cost),
    properties: &[Property::DigiBurst(4)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Main][Once Per Turn]",
            "【メイン】［ターンに1回］",
            "【主要】［每回合1次］",
            "【主要】[每回合1次]",
        )),
        text: PromptText::new(
            "[Main][Once Per Turn] ＜Digi-Burst up to 4＞ (Trash up to 4 of this Digimon's digivolution cards to activate the effect below.) ・1 of your opponent's Digimon gets -3000 DP for the turn for each card trashed by this card's effect.",
            "【メイン】［ターンに1回］≪デジバースト4枚まで≫（このデジモンの進化元を、選んで4枚まで破棄することで、以下の効果を発揮する）・このターンの間、相手のデジモン1体のDPをこの効果で破棄したカード1枚ごとに-3000する。",
            "【主要】［每回合1次］《數碼爆裂至多4張》（選擇並廢除至多4張此數碼寶貝的進化元卡，發揮以下的效果）・此回合內，每有1張因此效果而廢除的卡片，對方1隻數碼寶貝的DP值-3000。",
            "【主要】[每回合1次]《数码爆裂最多4张》（可选择并丢弃此数码宝贝的最多4张进化源，并发动以下效果）\n・本回合中，通过此效果被丢弃的卡牌每有1张，对方1只数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .clone()
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 1)
            })),
            stages: &EffectStage::By(MAIN_DIGI_BURST),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Drive a full digivolve into Rasenmon and return the memory PAID (start − end).
    fn digivolve_cost_paid(security: usize) -> i32 {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 9;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BASE"])); // Lv.5 yellow source
        g.players[0].hand = vec!["BT7-040".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 draw
        g.players[0].security = vec!["T-BASE".into(); security];
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "digivolve resolved");
        start - crate::memory_from(e.committed(), 0)
    }

    // M3: digivolving into Rasenmon from hand costs = security count (printed 5 overridden).
    #[test]
    fn dynamic_digivolve_cost_equals_security_count() {
        assert_eq!(digivolve_cost_paid(3), 3, "cost = 3 security cards");
        assert_eq!(digivolve_cost_paid(4), 4, "cost = 4 security cards");
    }

    // M3: with 0 security cards the cost is 1 (not 0).
    #[test]
    fn dynamic_digivolve_cost_zero_security_is_one() {
        assert_eq!(digivolve_cost_paid(0), 1, "0 security → cost 1");
    }

    // Full digivolve into Rasenmon (security count 2 → cost 2), then ＜Digi-Burst up to 4＞ trashing
    // 2 of its digivolution cards → ONE opponent Digimon gets -6000 DP.
    #[test]
    fn digivolve_then_digi_burst_up_to_4() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 20;
        // A 3-card stack so after digivolve there are 3 digivolution cards (T-BASE,T-BASE,T-BASE)
        // under the new Rasenmon top → up to 3 (capped to 4) burstable.
        g.players[0]
            .battle
            .push(inst(1, &["T-BASE", "T-BASE", "T-BASE"]));
        g.players[0].hand = vec!["BT7-040".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[0].security = vec!["T-BASE".into(), "T-BASE".into()]; // 2 → cost 2
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 12000 DP target
        let mut e = Engine::new(g, &reg);
        // Digivolve (single line, forced cost 2) — may still raise the line-choice mode prompt.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "digivolve resolved");
        let mem_after_digivolve = crate::memory_from(e.committed(), 0);
        assert_eq!(
            mem_after_digivolve, 4,
            "6 − 2 (security count) digivolve cost"
        );
        // Now ＜Digi-Burst up to 4＞ — trash 2 (n=2), pick the foe → -6000 DP.
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseNumber { min, max, .. } => {
                    assert_eq!((min, max), (1, 3), "1..=min(4, 3 digivolution cards)");
                    e.answer_choice(Answer::Number(2))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // The ＜Digi-Burst＞ cost now asks WHICH digivolution cards pay it.
                DecisionKind::ChooseCards { options, min, .. } => {
                    let take = (min as usize).min(options.len());
                    e.answer_choice(Answer::Indices((0..take).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            12000 - 6000,
            "-3000 × 2 cards trashed"
        );
        let rasen = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("rasen");
        assert_eq!(
            rasen.stack().len(),
            2,
            "3-stack digivolved (4) then 2 trashed = top + 1 under"
        );
    }

    /// BT9-109's printed shape, reduced to what the checkpoint reads: while buried, it bars an
    /// effect from trashing a card of its own name out of the stack it sits in.
    static SHIELD: CardDef = CardDef {
        number: "T-SHIELD",
        name: "Shieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("Shieldmon") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn protected_sources_are_visible_but_cannot_pay_the_declared_burst() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE, &SHIELD]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["T-SHIELD", "T-BASE", "T-BASE", "BT7-040"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseNumber { min: 1, max: 2, .. }
        ));
        assert_eq!(
            e.answer_choice(Answer::Number(3)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision().unwrap().prompt.untrashable_options, vec![0]);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        let mut result = e.answer_choice(Answer::Indices(vec![1, 2]));
        if result == StepResult::AwaitDecision {
            result = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-SHIELD", "BT7-040"]
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 6000);
    }

    // The floor of the same rule: every digivolution card is protected, so nothing is trashed —
    // there is no reduction to apply and no target to ask for.
    #[test]
    fn a_burst_that_trashes_nothing_asks_for_no_target() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE, &SHIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SHIELD", "BT7-040"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut dp_picks = 0;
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
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseCards { options, min, .. } => {
                    let take = (min as usize).min(options.len());
                    e.answer_choice(Answer::Indices((0..take).collect()))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    dp_picks += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(dp_picks, 0, "nothing was trashed, so no target is offered");
        assert_eq!(crate::effective_dp(c, &reg, 10), 12000);
    }
}
