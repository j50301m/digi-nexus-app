//! BT5-056 Rafflesimon（ラフレシモン） — Green Digimon, Lv.6, DP 11000, play cost 12, Mega, [Fairy], Data.
//! Digivolve: Green Lv.5: Cost 3 / Green Lv.6: Cost 1.
//! Effect: [Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the
//!         effect below.)・All of your Digimon get +2000 DP for the turn.
//!         [Your Turn][Once Per Turn] When one of your Digimon activates ＜Digi-Burst＞, 1 of your
//!         opponent's Digimon can't attack or block until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_056::MAIN_GATE;
use crate::decision::prompt::catalog::bt5_056::RESTRICT_PICK;

const MAIN_BURST: CostClause = CostClause {
    clause: CostClauseId::DigiBurst,
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::DigiBurst {
        count: 2,
        may_decline: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::AddTimedDigimonAura {
            controller: ctx.controller,
            dp: 2000,
            restriction: None,
            max_digivolution_cards: None,
            max_level: None,
            suspended: None,
            side: AuraSide::Own,
            duration: Duration::ThisTurn,
        }]))
    }),
};

fn on_digiburst_activated(ctx: &Ctx) -> RunResult {
    let Event::DigiBurstActivated { owner } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] + "one of YOUR Digimon activates ＜Digi-Burst＞" (owner is this controller).
    if owner != ctx.controller || ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Attack,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
        Op::Restrict {
            iid: target,
            restriction: Restriction::Block,
            duration: Duration::UntilEndOfOpponentsNextTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-056",
    name: "ラフレシモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::FAIRY],
    properties: &[Property::DigiBurst(2)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the effect below.)・All of your Digimon get +2000 DP for the turn.",
                "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・このターンの間、自分のデジモン全てのDPを+2000する。",
                "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・此回合內，我方全體數碼寶貝的DP值+2000。",
                "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n・本回合中，我方所有数码宝贝的DP+2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Digimon activates ＜Digi-Burst＞, 1 of your opponent's Digimon can't attack or block until the end of your opponent's next turn.",
                "【自分のターン】［ターンに1回］自分のデジモンが≪デジバースト≫を発揮したとき、次の相手のターン終了時まで、相手のデジモン1体はアタックとブロックができない。",
                "【我方回合】［每回合1次］我方數碼寶貝發揮《數碼爆裂》效果時，在下一個對方回合結束前，對方1隻數碼寶貝無法攻擊和格擋。",
                "【我方的回合】[每回合1次]当我方的数码宝贝发动《数码爆裂》效果时，直到下个对方的回合结束时为止，对方的1只数码宝贝无法进行攻击和阻挡。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 2)
                })),
                stages: &EffectStage::By(MAIN_BURST),
            },
        ),
        Effect::new(
            When::WhenDigiBurstActivated,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_digiburst_activated(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A separate ＜Digi-Burst 1＞ Digimon to drive box2 from ANOTHER of your Digimon's activation.
    static OTHER_BURST: CardDef = CardDef {
        number: "T-OB",
        name: "OtherBurst",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::DigiBurst(1)],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| digivolution_card_count(ctx.game, me) >= 1)
                })),
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashChosenDigivolution {
                            iid: me,
                            count: Declared::Fixed(1),
                            digiburst: true,
                            selected: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1: ＜Digi-Burst 2＞ trashes 2 chosen digivolution cards and gives all your Digimon +2000.
    // box2 also fires (Rafflesimon's own burst is one of YOUR Digimon's activations) → restricts an
    // opponent Digimon.
    #[test]
    fn digi_burst_two_buffs_all_and_restricts_opponent() {
        let reg = Registry::new(vec![&CARD, &UNDER, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        // Rafflesimon over 2 under-cards (so ＜Digi-Burst 2＞ is payable).
        g.players[0]
            .battle
            .push(stack(1, &["T-U", "T-U", "BT5-056"]));
        g.players[0].battle.push(stack(2, &["T-ALLY"]));
        g.players[1].battle.push(stack(5, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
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
        // box1: the cost trashed 2 under-cards.
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec!["BT5-056".to_string()]
        );
        // box1: +2000 on all your Digimon (Rafflesimon 11000→13000, ally 4000→6000).
        assert_eq!(crate::effective_dp(c, &reg, 1), 13000);
        assert_eq!(crate::effective_dp(c, &reg, 2), 6000);
        // box2: the opponent Digimon can't attack or block.
        let mods = crate::collect_modifiers(c, &reg, 5);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "opponent can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "opponent can't block"
        );
    }

    // box2 reacts to ANOTHER of your Digimon's ＜Digi-Burst＞ activation (Rafflesimon just sits there).
    #[test]
    fn box2_reacts_to_another_digimons_burst() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OTHER_BURST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack(1, &["BT5-056"])); // Rafflesimon (no under-cards — box1 unusable)
        g.players[0].battle.push(stack(2, &["T-U", "T-OB"])); // the OTHER ＜Digi-Burst 1＞ Digimon
        g.players[1].battle.push(stack(5, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 }); // OTHER Digimon activates its burst
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let mods = crate::collect_modifiers(e.committed(), &reg, 5);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "Rafflesimon box2 reacted to another Digimon's ＜Digi-Burst＞ activation"
        );
    }

    // box2 does NOT fire on the OPPONENT's turn ([Your Turn] gate).
    #[test]
    fn box2_inactive_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OTHER_BURST, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (relative to p0's Rafflesimon)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[1].battle.push(stack(1, &["BT5-056"])); // Rafflesimon owned by p1
        // p0 (the turn player) activates a burst — but p1's Rafflesimon is [Your Turn] (p1's turn),
        // and the activator (p0) is NOT p1, so it must not fire.
        g.players[0].battle.push(stack(2, &["T-U", "T-OB"]));
        g.players[0].battle.push(stack(5, &["T-OPP"])); // p0's own Digimon (would be p1's "opponent")
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !crate::collect_modifiers(e.committed(), &reg, 5)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "box2 is [Your Turn] + own-side: the opponent's burst on their turn doesn't fire it"
        );
    }

    // §15-7-4: declining the gate trashes no digivolution cards and buffs nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &UNDER, &ALLY, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack(1, &["T-U", "T-U", "BT5-056"]));
        g.players[0].battle.push(stack(2, &["T-ALLY"]));
        g.players[1].battle.push(stack(5, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(3),
            "no digivolution cards were trashed"
        );
        assert_eq!(crate::effective_dp(c, &reg, 2), 4000, "no +2000 DP");
        assert!(
            !crate::collect_modifiers(c, &reg, 5)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "box2 never saw a ＜Digi-Burst＞ activation"
        );
    }
}
