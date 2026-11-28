//! BT14-044 Palmon（パルモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Data
//! Traits: Vegetation
//! [Effect]
//!   [Start of Your Main Phase] 1 of your opponent's Digimon gains "[All Turns] When this Digimon
//!     becomes suspended, lose 2 memory." until the end of their turn.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green Tamer, reduce
//!     the digivolution cost by 1.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_044::GRANT_PICK;

fn start_of_main(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![iid],
                source: "BT14-044".to_string(),
                effect_idx: 2,
                expires: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// inherited `[Your Turn][OPT]` green-Tamer-gated −1 digivolve discount. Gated to the digivolving
/// instance being THIS carrier (`Event::WouldDigivolve.iid == self_iid`), on the controller's turn,
/// with a green Tamer in play.
fn inherited_would_digivolve_discount(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldDigivolve { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    if !controls_green_tamer(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

/// effect[2] GRANTED `[All Turns]` `When::WhenSuspended`: lose 2 memory. The grant runs with
/// `controller` = the recipient's owner (the opponent), so the opponent loses the memory.
fn granted_when_suspended_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-044",
    name: "パルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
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
                "[Start of Your Main Phase] 1 of your opponent's Digimon gains \"[All Turns] When this Digimon becomes suspended, lose 2 memory.\" until the end of their turn.",
                "【自分のメインフェイズ開始時】相手のターン終了まで、相手のデジモン1体に「【お互いのターン】このデジモンがレストしたとき、メモリー-2。」の効果を与える。",
                "【我方主要階段開始時】在對方回合結束前，造成對方1隻數碼寶貝「【雙方回合】此數碼寶貝休息時，記憶體-2。」的效果。",
                "【我方的主要阶段开始时】直到对方的回合结束为止，给与对方的1只数码宝贝“【双方的回合】当此数码宝贝转换为休息状态时，内存值-2。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon becomes suspended, lose 2 memory.",
                "【お互いのターン】このデジモンがレストしたとき、メモリー-2。",
                "【雙方回合】此數碼寶貝休息時，記憶體-2。",
                "【双方的回合】当此数码宝贝转换为休息状态时，内存值-2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-r1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When this Digimon would digivolve, if you have a green Tamer, reduce the digivolution cost by 1.",
                "【自分のターン】［ターンに1回］このデジモンが進化するとき、緑の自分のテイマーがいるなら、支払う進化コスト-1。",
                "【我方回合】［每回合1次］此數碼寶貝進化時，若場上存在我方綠色馴獸師，耗費進化消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要进化时，若我方的场上存在绿色驯兽师，则需支付的进化费用-1。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_would_digivolve_discount(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_when_suspended_lose_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: grants a chosen opponent Digimon the When-suspended-lose-2 body.
    #[test]
    fn start_of_main_grants_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-044"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // Breeding → Main fires [Start of Your Main Phase]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .installed()
                .iter()
                .any(|i| i.source == "BT14-044" && i.effect_idx == 2),
            "the opponent Digimon got the granted When-suspended body"
        );
    }

    // effect[2]: a granted opponent Digimon that becomes suspended makes the OPPONENT lose 2 memory.
    #[test]
    fn granted_when_suspended_opponent_loses_2() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut foe = inst(10, &["T-FOE"]);
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT14-044".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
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
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &SUSPENDER]);
        g.players[0].battle.push(inst(1, &["T-SUS"]));
        let before = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opp suspended"
        );
        assert_eq!(
            crate::memory_from(c, 1) - before,
            -2,
            "the opponent (recipient's owner) lost 2 memory on suspend"
        );
    }

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GT44",
        name: "GreenTamer44",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP3: CardDef = CardDef {
        number: "T-TOP344",
        name: "Top344",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static NEXT4: CardDef = CardDef {
        number: "T-NEXT444",
        name: "Next444",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // inherited [Your Turn][OPT] `When::WouldDigivolve`: Palmon must be BURIED for ActiveAt::Inherited
    // to be live. With a green Tamer in play, digivolving the carrier further gets -1 cost.
    #[test]
    fn inherited_would_digivolve_discounts_with_green_tamer() {
        let reg = Registry::new(vec![&CARD, &TOP3, &NEXT4, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-044", "T-TOP344"]));
        g.players[0].battle.push(inst(2, &["T-GT44"]));
        g.players[0].hand = vec!["T-NEXT444".into()];
        g.players[0].deck = vec!["T-TOP344".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 1,
            "printed line cost 2, minus the green-Tamer discount 1 = 1 paid"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("T-NEXT444")),
            "digivolved into Next444"
        );
    }

    #[test]
    fn required_discount_has_no_refusal_window() {
        let registry = Registry::new(vec![&CARD, &TOP3, &NEXT4, &GREEN_TAMER]);
        for seat in [0, 1] {
            let mut game = crate::cards::common::choice_obligation_game(5, 50);
            game.players[0]
                .battle
                .push(inst(1, &[CARD.number, TOP3.number]));
            game.players[0].battle.push(inst(2, &[GREEN_TAMER.number]));
            game.players[0].hand = vec![NEXT4.number.into()];
            game.players[0].deck = vec![TOP3.number.into(); 2];
            let mut engine = Engine::new(
                crate::cards::common::choice_obligation_seat(game, seat),
                &registry,
            );
            assert_eq!(
                engine.act(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::Idle
            );
            assert_eq!(crate::memory_from(engine.committed(), seat), 4);
            assert_eq!(
                engine.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(NEXT4.number)
            );
        }
    }
}
