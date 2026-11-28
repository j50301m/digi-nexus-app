//! EX5-007 Coronamon（コロナモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Beast]/[Light Fang].
//! Digivolve: Red·Blue Lv.2: Cost 0 (§4-24 dump row `["red","blue"]` = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Light Fang]/[Night Claw] trait: Cost 0
//!   ("/" OR → two trait lines).
//! [Effect]
//!   [Start of Your Main Phase] If you have a Tamer with the [Light Fang] or [Night Claw] trait,
//!     gain 1 memory.
//! [Inherited]
//!   [Main] [Once Per Turn] By placing the top card of this Digimon with the [Light Fang] or
//!     [Night Claw] trait as this Digimon's bottom digivolution card, gain 2 memory.
//! [Security] (none)
//!
//! References: Q3527, Q3528, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_007::CYCLE_GATE;

/// "a Tamer with the [Light Fang] or [Night Claw] trait" in the controller's battle area.
fn has_light_fang_night_claw_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
            d.is_tamer()
                && (crate::card_query::catalog::ex5_007::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::ex5_007::TRAIT_EXACT_2.matches(&d))
        })
    })
}

/// `[Start of Your Main Phase]`: if you have a [Light Fang]/[Night Claw] Tamer, gain 1 memory.
fn start_of_main_gain_memory(ctx: &Ctx) -> RunResult {
    if !has_light_fang_night_claw_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Inherited `[Main][OPT]` ＜CS-cycle＞: place the carrier's top card at its bottom (the §15-7 cost)
/// then gain 2 memory. Gated by `cs_cycle_cond_night_claw_light_fang` (payable + [Light Fang]/[Night
/// Claw] active top); self-gates with a yes/no so `activate_main` never force-cycles when an
/// unrelated printed `[Main]` on the same stack is what was activated.
static CS_CYCLE_GAIN_2_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&CYCLE_GATE),
        payment: CostPlan::One(CostPart::CycleTopToBottom {
            host: CostPlacementHost::This,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                }]))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-007",
    name: "コロナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Red·Blue Lv.2 cost 0" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Light Fang]/[Night Claw] trait: Cost 0 (OR → 2 lines).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::LIGHT_FANG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Tamer with the [Light Fang] or [Night Claw] trait, gain 1 memory.",
                "【自分のメインフェイズ開始時】特徴に「ライトファング」/「ナイトクロウ」を持つ自分のテイマーがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方擁有「光之牙」/「夜之爪」特徵的馴獸師，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在拥有“光之牙”/“夜之爪”特征的驯兽师，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】［ターンに1回］",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] By placing the top card of this Digimon with the [Light Fang] or [Night Claw] trait as this Digimon's bottom digivolution card, gain 2 memory.",
                "【メイン】［ターンに1回］特徴に「ライトファング」/「ナイトクロウ」を持つこのデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、メモリー+2。",
                "【主要】［每回合1次］將疊放在擁有「光之牙」/「夜之爪」特徵的此數碼寶貝最上面的1張卡片放置在此數碼寶貝的進化元最下面，記憶體+2。",
                "【主要】[每回合1次]可将重叠在拥有“光之牙”/“夜之爪”特征的此数码宝贝最上方的1张卡牌置于此数码宝贝进化源最下方，并使内存值+2。",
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
                run: |ctx| start_of_main_gain_memory(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|argument_0| {
                    cs_cycle_cond_night_claw_light_fang(
                        argument_0,
                        &crate::card_query::catalog::ex5_007::TRAIT_EXACT_2,
                        &crate::card_query::catalog::ex5_007::TRAIT_EXACT_1,
                    )
                })),
                stages: &CS_CYCLE_GAIN_2_MEMORY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LF_TAMER: CardDef = CardDef {
        number: "T-LFT",
        name: "LightFangTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "PlainTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Light Fang] Lv.2 top used as the ＜CS-cycle＞ carrier top.
    static LF_LV2: CardDef = CardDef {
        number: "T-LF2",
        name: "LightFangEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ライトファング"] && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ナイトクロウ"] && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"ライトファング")
        );
    }

    // [Start of Your Main Phase]: with a [Light Fang] Tamer in play, gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_with_lf_tamer() {
        let reg = Registry::new(vec![&CARD, &LF_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires StartOf(Main)
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-007"]));
        g.players[0].battle.push(inst(2, &["T-LFT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert_eq!(
            crate::memory_from(c, 0),
            1,
            "gained 1 memory at start of main"
        );
    }

    // No [Light Fang]/[Night Claw] Tamer → no memory gain.
    #[test]
    fn start_of_main_no_gain_without_lf_tamer() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-007"]));
        g.players[0].battle.push(inst(2, &["T-PT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            0,
            "no [Light Fang]/[Night Claw] Tamer → no memory"
        );
    }

    // Inherited ＜CS-cycle＞ [Main]: place the [Light Fang] top at the bottom, gain 2 memory.
    #[test]
    fn inherited_cs_cycle_gains_2_memory() {
        let reg = Registry::new(vec![&CARD, &LF_LV2, &MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 40;
        // Stack [Coronamon (inherited [Main]), Mid, LightFangEgg (top, [Light Fang])].
        g.players[0]
            .battle
            .push(inst(1, &["EX5-007", "T-MID", "T-LF2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
            Some("T-LF2"),
            "old top moved to the bottom"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("T-MID"),
            "the card beneath became the new top"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "gained 2 memory from the CS-cycle"
        );
    }

    // Declining the ＜CS-cycle＞ gate leaves the stack untouched and gains no memory.
    #[test]
    fn declined_cycle_does_nothing() {
        let reg = Registry::new(vec![&CARD, &LF_LV2, &MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX5-007", "T-MID", "T-LF2"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            saw_gate = true;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            saw_gate,
            "the optional CS-cycle [Main] must ASK before cycling"
        );
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.last().map(String::as_str),
            Some("T-LF2"),
            "declined → top unchanged"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "no memory on decline");
    }
}
