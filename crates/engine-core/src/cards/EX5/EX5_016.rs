//! EX5-016 Lunamon（ルナモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Mammal]·[Night Claw].
//! Digivolve: Blue·Red Lv.2: Cost 0 (§4-24 dump row `["blue","red"]` = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Night Claw]/[Light Fang] trait: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By returning 1 of your Digimon to the hand, gain 2 memory.
//! [Inherited]
//!   [Main] [Once Per Turn] By placing the top card of this Digimon with the [Night Claw] or [Light
//!     Fang] trait as this Digimon's bottom digivolution card, gain 2 memory.
//! [Security] (none)
//! Q&A:
//!   Q3557: the box1 "return 1 of your Digimon" MAY return THIS Lunamon itself (any of your Digimon).
//!   Q3559: returning a TOKEN counts as returning a Digimon (the token then leaves the game, §4-21).
//!
//! References: Q3555, Q3556, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_016::CYCLE_GATE;
use crate::decision::prompt::catalog::ex5_016::RETURN_GATE;
use crate::decision::prompt::catalog::ex5_016::RETURN_PICK;

/// `[Start of Your Main Phase]`: by returning 1 of your Digimon to the hand, gain 2 memory.
const START_OF_MAIN_RETURN_GAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToHand {
        candidates: |ctx| {
            let cands = ctx.all_digimons(Filter::your_digimon()); // Q3557 incl. self, Q3559 incl. tokens
            if cands.is_empty() {
                return Vec::new(); // cost unpayable / declined
            }
            cands
        },
        prompt: &RETURN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }]))
    }),
});

/// Inherited `[Main][OPT]` ＜CS-cycle＞: place the carrier's top card at its bottom (the §15-7 cost)
/// then gain 2 memory. Self-gates with a yes/no so `activate_main` never force-cycles when an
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
    number: "EX5-016",
    name: "ルナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Blue·Red Lv.2 cost 0" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Night Claw]/[Light Fang] trait: Cost 0 (OR → 2 lines).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL, crate::TypeTrait::NIGHT_CLAW],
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
                "[Start of Your Main Phase] By returning 1 of your Digimon to the hand, gain 2 memory.",
                "【自分のメインフェイズ開始時】自分のデジモン1体を手札に戻すことで、メモリー+2。",
                "【我方主要階段開始時】將我方1隻數碼寶貝放回手牌，記憶體+2。",
                "【我方的主要阶段开始时】可将我方的1只数码宝贝放回到手牌中，并使内存值+2。",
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
                "[Main][Once Per Turn] By placing the top card of this Digimon with the [Night Claw] or [Light Fang] trait as this Digimon's bottom digivolution card, gain 2 memory.",
                "【メイン】［ターンに1回］特徴に「ナイトクロウ」/「ライトファング」を持つこのデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、メモリー+2。",
                "【主要】［每回合1次］將疊放在擁有「夜之爪」/「光之牙」特徵的此數碼寶貝最上面的1張卡片放置在此數碼寶貝的進化元最下面，記憶體+2。",
                "【主要】[每回合1次]可将重叠在拥有“夜之爪”/“光之牙”特征的此数码宝贝最上方的1张卡牌置于此数码宝贝进化源最下方，并使内存值+2。",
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
                stages: &START_OF_MAIN_RETURN_GAIN_STAGES,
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
                        &crate::card_query::catalog::ex5_016::TRAIT_EXACT_1,
                        &crate::card_query::catalog::ex5_016::TRAIT_EXACT_2,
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

    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Night Claw] Lv.2 top used as the ＜CS-cycle＞ carrier top.
    static NC_LV2: CardDef = CardDef {
        number: "T-NC2",
        name: "NightClawEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                .any(|r| r.traits == ["ナイトクロウ"] && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ライトファング"] && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"ナイトクロウ")
        );
    }

    // [Start of Your Main Phase]: return 1 of your Digimon → +2 memory.
    #[test]
    fn start_of_main_returns_digimon_and_gains_two_memory() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance INTO the main phase to fire StartOf(Main)
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-016"]));
        g.players[0].battle.push(inst(2, &["T-OTH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the returned Digimon left the field"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OTH"),
            "it went to the hand"
        );
        assert_eq!(crate::memory_from(c, 0), 2, "gained 2 memory");
    }

    // Declining the [Start of Your Main Phase] cost → no bounce, no memory.
    #[test]
    fn start_of_main_declined_does_nothing() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-016"]));
        g.players[0].battle.push(inst(2, &["T-OTH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "no bounce on decline"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "no memory on decline");
    }

    // Inherited ＜CS-cycle＞ [Main]: place the [Night Claw] top at the bottom, gain 2 memory.
    #[test]
    fn inherited_cs_cycle_gains_2_memory() {
        let reg = Registry::new(vec![&CARD, &NC_LV2, &MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 40;
        // Stack [Lunamon (inherited [Main]), Mid, NightClawEgg (top, [Night Claw])].
        g.players[0]
            .battle
            .push(inst(1, &["EX5-016", "T-MID", "T-NC2"]));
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
            Some("T-NC2"),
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
}
