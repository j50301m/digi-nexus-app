//! BT21-081 Owen Dreadnought（オーウェン・ドレッドノート） — Tamer / Red / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [End of Your Turn] By suspending this Tamer, 1 of your Digimon with the [Reptile] or [Dragonkin]
//!     trait gains ＜Piercing＞ for the turn. Then, that Digimon attacks.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4593 — the Digimon given ＜Piercing＞ by the [End of Your Turn] effect MUST attack if possible
//!   (not "may"). Q4594 — with two copies of Owen, only the first's attack resolves; a second attack
//!   can't be declared during an attack (the second copy's effect can't produce another attack).
//!
//! - effect[0] `[Start of Your Main Phase]` (turn-player-only): gain 1 memory if the opponent has a
//!   field Digimon.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_081::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_081::TARGET_PICK;

fn reptile_or_dragonkin(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt21_081::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_081::TRAIT_EXACT_2.matches(&d)
}

/// The [Reptile]/[Dragonkin] Digimon that could take the ＜Piercing＞ + attack.
fn piercing_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| reptile_or_dragonkin(&d))
        })
        .collect()
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if ctx.all_digimons(Filter::opponent_digimon()).is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const END_OF_YOUR_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [End of YOUR Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4 "by suspending this Tamer" (optional; fail-closed when suspended / restricted).
        // §15-7-5: whether you field a [Reptile]/[Dragonkin] Digimon is the benefit's business and is
        // read in the continuation.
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
            // §15-8-3-7: the target is chosen on the board the cost left behind.
            let Some(target) = ctx
                .pick_from_iids_prompt(piercing_targets(ctx), 1, 1, &TARGET_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Piercing,
                    duration: Duration::ThisTurn,
                },
                // Q4593: the follow-up attack is MANDATORY (must attack if possible).
                Op::ForceAttack {
                    attacker: target,
                    end_of_turn: true,
                    suspend: true,
                    digimon_only: false,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-081",
    name: "オーウェン・ドレッドノート",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, 1 of your Digimon with the [Reptile] or [Dragonkin] trait gains ＜Piercing＞ for the turn. Then, that Digimon attacks.",
                "【自分のターン終了時】このテイマーをレストさせることで、ターン終了まで、特徴に「爬虫類型」/「竜人型」を持つ自分のデジモン1体は≪貫通≫を得る。その後、そのデジモンでアタックする。",
                "【我方回合結束時】使此馴獸師休息，在回合結束前，我方1隻擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝獲得《貫通》。之後，使用該數碼寶貝進行攻擊。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，直到回合结束为止，我方1只拥有“爬虫类型”/“龙人型”特征的数码宝贝获得《贯通》效果。此后，用该数码宝贝进行攻击。",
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
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_YOUR_TURN_STAGES,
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
    use crate::sim::Reader;

    // A Lv.5 Digimon of each colour the fabricated line used to name — neither has a real path
    // into Owen (the card prints no digivolution condition at all).
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A [Reptile] Digimon that can attack.
    static REPT: CardDef = CardDef {
        number: "T-REPT",
        name: "Reptmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::REPTILE],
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

    // This Tamer prints NO digivolution condition — a plain play-cost-3 card,
    // playable from hand like any other. Regression for the fabricated "Green/Black Lv.5: Cost 0"
    // digivolve line + inflated `play_cost: Some(12)` that a prior authoring pass invented.
    #[test]
    fn plays_from_hand_for_its_real_cost_of_3() {
        assert_eq!(CARD.digivolve.len(), 0, "no printed digivolution condition");
        assert_eq!(CARD.play_cost, 3, "the real printed play cost");
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT21-081".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "plays straight from hand for cost 3, no decision to resolve"
        );
        let c = e.committed();
        assert_eq!(c.memory, 0, "paid the real cost of 3 (3 − 3 = 0)");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-081")),
            "entered the battle area by a normal play"
        );
    }

    // No Lv.5 source of any colour can "digivolve" into this Tamer — there was never a printed
    // line to satisfy, so nothing is offered.
    #[test]
    fn no_source_of_any_colour_offers_a_digivolve_path() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &BLACK5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].battle.push(inst(2, &["T-B5"], false));
        g.players[0].hand = vec!["BT21-081".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a green Lv.5 source has no line to digivolve into this Tamer"
        );
        assert!(
            !reader.can_digivolve(0, 0, 2),
            "a black Lv.5 source has no line to digivolve into this Tamer either"
        );
    }

    // [Start of Your Main Phase]: opponent has a Digimon → gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires StartOf(Main)
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-081"], false));
        g.players[1].battle.push(inst(2, &["T-PLAIN"], false));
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

    // [Security]: play Owen for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec![SecCard::down("BT21-081".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-081")),
            "Owen played from security for free"
        );
    }

    // §15-7-5: with no [Reptile]/[Dragonkin] Digimon to buff, the suspend gate is still offered and
    // saying yes really suspends Owen.
    #[test]
    fn the_suspend_gate_is_offered_with_no_reptile_or_dragonkin() {
        let reg = Registry::new(vec![&CARD, &REPT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-081"], false));
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false)); // neither [Reptile] nor [Dragonkin]
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "nobody attacked (no eligible Digimon)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [End of Your Turn]: suspend Owen → a [Reptile] Digimon gains ＜Piercing＞ and attacks.
    #[test]
    fn end_of_turn_grants_piercing_and_attacks() {
        let reg = Registry::new(vec![&CARD, &REPT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-081"], false)); // Owen (unsuspended)
        g.players[0].battle.push(inst(2, &["T-REPT"], false)); // a [Reptile] attacker
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        // Pass to reach the end of the turn (fires [End of Your Turn]).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut granted = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    granted = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            granted,
            "the [Reptile] Digimon was chosen for ＜Piercing＞ + attack"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Owen suspended as the cost"
        );
    }
}
