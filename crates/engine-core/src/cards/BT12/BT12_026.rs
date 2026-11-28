//! BT12-026 ShogunGekomon（トノサマゲコモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Amphibian], Virus.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [When Digivolving] By placing 1 blue level 5 or lower Digimon card from your hand as the
//!         bottom digivolution card of this Digimon, trash the bottom 2 digivolution cards of 2 of
//!         your opponent's Digimon.
//!         [All Turns][Once Per Turn] When a digivolution card of an opponent's Digimon is trashed,
//!         gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2165, §15-7-2, §15-7-4, §4-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_026::HAND_PICK;
use crate::decision::prompt::catalog::bt12_026::PLACE_GATE;
use crate::decision::prompt::catalog::bt12_026::TRASH_PICK;

fn blue_lv5_or_lower_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_level_at_most(5)
        && d.printed_colors().contains(&Color::Blue)
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: blue_lv5_or_lower_digimon,
            bottom: true,
            prompt: &HAND_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // Then trash the bottom 2 dv-cards of 2 opponent Digimon — mandatory (the cost was
            // paid), so choose min(2, available): "2 of your opponent's Digimon" is not "up to".
            let opps = ctx.all_digimons(Filter::opponent_digimon());
            if opps.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let want = 2.min(opps.len()) as u8;
            let mut ops: Vec<Op> = Vec::new();
            ops.extend(
                Simultaneous::TrashDigivolution(DigivolutionTrash::Bottom {
                    targets: ctx.pick_from_iids_prompt(opps, want, want, &TRASH_PICK)?,
                    count: Declared::Fixed(2),
                })
                .into_ops(),
            );
            Ok(ops_or_nothing(ops))
        }),
    }),
};

fn opp_digivolution_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "a digivolution card of an OPPONENT's Digimon" — the trashed card was the opponent's.
    if !hosts
        .iter()
        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-026",
    name: "トノサマゲコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AMPHIBIAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By placing 1 blue level 5 or lower Digimon card from your hand as the bottom digivolution card of this Digimon, trash the bottom 2 digivolution cards of 2 of your opponent's Digimon.",
                "【進化時】自分の手札から、青のLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置くことで、相手のデジモン2体の進化元を下から2枚破棄する。",
                "【進化時】從我方手牌中，將1張藍色Lv.5以下的數碼寶貝卡放置到此數碼寶貝的進化元下面，並從最下面廢除對方2隻數碼寶貝的進化元卡2張。",
                "【进化时】可从我方的手牌中，将1张等级不高于Lv.5的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，并丢弃对方2只数码宝贝最下方的2张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When a digivolution card of an opponent's Digimon is trashed, gain 1 memory.",
                "【お互いのターン】[ターンに1回]相手のデジモンの進化元が破棄されたとき、メモリー+1。",
                "【雙方回合】［每回合1次］對方數碼寶貝的進化元遭到廢除時，記憶體+1。",
                "【双方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::DigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| opp_digivolution_trashed_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with 3 dv-cards (bottom 2 trashable).
    static FOE_TOP: CardDef = CardDef {
        number: "T-FT",
        name: "FoeTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_UND: CardDef = CardDef {
        number: "T-FU",
        name: "FoeUndmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a blue Lv≤5 from hand under self, then trash the bottom 2 dv-cards of
    // an opponent Digimon. The trash also fires the [All Turns] +1 memory box.
    #[test]
    fn digivolving_places_and_trashes_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5, &FOE_TOP, &FOE_UND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"])); // source → ShogunGekomon
        g.players[0].hand = vec!["BT12-026".into(), "T-B5".into()];
        g.players[0].deck = vec!["T-B4".into()];
        // Opponent Digimon with 3 cards (bottom 2 = T-FU, T-FU; top = T-FT).
        g.players[1]
            .battle
            .push(inst(10, &["T-FU", "T-FU", "T-FT"]));
        let before = crate::memory_from(&g, 0);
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // blue Lv5
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // trash target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            foe.stack(),
            vec!["T-FT".to_string()],
            "bottom 2 dv-cards trashed (only top remains)"
        );
        // Self gained the placed blue Lv.5 as a bottom under-card.
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-B5"),
            "blue Lv.5 placed at bottom"
        );
        // The [All Turns] +1 memory fired (opponent dv-card trashed). Net memory = before − digivolve
        // cost (3) + the box's +1; without the box it would be `before − 3`, so the box's contribution
        // is the extra +1.
        assert_eq!(
            crate::memory_from(c, 0),
            before - 3 + 1,
            "the [All Turns] box gained 1 memory from the opponent dv-card trash (net = before − 3 + 1)"
        );
    }

    // §15-7-5: an opponent with no Digimon is the benefit being empty — the cost's gate is still
    // offered, the blue Lv.5 is really placed, and no "processing condition unmet" is reported.
    #[test]
    fn the_place_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["BT12-026".into(), "T-B5".into()];
        g.players[0].deck = vec!["T-B4".into()];
        // p1 has no Digimon at all.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLACE_GATE)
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
                        == Some(&PLACE_GATE)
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
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the place gate was still offered");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_bottom().map(String::as_str)),
            Some("T-B5"),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4: declining the gate pays nothing and does nothing.
    #[test]
    fn declining_the_place_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BLUE4, &BLUE5, &FOE_TOP, &FOE_UND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["BT12-026".into(), "T-B5".into()];
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-FU", "T-FU", "T-FT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-B5"),
            "the cost card stayed in hand"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(3),
            "the opponent's digivolution cards were untouched"
        );
    }
}
