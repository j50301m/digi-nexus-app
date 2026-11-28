//! EX5-057 Labramon（ラブラモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Beast].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card in your hand, you may return 1 Digimon card with the [Dark Animal]
//!     or [Shaman] trait from your trash to the hand.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When an effect plays one of your Digimon, gain 1 memory.
//! [Security] (none)
//!
//! - effect[0] `[On Play]`: optionally pay by choosing 1 hand card to trash, then choose 0..1
//!   [Dark Animal]/[Shaman] Digimon from the current trash to return. The cost card is eligible;
//!   an empty return choice keeps the paid cost.
//! - inherited `[Your Turn][OPT]` `When::WhenPlayedByEffect` scoped to OWN side
//!   (`event.player == controller`): gain 1 memory. Live while Labramon is a digivolution card;
//!   engine-keyed `[Once Per Turn]`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_057::RETURN_GATE;
use crate::decision::prompt::catalog::ex5_057::RETURN_PICK;
use crate::decision::prompt::catalog::ex5_057::TRASH_PICK;

/// A [Dark Animal]/[Shaman] Digimon card (the return target).
fn dark_animal_or_shaman_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex5_057::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex5_057::TRAIT_EXACT_2.matches(&d))
}

/// The [Dark Animal]/[Shaman] Digimon cards in your trash, with their trash indices.
fn return_targets(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(dark_animal_or_shaman_digimon)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[On Play]`: by trashing 1 hand card, you may return 1 [Dark Animal]/[Shaman] Digimon from trash
/// to hand.
const ON_PLAY_TRASH_THEN_RETURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let mut ops: Vec<Op> = Vec::new();
            // §15-8-3-7 / Q3663: the return list is read on the trash the cost left behind, so the
            // card it just trashed is an ordinary candidate at its real index.
            let cands = return_targets(ctx);
            if !cands.is_empty() {
                let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
                if let Some((idx, _)) = ctx
                    .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                    .first()
                    .and_then(|&j| cands.get(j))
                {
                    ops.push(Op::MoveToHand {
                        player: p,
                        zone: CardZone::Trash,
                        indices: vec![*idx],
                    });
                }
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

/// Inherited `[Your Turn][OPT]` `When::WhenPlayedByEffect` (OWN side): gain 1 memory.
fn inherited_own_played_by_effect(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts { player, .. } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR Digimon"
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-057",
    name: "ラブラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect plays one of your Digimon, gain 1 memory.",
                "【自分のターン】［ターンに1回］効果で自分のデジモンが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方數碼寶貝因效果登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的数码宝贝因效果而登场时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card in your hand, you may return 1 Digimon card with the [Dark Animal] or [Shaman] trait from your trash to the hand.",
                "【登場時】自分の手札を1枚破棄することで、自分のトラッシュから、特徴に「魔獣型」/「神人型」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】廢除我方手牌1張，並從我方廢卡區中，可將1張擁有「魔獸型」/「神人型」特徵的數碼寶貝卡放回手牌。",
                "【登场时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张拥有“魔兽型”/“神人型”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_TRASH_THEN_RETURN_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_own_played_by_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Animal] Digimon (a valid return target).
    static DOBER: CardDef = CardDef {
        number: "T-DOB",
        name: "ドーベルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SUMMONED: CardDef = CardDef {
        number: "T-SUM",
        name: "Summonedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash 1 hand card (cost) → return a [Dark Animal] Digimon from trash to hand.
    // Revert-proof: declining the gate returns nothing (the Dobermon stays in the trash).
    #[test]
    fn on_play_returns_dark_animal_from_trash() {
        let reg = Registry::new(vec![&CARD, &DOBER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-057".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-DOB".into()];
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DOB".to_string()),
            "returned the [Dark Animal] to hand"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DOB".to_string()),
            "it left the trash"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the cost card was trashed"
        );
    }

    // Declining the gate: no cost paid, nothing returned.
    #[test]
    fn declining_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &DOBER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-057".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-DOB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DOB".to_string()),
            "declined → Dobermon stayed in trash"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "declined → no cost paid"
        );
    }

    #[test]
    fn paid_cost_can_decline_return_benefit() {
        let reg = Registry::new(vec![&CARD, &DOBER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-057".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-DOB".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_paid_pause = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards {
                    min: 0,
                    max: 1,
                    options,
                    ..
                } => {
                    assert_eq!(d.prompt.label.as_ref(), Some(RETURN_PICK.text()));
                    assert_eq!(options, vec!["T-DOB".to_string()]);
                    saw_paid_pause = true;
                    assert!(
                        e.game().players[0]
                            .trash
                            .iter()
                            .any(|card| card.number() == &"T-FILL".to_string())
                    );
                    assert!(e.game().players[0].hand.is_empty());
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_paid_pause);
        let c = e.committed();
        assert!(c.players[0].hand.is_empty());
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string())
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DOB".to_string())
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DOB".to_string())
        );
    }

    // §15-7-5: an empty return pool does not hide the gate — the cost is payable, so the offer
    // stands, and accepting it pays the cost with nothing to return.
    #[test]
    fn the_gate_is_offered_with_nothing_to_return() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-057".into(), "T-FILL".into()];
        // Empty trash: nothing to return even after the cost lands there (Fillmon has no trait).
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                    == Some(&RETURN_GATE)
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
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate was offered with an empty return pool");
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the cost really was paid and nothing came back"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "nothing was returned to hand: {:?}",
            c.players[0].hand
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid in full — only the benefit had no candidate"
        );
    }

    // Inherited [Your Turn][OPT]: on YOUR turn, an effect plays one of YOUR Digimon → gain 1 memory.
    #[test]
    fn inherited_gains_memory_on_own_effect_play() {
        fn own_summon(ctx: &Ctx) -> RunResult {
            let p = ctx.controller;
            match ctx.game.trash(p).iter().position(|c| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
            }) {
                Some(i) => Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlayCardFromZone {
                        player: p,
                        zone: Zone::Trash,
                        index: i,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        then_grant: None,
                        enters_suspended: false,
                    },
                ])),
                None => Ok(crate::OutcomeData::Nothing),
            }
        }
        static SUMMON: CardDef = CardDef {
            number: "T-SUMMON",
            name: "Summoner",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| own_summon(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &SUMMONED, &SUMMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX5-057", "T-HOST"])); // Labramon buried under a host
        g.players[0].hand = vec!["T-SUMMON".into()];
        g.players[0].trash = vec!["T-SUM".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "gained 1 memory (your own effect played one of your Digimon)"
        );
    }
}
