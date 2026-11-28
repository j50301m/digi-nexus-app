//! BT14-049 Lillymon ACE（リリモンACE） — Digimon / Green / Lv.5 / DP 8000 / play 4 / digivolve Green 3 from Lv.4
//!   / Ultimate / Data
//! Traits: Fairy
//! [Effect]
//!   {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] Suspend 1 of your opponent's Digimon. Then, you may return 1 of your
//!     opponent's suspended Digimon with 5000 DP or less to the bottom of the deck.
//!   [Special Rule] ＜Overflow (-3)＞ (When this card would move from the battle area or under a card
//!     to another area, lose 3 memory.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §16-26, §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_049::RETURN_PICK;
use crate::decision::prompt::catalog::bt14_049::SUSPEND_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT14-049");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let first = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_PICK,
    )?;
    match first {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| return_suspended(ctx),
        )),
        None => return_suspended(ctx),
    }
}

fn return_suspended(ctx: &Ctx) -> RunResult {
    let candidates = ctx.all_digimons(Filter::opponent_digimon().suspended(true).max_dp(5000));
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let chosen = ctx.pick_from_iids_prompt(candidates, 0, 1, &RETURN_PICK)?;
    Ok(ops_or_nothing(
        Simultaneous::ReturnToDeck {
            targets: chosen,
            top: false,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-049",
    name: "リリモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "Lillymon" too.
    also_named: &["リリモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Suspend 1 of your opponent's Digimon. Then, you may return 1 of your opponent's suspended Digimon with 5000 DP or less to the bottom of the deck.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、DP5000以下のレスト状態の相手のデジモン1体をデッキの下に戻せる。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，將對方1隻DP值5000以下休息狀態的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，可以将对方1只DP不高于5000且处于休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Greenmon4",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SMALL_FOE: CardDef = CardDef {
        number: "T-SFOE",
        name: "Smallfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BFOE",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_and_alias() {
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(crate::test_name_is(&CARD, "リリモン"));
    }

    // [On Play]: suspend a ≤5000-DP opp, then return it (now suspended, ≤5000) to the deck bottom.
    #[test]
    fn on_play_suspends_then_returns_low_dp() {
        let reg = Registry::new(vec![&CARD, &SMALL_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-049".into()];
        g.players[1].battle.push(inst(10, &["T-SFOE"], false)); // 5000, unsuspended
        g.players[1].battle.push(inst(11, &["T-BFOE"], false)); // 8000
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&10) && options.len() > 1 =>
                {
                    e.answer_choice(Answer::Iids(vec![10])) // suspend the 5000 foe
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // return it
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000 foe was returned to the deck"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "one card added to the bottom of the deck"
        );
    }

    // effects[2] [When Digivolving]: digivolving into Lillymon ACE shares the same body.
    #[test]
    fn when_digivolving_suspends_then_returns_low_dp() {
        let reg = Registry::new(vec![&CARD, &SRC4, &SMALL_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].hand = vec!["BT14-049".into()];
        g.players[0].deck = vec!["T-SRC4".into()];
        g.players[1].battle.push(inst(10, &["T-SFOE"], false));
        let deck_before = g.players[1].deck.len();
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was returned via the [When Digivolving] box"
        );
        assert_eq!(c.players[1].deck.len(), deck_before + 1);
    }

    // effects[0] {Hand}[Counter] <Blast Digivolve>: blast-digivolve a legal source into ACE for free.
    #[test]
    fn blast_counter_from_hand_during_attack() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        static ATK49: CardDef = CardDef {
            number: "T-ATK49",
            name: "Atk49mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &ATK49]);
        g.players[0].battle.push(inst(1, &["T-ATK49"], false));
        let mut src = inst(2, &["T-SRC4"], false);
        src.suspended = true;
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["BT14-049".into()];
        g.players[1].deck = vec!["T-SRC4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional return
                DecisionKind::ChooseDigimon { options, min, .. } if min > 0 => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst2 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst2.stack(),
            vec!["T-SRC4", "BT14-049"],
            "blast-digivolved into Lillymon ACE"
        );
    }
    #[test]
    fn prevented_suspend_only_returns_the_already_suspended_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL_FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into()];
        let mut blocked = inst(10, &[SMALL_FOE.number], false);
        blocked.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle = vec![blocked, inst(11, &[SMALL_FOE.number], true)];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });

        let mut saw_return = false;
        for _ in 0..20 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon {
                    options, min: 0, ..
                } => {
                    assert!(
                        !e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .suspended
                    );

                    assert_eq!(
                        options,
                        vec![11],
                        "a selected but blocked suspend is not a rested target"
                    );
                    saw_return = true;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(saw_return);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 11));
        assert_eq!(
            e.committed().players[1].deck,
            vec![SMALL_FOE.number.to_string()]
        );
    }
}
