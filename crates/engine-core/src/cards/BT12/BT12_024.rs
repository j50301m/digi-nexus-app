//! BT12-024 Lanamon（ラーナモン） — Blue Digimon, Lv.4, DP 4000, play cost 5, Hybrid, [Fairy], Variable.
//! Digivolve: Blue Lv.3: Cost 2.
//! Special Digivolution Condition: [Digivolve] 0 from [Calmaramon]
//! Effect: You may digivolve this card from your hand onto one of your blue Tamers as if the Tamer is
//!         a level 3 blue Digimon.
//!         [When Digivolving] By placing a blue level 3 Digimon card from your hand as the bottom
//!         digivolution card of 1 of your blue Digimon, this Digimon gains ＜Jamming＞ for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` (§15-7-2 "By placing …, <benefit>"): the COST is placing a blue
//!   Lv.3 Digimon from hand as the bottom digivolution card of a chosen blue friendly Digimon. If the
//!   cost is unpayable (no blue Lv.3 in hand, or no blue friendly Digimon to host it), the whole
//!   effect does nothing (no ＜Jamming＞). On payment, SELF gains ＜Jamming＞ for the turn. The cost is
//!   optional; empty candidates cannot pay. A declined or failed cost grants no benefit.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_024::COST_GATE;
use crate::decision::prompt::catalog::bt12_024::HAND_PICK;
use crate::decision::prompt::catalog::bt12_024::HOST_PICK;

fn blue_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors().contains(&Color::Blue)
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: blue_lv3_digimon,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&HAND_PICK),
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::your_digimon().color(Color::Blue)),
            prompt: &HOST_PICK,
            auto_single: false,
        },
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Jamming,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT12-024",
    name: "ラーナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("カルマーラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FAIRY],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Blue),

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] By placing a blue level 3 Digimon card from your hand as the bottom digivolution card of 1 of your blue Digimon, this Digimon gains ＜Jamming＞ for the turn. (This Digimon can't be deleted in battles against Security Digimon.)",
            "【進化時】自分の手札から、青のLv.3のデジモンカード1枚を青の自分のデジモン1体の進化元の下に置くことで、このターンの間、このデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
            "【進化時】從我方手牌中，將1張藍色Lv.3的數碼寶貝卡放置到我方1隻藍色數碼寶貝的進化元下面，在這個回合，此數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
            "【进化时】可从我方的手牌中，将1张Lv.3的蓝色数码宝贝卡牌置于我方1只蓝色数码宝贝的进化源最下方，本回合中，此数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_HOST: CardDef = CardDef {
        number: "T-BH",
        name: "BlueHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Spirit-Evolution onto a BLUE Tamer is legal; onto a RED Tamer is not.
    #[test]
    fn spirit_evolves_onto_blue_tamer_only() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BT"]));
        g.players[0].battle.push(inst(2, &["T-RT"]));
        g.players[0].hand = vec!["BT12-024".into()];
        let reader = Reader::new(&g, &reg);
        assert!(reader.can_digivolve(0, 0, 1), "onto a blue Tamer = legal");
        assert!(!reader.can_digivolve(0, 0, 2), "onto a red Tamer = illegal");
    }

    // [When Digivolving]: place a blue Lv.3 from hand under a blue Digimon → self gains ＜Jamming＞.
    #[test]
    fn when_digivolving_places_and_gains_jamming() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // A blue Lv.3 source to digivolve Lanamon onto (becomes Lanamon, iid 1).
        g.players[0].battle.push(inst(1, &["T-B3"]));
        // A separate blue Digimon as the place-under host.
        g.players[0].battle.push(inst(2, &["T-BH"]));
        g.players[0].hand = vec!["BT12-024".into(), "T-B3".into()];
        g.players[0].deck = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMaterials {
                    constraints,
                    min,
                    locations,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("intended host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0, host], min)
                            .expect("material and intended host"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the blue Lv.3
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Lanamon (iid 1) has ＜Jamming＞.
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "self gained ＜Jamming＞"
        );
        // The host (iid 2) gained a bottom under-card.
        let host = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-B3"),
            "blue Lv.3 placed at bottom"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT12-024".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 2, "the spirit line cost 2");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT12-024"),
            "the Hybrid stacked onto the Tamer"
        );
    }
    #[test]
    fn payable_placement_can_be_declined_without_jamming() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &BLUE_HOST]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].battle.push(inst(2, &["T-BH"]));
        g.players[0].hand = vec![CARD.number.into(), BLUE3.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, [BLUE3.number]);
        assert_eq!(
            e.committed().players[0].battle[1].stack(),
            [BLUE_HOST.number]
        );
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Jamming
        ));
        assert_eq!(e.committed().memory, 3);
    }
}
