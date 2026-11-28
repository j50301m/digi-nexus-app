//! BT5-022 Bulucomon（ブルコモン） — Blue Digimon, Lv.3, DP 3000, play cost 4, Rookie, [Mini Dragon], Data.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you trash a digivolution card of 1 of your opponent's
//!            Digimon, gain 1 memory.
//! Security: (none)
//!
//! References: Q1305, Q1306, §4-3-2.

use crate::cards::prelude::*;

fn opponent_digivolution_trashed(ctx: &Ctx) -> RunResult {
    let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !hosts
        .iter()
        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
    {
        return Ok(Outcome::Nothing); // the OPPONENT's digivolution card was trashed
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-022",
    name: "ブルコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you trash a digivolution card of 1 of your opponent's Digimon, gain 1 memory.",
            "【自分のターン】［ターンに1回］相手のデジモンの進化元を破棄したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］廢除對方數碼寶貝的進化元時，記憶體+1。",
            "【我方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| opponent_digivolution_trashed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 carrier (so Bulucomon sits as an inherited digivolution card under it).
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A no-color Option that trashes the bottom digivolution card of 1 opponent Digimon.
    fn trash_bottom(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashBottomDigivolution {
                iid: ctx.game.test_reference(t),
                count: Declared::Fixed(1),
            },
        ]))
    }
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trasher",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| trash_bottom(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_memory_on_opponent_digivolution_trash() {
        let reg = Registry::new(vec![&CARD, &TOP5, &UNDER, &TRASHER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // Bulucomon is a digivolution card under p0's own Lv.5 (carrier of the inherited box).
        g.players[0].battle.push(inst(1, &["BT5-022", "T-TOP5"]));
        g.players[0].hand = vec!["T-TRSH".into()];
        // p1's Digimon with 1 digivolution card to trash.
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-TOP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UNDER"),
            "opponent under-card trashed"
        );
        assert_eq!(c.memory, 4, "+1 memory from the inherited reactor");
    }

    #[test]
    fn no_memory_when_own_digivolution_trashed() {
        // Trash p0's OWN under-card → the [Your Turn] opponent-only gate fails → no memory.
        fn trash_own(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashBottomDigivolution {
                    iid: ctx.game.test_reference(t),
                    count: Declared::Fixed(1),
                },
            ]))
        }
        static SELF_TRASHER: CardDef = CardDef {
            number: "T-STRSH",
            name: "SelfTrasher",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_own(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP5, &UNDER, &SELF_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // Bulucomon under one stack; a DIFFERENT p0 stack with an under-card to self-trash.
        g.players[0].battle.push(inst(1, &["BT5-022", "T-TOP5"]));
        g.players[0].battle.push(inst(2, &["T-UNDER", "T-TOP5"]));
        g.players[0].hand = vec!["T-STRSH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "own digivolution card trash → no memory gain"
        );
    }
}
