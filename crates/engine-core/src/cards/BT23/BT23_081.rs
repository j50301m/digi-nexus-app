//! BT23-081 Chitose Imai（今井千歳） — Tamer / Yellow / play cost 4 / [Hudie]/[CS].
//! [Effect]
//!   [Start of Your Main Phase] If you have a Digimon with the [CS] trait, gain 1 memory.
//!   [On Play] You may play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your
//!     hand without paying the cost.
//!   [All Turns] When any of your [Hudie] trait Digimon suspend, by suspending this Tamer, 1 of
//!     your opponent's Digimon gets -3000 DP for the turn.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: (no official Q&A)
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::bt23_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_081::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt23_081::PLAY_GATE;
use crate::decision::prompt::catalog::bt23_081::SUSPEND_GATE;

/// "1 play cost 5 or lower Digimon card with the [Hudie] trait" — the free-play hand target.
fn hudie_cost5_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(5)
        && crate::card_query::catalog::bt23_081::PRINTED_1.matches(&d)
}

/// `[Start of Your Main Phase]`: if you have a [CS] trait Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_081::TRAIT_EXACT_1),
        )
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[On Play]`: you may play 1 cost-5-or-lower [Hudie] Digimon card from hand for free.
fn on_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], hudie_cost5_digimon, &PLAY_GATE)
}

/// `[All Turns]` (`When::WhenSuspended`): your [Hudie] Digimon suspended → by suspending this
/// Tamer, 1 opponent Digimon gets -3000 DP for the turn.
const ON_HUDIE_SUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            m.owner == ctx.controller
                && m.facts.is_digimon
                && m.facts.matches_trait(&query::PRINTED_1)
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-4 payability: the Tamer can suspend. §15-7-5: whether the opponent has a Digimon to
        // debuff is the benefit's business — the pool is read in the continuation.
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
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let opps = ctx.all_digimons(Filter::opponent_digimon());
            if opps.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(opps, 1, 1, &DEBUFF_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ModifyDp {
                iid: target,
                delta: -3000,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-081",
    name: "今井千歳",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::HUDIE, crate::TypeTrait::CS],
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Digimon with the [CS] trait, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「CS」を持つ自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「CS」特徵的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“CS”特征的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 play cost 5 or lower Digimon card with the [Hudie] trait from your hand without paying the cost.",
                "【登場時】自分の手札から、特徴に「フーディエ」を持つ登場コスト5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，1張擁有「蝴蝶」特徵登場消耗值5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张拥有“Hudie”特征且登场费用不高于5的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your [Hudie] trait Digimon suspend, by suspending this Tamer, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【お互いのターン】特徴に「フーディエ」を持つ自分のデジモンがレストしたとき、このテイマーをレストさせることで、ターン終了まで、相手のデジモン1体をDP-3000。",
                "【雙方回合】我方擁有「蝴蝶」特徵的數碼寶貝休息時，使此馴獸師休息，在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "【双方的回合】当我方拥有“Hudie”特征的数码宝贝转换为休息状态时，可将此驯兽师转换为休息状态，直到回合结束为止，对方1只数码宝贝的DP-3000。",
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_HUDIE_SUSPEND_STAGES,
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

    static HUDIE5: CardDef = CardDef {
        number: "T-HUD5",
        name: "Hud5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
    static HUDIE6: CardDef = CardDef {
        number: "T-HUD6",
        name: "Hud6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6), // over the cost-5 cap — never offered
        traits: &[crate::TypeTrait::HUDIE],
        ..CardDef::EMPTY
    };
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
    // A p0 Main driver suspending the fixed iid 2 (the [Hudie] Digimon).
    static SUSP2: CardDef = CardDef {
        number: "T-SUSP2",
        name: "Susp2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OPP"], false));
        g.players[0].security = vec!["BT23-081".into()];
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT23-081")),
            "Chitose Imai played from security for free"
        );
    }

    // [On Play]: playing Chitose offers the free play of a cost ≤ 5 [Hudie] Digimon from hand.
    #[test]
    fn on_play_plays_hudie_cost5_free() {
        let reg = Registry::new(vec![&CARD, &HUDIE5, &HUDIE6]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT23-081".into(), "T-HUD5".into(), "T-HUD6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HUD5")),
            "the cost-5 [Hudie] played for free"
        );
        assert_eq!(
            c.memory, 1,
            "only the Tamer's own cost 4 was paid (the play is free)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HUD6"),
            "the cost-6 [Hudie] was never a candidate"
        );
    }

    // [On Play] with only an over-cost [Hudie] in hand → no candidates, no gate at all.
    #[test]
    fn on_play_no_candidate_no_gate() {
        let reg = Registry::new(vec![&CARD, &HUDIE6]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT23-081".into(), "T-HUD6".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no candidates → no prompt"
        );
        assert!(e.committed().players[0].hand.iter().any(|x| x == "T-HUD6"));
    }

    // [All Turns]: an effect suspends your [Hudie] → suspend Chitose, -3000 to 1 opponent Digimon.
    #[test]
    fn hudie_suspend_debuffs_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &HUDIE5, &OPP, &SUSP2]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-081"], false));
        g.players[0].battle.push(inst(2, &["T-HUD5"], false));
        g.players[0].battle.push(inst(3, &["T-SUSP2"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            5000 - 3000,
            "-3000 DP to the picked opponent Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Chitose suspended as the cost"
        );
    }

    // §15-7-5: with no opponent Digimon to debuff the suspend is still offered — suspending this
    // Tamer is itself worth doing.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &HUDIE5, &OPP, &SUSP2]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["BT23-081"], false));
        g.players[0].battle.push(inst(2, &["T-HUD5"], false));
        g.players[0].battle.push(inst(3, &["T-SUSP2"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with nothing to debuff");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Chitose suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // §15-7-2 fail-closed: an already-suspended Chitose can't pay — no offer.
    #[test]
    fn suspended_tamer_cannot_pay() {
        let reg = Registry::new(vec![&CARD, &HUDIE5, &OPP, &SUSP2]);
        let mut g = main_game();
        let mut tamer = inst(1, &["BT23-081"], false);
        tamer.suspended = true;
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(2, &["T-HUD5"], false));
        g.players[0].battle.push(inst(3, &["T-SUSP2"], false));
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            5000,
            "no debuff — the suspended Tamer can't pay"
        );
    }

    // [Start of Your Main Phase]: you have a [CS] Digimon → gain 1 memory; without one → nothing.
    #[test]
    fn start_of_main_needs_cs_digimon() {
        static CSMON: CardDef = CardDef {
            number: "T-CS",
            name: "CSmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CSMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-081"], false));
        g.players[0].battle.push(inst(2, &["T-CS"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            4,
            "gained 1 memory with a [CS] Digimon"
        );
        // Without a [CS] Digimon: no gain.
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-081"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "no [CS] Digimon → no gain");
    }
}
