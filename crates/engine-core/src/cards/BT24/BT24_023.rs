//! BT24-023 Calmaramon（カルマーラモン） — Digimon / Blue / Lv.4 / DP 7000 / play 6 / Hybrid / Variable /
//!   [Aquatic]/[Titan]/[TS].
//! Digivolve: Blue Lv.3: Cost 3.
//!   [Special Digivolution Condition] [Digivolve] [Lanamon]: Cost 1 (bare-bracket exact name) /
//!     Lv.3 w/[TS] trait: Cost 3.
//! [Effect]
//!   ＜Blocker＞ ＜Decode ([Lanamon])＞
//!   [On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the
//!     bottom of the deck. Then, if played by effects, 1 of their Digimon or Tamers can't suspend
//!     until their turn ends.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)

use crate::cards::prelude::*;

static DEC_LANAMON: DecodeSpec = DecodeSpec {
    name: Some("ラーナモン"),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt24_023::NO_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt24_023::RETURN_PICK;

/// The opponent's battle-area Digimon + Tamers (the card-type OR the AND-only `Filter` can't
/// express).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Digivolving]`: return 1 of your opponent's ≤Lv4 Digimon to the deck bottom.
fn return_le4(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &RETURN_PICK)?
    else {
        return played_by_effect_lock_suspend(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }],
        |ctx, _| played_by_effect_lock_suspend(ctx),
    ))
}

fn played_by_effect_lock_suspend(ctx: &Ctx) -> RunResult {
    if !matches!(&ctx.event, Event::Played { play, .. } if play.by_effect && Some(play.iid.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let targets = opponent_digimon_or_tamers(ctx);
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(lock) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &NO_SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: lock,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-023",
    name: "カルマーラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Lanamon]: Cost 1 (bare-bracket exact name).
        DigivolveReq {
            name_exact: Some("ラーナモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // Lv.3 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AQUATIC,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    attribute: Attribute::Variable,
    properties: &[Property::Blocker, Property::Decode { spec: &DEC_LANAMON }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Return 1 of your opponent's level 4 or lower Digimon to the bottom of the deck. Then, if played by effects, 1 of their Digimon or Tamers can't suspend until their turn ends.",
            "【登場時】【進化時】Lv.4以下の相手のデジモン1体をデッキの下に戻す。その後、効果で登場していたなら、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
            "【登場時】【進化時】將對方1隻Lv.4以下的數碼寶貝放回卡組下面。之後，若因效果登場，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
            "【登场时】【进化时】将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。此后，若是通过效果登场，则直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_le4(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_le4(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LANAMON: CardDef = CardDef {
        number: "T-LANA",
        name: "ラーナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPPTAM: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Blue own Digimon so the Blue Option (SUMMONER) is usable (§4-22).
    static BLUEFIELD: CardDef = CardDef {
        number: "T-BLUF",
        name: "BlueFieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Effect-play the card so both clauses of its OnPlay effect apply.
    fn summoner_main(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let Some(i) = ctx.game.trash(p).iter().position(|c| c == "BT24-023") else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::PlayCardFromZone {
                player: p,
                zone: Zone::Trash,
                index: i,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            },
        ]))
    }
    static SUMMONER: CardDef = CardDef {
        number: "T-SUM",
        name: "Summonermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| summoner_main(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] (hard play): return 1 opponent ≤Lv4 Digimon to deck bottom; the Lv5 is NOT a legal
    // candidate. No suspend-lock (not played by an effect).
    #[test]
    fn on_play_returns_le4_no_suspend_lock() {
        let reg = Registry::new(vec![&CARD, &LANAMON, &OPP4, &OPP5, &OPPTAM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-023".into()];
        g.players[0].deck = vec!["T-LANA".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut return_options: Vec<crate::Iid> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    return_options = options.clone();
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            return_options,
            vec![10],
            "only the ≤Lv4 opponent is a legal return target"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the ≤Lv4 Digimon returned"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OPP4"),
            "returned to the bottom of the deck"
        );
    }

    // Played by effect (Calmaramon played from trash by the Option): after the return, an opponent
    // Digimon or Tamer can't suspend until their turn ends.
    #[test]
    fn played_by_effect_locks_a_tamer_suspend() {
        let reg = Registry::new(vec![&CARD, &LANAMON, &OPP4, &OPPTAM, &SUMMONER, &BLUEFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Calmaramon sits in the trash; the Option plays it via an effect (§7-1 effect play).
        g.players[0].trash = vec!["BT24-023".into()];
        g.players[0].hand = vec!["T-SUM".into()];
        g.players[0].deck = vec!["T-LANA".into(); 3];
        // §4-22: the Blue Option needs a blue field Digimon/Tamer to be usable.
        g.players[0].battle.push(inst(5, &["T-BLUF"]));
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // ≤Lv4 return target
        g.players[1].battle.push(inst(11, &["T-OTAM"])); // the Tamer to lock
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let d = e.decision().expect("d");
                    if d.prompt.label.as_ref() == Some(&NO_SUSPEND_PICK) {
                        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                        assert!(
                            e.game().players[1]
                                .deck
                                .iter()
                                .any(|card| card.number() == &"T-OPP4".to_string())
                        );
                        assert_eq!(options, vec![11]);
                        e = Engine::restore(e.snapshot(), &reg);
                        // The return has completed before the independent lock choice.
                        let pick = options.into_iter().find(|&x| x == 11).unwrap_or(0);
                        e.answer_choice(Answer::Iids(vec![pick]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![10])) // the return target
                    }
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    assert!(
                        options.len() <= 1,
                        "one OnPlay frame, not two reorderable halves"
                    );
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::state::restriction_active(c, &reg, 11, Restriction::Suspend),
            "the opponent's Tamer can't suspend (played by effect)"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the ≤Lv4 Digimon still returned"
        );
    }

    #[test]
    fn invoked_on_play_does_not_reuse_an_old_effect_play() {
        static INVOKER: CardDef = CardDef {
            number: "T-INVOKE",
            name: "Invoke",
            card_type: CardType::Option,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ActivateEffectBox {
                            target_iid: ctx.game.test_reference(2),
                            when: When::OnPlay,
                            include_under: false,
                            only_bottom: false,
                            only_top_under: false,
                            invocation: crate::EffectInvocationData::default(),
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &INVOKER, &OPP4, &OPPTAM]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 5;
        game.turn_count = 3;
        game.next_iid = 20;
        game.players[0].hand = vec!["T-INVOKE".into()];
        game.players[0]
            .battle
            .push(inst(2, &["BT24-023"]).with_entered_by_effect(true));
        game.players[1].battle.push(inst(10, &["T-OPP4"]));
        game.players[1].battle.push(inst(11, &["T-OTAM"]));
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            engine.decision().unwrap().prompt.label.as_ref(),
            Some(RETURN_PICK.text())
        );
        assert_eq!(
            engine.answer_choice(Answer::Iids(vec![10])),
            StepResult::Idle
        );
        assert!(!crate::state::restriction_active(
            engine.committed(),
            &reg,
            11,
            Restriction::Suspend
        ));
        assert!(
            !engine.committed().players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10)
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // Lanamon into Calmaramon returns 1 opponent ≤Lv4 Digimon to the deck bottom.
    #[test]
    fn when_digivolving_returns_le4() {
        let reg = Registry::new(vec![&CARD, &LANAMON, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LANA"]));
        g.players[0].hand = vec!["BT24-023".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // cheapest line
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the ≤Lv4 Digimon returned"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OPP4"),
            "returned to the bottom of the deck"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
