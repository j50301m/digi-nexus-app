//! BT14-074 Loogarmon（ルガルモン） — Digimon / Purple / Lv.4 / DP 6000 / play 6 / digivolve Purple 2 from Lv.3.
//! Traits: Dark Animal / X Antibody / SoC · Form Champion · Attribute Virus
//! [Effect] [When Attacking] By trashing 1 card in your hand, ＜Draw 1＞. If [Eiji Nagasumi] is in
//!   this Digimon's digivolution cards, gain 1 memory.
//! [Inherited] [Your Turn][Once Per Turn] When you play a card with the [Dark Animal] or [SoC] trait,
//!   gain 1 memory.
//! [Security] (none)
//! Q&A: Q2444 — the whole effect is "By trashing 1 card in your hand". If you DON'T trash a card, you
//!   neither draw NOR gain memory (even if [Eiji Nagasumi] is in the digivolution cards).
//!
//! - effect[0] `[When Attacking]`: §15-7 cost = trash 1 hand card. A labeled yes/no gate (unpayable
//!   if the hand is empty — skip); on yes, trash 1 (mandatory labeled pick), ＜Draw 1＞, AND — only if
//!   [Eiji Nagasumi] sits in THIS Digimon's digivolution cards — gain 1 memory.

use crate::card_query::catalog::bt14_074 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_074::COST_GATE;
use crate::decision::prompt::catalog::bt14_074::TRASH_PICK;

/// "a card with the [Dark Animal] or [SoC] trait".
fn dark_animal_or_soc(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt14_074::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_074::TRAIT_EXACT_2.matches(&d)
}

/// Whether [Eiji Nagasumi] is among `self_iid`'s digivolution cards (the whole stack BELOW the top).
fn eiji_in_digivolution_cards<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    self_iid: Iid,
) -> bool {
    let registry = registry.read_registry();

    let Some(inst) = game.instance(&self_iid) else {
        return false;
    };
    inst.under_cards(registry)
        .map(|(_, d)| d)
        .any(|d| query::NAME_EXACT_1.matches(&d))
}

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        let hand_empty = ctx.game.own_hand().is_empty();

        if hand_empty {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // Q2444: both benefits stay inside the one paid cost; drawing need not succeed.
            Ok(Outcome::then_sequence(
                vec![Op::Draw { player: p, n: 1 }],
                move |ctx, _| {
                    Ok(if eiji_in_digivolution_cards(ctx.game, ctx.registry, me) {
                        Outcome::Sequence(vec![Op::GainMemory {
                            player: p,
                            delta: 1,
                        }])
                    } else {
                        Outcome::Nothing
                    })
                },
            ))
        }),
    }),
};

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
    number: "BT14-074",
    name: "ルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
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
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 card in your hand, ＜Draw 1＞. If [Eiji Nagasumi] is in this Digimon's digivolution cards, gain 1 memory.",
                "【アタック時】自分の手札を1枚破棄することで、≪1ドロー≫。このデジモンの進化元に「永住瑛士」があるなら、メモリー+1。",
                "【攻擊時】廢除我方手牌1張，《1抽》。若此數碼寶貝的進化元中有「永住瑛士」，記憶體+1。",
                "【攻击时】可丢弃我方的1张手牌，并《抽1张卡》。若此数码宝贝的进化源中存在“永住瑛士”，则内存值+1。",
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

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "ルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EIJI: CardDef = CardDef {
        number: "BT14-087",
        name: "永住瑛士",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_entered_turn(1)
    }

    // [When Attacking]: trash 1 hand → draw 1 + (Eiji under) gain 1.
    #[test]
    fn attacking_trash_draw_and_gain_with_eiji() {
        let reg = Registry::new(vec![&CARD, &SRC3, &EIJI, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // Loogarmon over Eiji (its digivolution card) → the "if Eiji in dvc" branch holds.
        g.players[0].battle.push(inst(1, &["BT14-087", "BT14-074"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "trashed 1 hand card (the cost)"
        );
        assert_eq!(c.players[0].hand, vec!["T-FILL"]);
        assert_eq!(c.players[0].deck.len(), 2);
        // memory gained +1 from the Eiji branch (drawing doesn't change memory).
        assert_eq!(c.memory, before_mem + 1, "Eiji in dvc → +1 memory");
    }

    // Q2444: declining the "by trashing" cost → no draw, no memory gain.
    #[test]
    fn declining_cost_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC3, &EIJI, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-087", "BT14-074"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "no hand card trashed (declined)"
        );
        assert_eq!(c.players[0].hand, vec!["T-FILL"]);
        assert_eq!(c.players[0].deck.len(), 3);
        assert_eq!(
            c.memory, before_mem,
            "Q2444: declined cost → no memory gain"
        );
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST74",
        name: "Hostmon74",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DARK_ANIMAL: CardDef = CardDef {
        number: "T-DA74",
        name: "DarkAnimal74",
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
        // Loogarmon buried under a top Digimon — the inherited reactor is live.
        g.players[0].battle.push(inst(1, &["BT14-074", "T-HOST74"]));
        g.players[0].hand = vec!["T-DA74".into()];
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
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3 + 1,
            "the inherited reactor gained 1 memory when a [Dark Animal] card was played"
        );
    }
}
