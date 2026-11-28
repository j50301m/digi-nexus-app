//! BT22-044 Palmon（パルモン） — Digimon / Green·Red / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Vegetation][CS].
//! Digivolve: Green·Red Lv.2: Cost 1 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.2 w/[CS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] [Once Per Turn] When effects place Digimon cards with the [CS] trait in this
//!     Digimon's digivolution cards, gain 1 memory.
//! [Inherited]
//!   [Main] [Once Per Turn] By placing this [CS] trait Digimon's top stacked card as its bottom
//!     digivolution card, ＜Draw 1＞.
//! [Security] (none)
//! Q&A: Q4896 — after the inherited ＜CS-cycle＞ places the top card at the bottom, if THIS card becomes
//!   the new top, its own [Your Turn] reactor triggers.
//!
//! - effect[0] the [Your Turn][OPT] `When::WhenUnderPlaced` self-reactor (G1,): a [CS]
//!   Digimon was placed under THIS Digimon → gain 1 memory (mandatory, no pause). `[OPT]` engine-keyed.
//! - effect[1] the inherited [Main][OPT] ＜CS-cycle＞ (G2/G3): shared `cs_cycle_draw`, gated by
//!   `cs_cycle_cond_cs`.

use crate::cards::prelude::*;

/// [Your Turn][OPT] `When::WhenUnderPlaced`: a [CS] Digimon placed under THIS Digimon → gain 1 memory.
fn cs_placed_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { placed, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !placed_digimon_has_trait(
        placed,
        ctx.registry,
        &[&crate::card_query::catalog::bt22_044::TRAIT_EXACT_1],
    ) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-044",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By placing this [CS] trait Digimon's top stacked card as its bottom digivolution card, ＜Draw 1＞.",
                "【メイン】[ターンに1回]特徴に「CS」を持つこのデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【主要】［每回合1次］將1張疊放在擁有「CS」特徵的此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，並《1抽》。",
                "【主要】[每回合1次]可将重叠在拥有“CS”特征的此数码宝贝最上方的1张卡牌置于此数码宝贝进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When effects place Digimon cards with the [CS] trait in this Digimon's digivolution cards, gain 1 memory.",
                "【自分のターン】[ターンに1回]このデジモンの進化元に特徴に「CS」を持つデジモンカードが効果で置かれたとき、メモリー+1。",
                "【我方回合】［每回合1次］擁有「CS」特徵的數碼寶貝卡因效果放置在此數碼寶貝的進化元時，記憶體+1。",
                "【我方的回合】[每回合1次]当拥有“CS”特征的数码宝贝卡牌因效果被置于此数码宝贝的进化源中时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| cs_placed_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|argument_0| {
                    cs_cycle_cond_cs(
                        argument_0,
                        &crate::card_query::catalog::bt22_044::TRAIT_EXACT_1,
                    )
                })),
                stages: &CS_CYCLE_DRAW_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSDigi",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: 0,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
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

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"CS")
        );
    }

    // G1 reactor: an effect places a [CS] Digimon under Palmon → gain 1 memory.
    #[test]
    fn cs_place_gains_memory() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 2; // p0-signed: +2 = 2 on p0's side
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-044"])); // Palmon (host / reactor)
        g.players[0].battle.push(inst(2, &["T-PLC"]));
        g.players[0].trash = vec!["T-CSD".into()];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            mem_before + 1,
            "gained 1 memory from the [CS] under-placement"
        );
    }

    // G2/G3 inherited [Main] ＜CS-cycle＞: activate it → top→bottom + ＜Draw 1＞.
    #[test]
    fn inherited_cs_cycle_draws() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-044", "T-CSD"]));
        g.players[0].deck = vec!["T-CSD".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the CS-cycle gate
        }
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.first().map(String::as_str),
            Some("T-CSD"),
            "old top moved to bottom"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("BT22-044"),
            "Palmon is the new top"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ from the CS-cycle"
        );
    }

    // §15-8-4: each [Main] box is its own OPTIONAL declaration — declining the inherited
    // ＜CS-cycle＞ gate leaves the stack untouched while the top card's printed [Main] still
    // resolves. Revert-proof: without the `cs_cycle_draw` yes/no gate the cycle is forced
    // (no decision is raised, the top de-forms).
    #[test]
    fn cs_cycle_gate_declined_keeps_top_and_runs_printed_main() {
        static CS_MAIN_TOP: CardDef = CardDef {
            number: "T-CSM",
            name: "CSMainTop",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::CS],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CS_MAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Stack [Palmon (inherited CS-cycle), T-CSM ([CS] top with a printed [Main])].
        g.players[0].battle.push(inst(1, &["BT22-044", "T-CSM"]));
        g.players[0].deck = vec!["T-CSM".into(); 5];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand.len(), hand_before);
        // The printed Main requires a separate declaration after declining the inherited box.
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.last().map(String::as_str),
            Some("T-CSM"),
            "declined gate -> top unchanged (no forced de-form)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "the printed [Main] still resolved (draw 1)"
        );
    }
}
