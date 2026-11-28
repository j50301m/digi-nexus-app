//! BT24-008 Elizamon（エリザモン） — Digimon / Red / Lv.3 / DP 2000 / play 3 / Rookie / Virus /
//!   [Reptile]/[LIBERATOR].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card with the [Reptile], [Dragonkin] or [LIBERATOR] trait from your
//!   hand, ＜Draw 2＞.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1
//!   memory.
//! [Security] (none)
//! Q&A: Q5578 — on a simultaneous security-check trigger, `[Security]` effects activate first;
//!      other triggers activate turn-player first.
//!
//! References: §15-16, §15-4, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_008::TRASH_GATE;
use crate::decision::prompt::catalog::bt24_008::TRASH_PICK;

/// Inherited `[Your Turn][OPT]`: opponent's security removed → gain 1 memory (mandatory).
fn inherited_on_opp_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-008",
    name: "エリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。",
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
                "[On Play] By trashing 1 card with the [Reptile], [Dragonkin] or [LIBERATOR] trait from your hand, ＜Draw 2＞.",
                "【登場時】自分の手札から、特徴に「爬虫類型」/「竜人型」/「リベレイター」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【登場時】從我方手牌中，廢除1張擁有「爬蟲類型」/「龍人型」/「界放者」特徵的卡片，並《2抽》。",
                "【登场时】可从我方的手牌中，丢弃1张拥有“爬虫类型”/“龙人型”/“界放者”特征的卡牌，并《抽2张卡》。",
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
                stages: &EffectStage::By(common::trash_one_in_hand_draw_two(
                    |_, d| {
                        crate::card_query::catalog::bt24_008::TRAIT_EXACT_1.matches(&d)
                            || crate::card_query::catalog::bt24_008::TRAIT_EXACT_2.matches(&d)
                            || crate::card_query::catalog::bt24_008::TRAIT_EXACT_3.matches(&d)
                    },
                    &TRASH_GATE,
                    &TRASH_PICK,
                )),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REPTILE: CardDef = CardDef {
        number: "T-REPT",
        name: "Reptmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: 1 - c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash the [Reptile] hand card → ＜Draw 2＞; the traitless card is never offered.
    #[test]
    fn on_play_trashes_matching_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &REPTILE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-008".into(), "T-PLAIN".into(), "T-REPT".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-REPT".to_string()],
                        "only the [Reptile] card offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-REPT"),
            "the [Reptile] card was trashed"
        );
        // hand: started 3, played Elizamon, trashed T-REPT, drew 2 → T-PLAIN + 2 drawn = 3.
        assert_eq!(c.players[0].hand.len(), 3, "trashed 1, drew 2");
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // Inherited [Your Turn][OPT]: opponent security removed → +1 memory.
    #[test]
    fn inherited_gains_memory_on_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-008", "T-PLAIN"])); // Elizamon buried under a host
        g.players[0].battle.push(inst(2, &["T-TRSH"]));
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory,
            3,
            "+1 memory on the opponent's security removal"
        );
    }
}
