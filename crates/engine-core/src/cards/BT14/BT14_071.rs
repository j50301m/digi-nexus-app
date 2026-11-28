//! BT14-071 Loogamon（ルガモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / digivolve Purple 0 from Lv.2.
//! Traits: Dark Animal / X Antibody / SoC · Form Rookie · Attribute Virus
//! [Effect] [Start of Your Main Phase] By placing 1 [Eiji Nagasumi] from your hand or trash as this
//!   Digimon's bottom digivolution card, gain 1 memory.
//! [Inherited] [Your Turn][Once Per Turn] When you play a card with the [Dark Animal] or [SoC] trait,
//!   gain 1 memory.
//! [Security] (none)
//!
//! References: §15-7.

use crate::card_query::catalog::bt14_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_071::PLACE_GATE;
use crate::decision::prompt::catalog::bt14_071::PLACE_PICK;

/// "a card with the [Dark Animal] or [SoC] trait".
fn dark_animal_or_soc(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt14_071::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_071::TRAIT_EXACT_2.matches(&d)
}

/// "1 [Eiji Nagasumi]" — by name (alias-aware).
fn is_eiji(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

static START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: is_eiji,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }
    }),
});

/// Inherited `[Your Turn][Once Per Turn]` — when you play a [Dark Animal]/[SoC] card → +1 memory.
fn inherited_on_play_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| dark_animal_or_soc(&d))
        {
            return false;
        }
        true
    })
}

fn inherited_on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-071",
    name: "ルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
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
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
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
                "[Start of Your Main Phase] By placing 1 [Eiji Nagasumi] from your hand or trash as this Digimon's bottom digivolution card, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札かトラッシュから、「永住瑛士」1枚をこのデジモンの進化元の下に置くことで、メモリー+1。",
                "【我方主要階段開始時】從我方的手牌或廢卡區中，將1張「永住瑛士」放置在此數碼寶貝的進化元最下面，記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌或废弃区中，将1张“永住瑛士”置于此数码宝贝的进化源最下方，并使内存值+1。",
            ),
        },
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
                "[Your Turn][Once Per Turn] When you play a card with the [Dark Animal] or [SoC] trait, gain 1 memory.",
                "【自分のターン】［ターンに1回］特徴に「魔獣型」/「SoC」を持つ自分のカードが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方擁有「魔獸型」/「SoC」特徵的卡片登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方拥有“魔兽型”/“SoC”特征的卡牌登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(inherited_on_play_trigger)),
                run: |ctx| inherited_on_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EIJI: CardDef = CardDef {
        number: "BT14-087",
        name: "永住瑛士",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: place Eiji from hand under Loogamon → +1 memory.
    #[test]
    fn start_of_main_places_eiji_from_hand_gains_memory() {
        let reg = Registry::new(vec![&CARD, &EIJI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-071"]));
        g.players[0].hand = vec!["BT14-087".into()];
        let mut e = Engine::new(g, &reg);
        // Advance the phase to reach the start of the Main phase (StartOf(Main) fires).
        let mut r = e.act(Action::AdvancePhase);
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(
                    crate::card_test_choices::first_complete_selection(&e.decision().unwrap().kind),
                ),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["BT14-087".to_string(), "BT14-071".to_string()],
            "Eiji placed as the bottom digivolution card"
        );
        assert_eq!(c.memory, 4, "gained 1 memory from the placement");
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST71",
        name: "Hostmon71",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DARK_ANIMAL: CardDef = CardDef {
        number: "T-DA71",
        name: "DarkAnimal71",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn][OPT]: playing a [Dark Animal] card on your turn → +1 memory.
    #[test]
    fn inherited_gains_memory_when_playing_dark_animal() {
        let reg = Registry::new(vec![&CARD, &HOST, &DARK_ANIMAL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // Loogamon buried under a top Digimon — the inherited reactor is live.
        g.players[0].battle.push(inst(1, &["BT14-071", "T-HOST71"]));
        g.players[0].hand = vec!["T-DA71".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // memory: −3 (the play cost) + 1 (the inherited reactor) = mem_before − 2.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3 + 1,
            "the inherited reactor gained 1 memory when a [Dark Animal] card was played"
        );
    }
}
