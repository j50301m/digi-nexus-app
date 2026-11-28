//! BT11-112 Rina Shinomiya（四ノ宮リナ） — Blue Tamer, play cost 3.
//! Effect: [On Play] Until the end of your opponent's turn, 1 of your Digimon with [Veemon] or
//!           [Veedramon] in its name gains ＜Blocker＞ and ＜Evade＞.
//!         [All Turns] When one of your Digimon with [Veedramon] in its name becomes suspended, by
//!           suspending this Tamer, activate 1 of that Digimon's [When Digivolving] effects.
//!         [Your Turn][Once Per Turn] When one of your blue Digimon becomes unsuspended, gain 1 memory.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: Q2142, Q2143, §13-1-8-2, §15-7.

use crate::card_query::catalog::bt11_112 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_112::INVOKE_PICK;
use crate::decision::prompt::catalog::bt11_112::ON_PLAY_PICK;
use crate::decision::prompt::catalog::bt11_112::SUSPEND_GATE;

/// "[Veemon] or [Veedramon] in its name" — the instance-aware single-source name read (honouring an
/// M1 override); the Digimon TYPE guard rides on `Filter::your_digimon()` at the call site.
fn veemon_or_veedramon_iid(ctx: &Ctx, iid: Iid) -> bool {
    ctx.matches_name(&iid, &query::NAME_CONTAINS_VEEMON)
        || ctx.matches_name(&iid, &query::PRINTED_1)
}

fn on_play_grant(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon with [Veemon] or [Veedramon] in its name" — an optional labeled pick.
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| veemon_or_veedramon_iid(ctx, iid.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &ON_PLAY_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = Duration::UntilEndOfOpponentsNextTurn;
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Evade,
            duration: dur,
        },
    ]))
}

const ON_VEEDRAMON_SUSPENDED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        let subjects: Vec<Iid> = members
            .iter()
            .filter(|m| {
                m.owner == ctx.controller
                    && m.facts.is_digimon
                    && m.facts.matches_name(&query::PRINTED_1)
            })
            .map(|m| m.iid.clone())
            .collect();
        if subjects.is_empty() {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: "by suspending this Tamer" — unpayable if the Tamer is already suspended or
        // suspend-restricted (then the whole effect does nothing, incl. the box invoke).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // Q2142: the suspend happens once opted in EVEN IF the Digimon has no [When Digivolving] effect —
        // so the gate is offered whenever the cost is payable; the box invoke no-ops if there is none.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Suspended { members } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };
            let subjects: Vec<Iid> = members
                .iter()
                .filter(|m| {
                    m.owner == ctx.controller
                        && m.facts.is_digimon
                        && m.facts.matches_name(&query::PRINTED_1)
                })
                .map(|m| m.iid.clone())
                .collect();

            let candidates: Vec<Iid> = subjects
                .into_iter()
                .filter(|iid| ctx.has_invocable_held_effect(iid, When::WhenDigivolving))
                .collect();
            let selected = match candidates.as_slice() {
                [only] => Some(only.clone()),
                _ => ctx
                    .pick_from_iids_prompt(candidates, 1, 1, &INVOKE_PICK)?
                    .first()
                    .cloned(),
            };
            let Some(iid) = selected else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                // Q2143: invoke a held effect, including gained or inherited boxes.
                Op::ActivateEffectBox {
                    target_iid: iid,
                    invocation: EffectInvocation {
                        as_this_effect: None,

                        all_boxes: false,
                        under_card: None,
                        optional: false,
                    },
                    when: When::WhenDigivolving,
                    include_under: false,
                    only_bottom: false,
                    only_top_under: false,
                },
            ]))
        }),
    }),
};

fn on_blue_unsuspended(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller && m.facts.is_digimon && m.facts.colors.contains(&Color::Blue)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-112",
    name: "四ノ宮リナ",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Until the end of your opponent's turn, 1 of your Digimon with [Veemon] or [Veedramon] in its name gains ＜Blocker＞ and ＜Evade＞.",
                "【登場時】次の相手のターン終了まで、名称に「ブイモン」か「ブイドラモン」を含む自分のデジモン1体は≪ブロッカー≫と≪回避≫を得る。",
                "【登場時】在下一個對方回合結束前，我方1隻名稱包含「V仔獸」或「V龍獸」的數碼寶貝獲得《格擋》和《回避》。",
                "【登场时】直到下个对方的回合结束为止，我方1只名称中包含“V仔兽”或“V龙兽”的数码宝贝获得《阻挡者》和《回避》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Digimon with [Veedramon] in its name becomes suspended, by suspending this Tamer, activate 1 of that Digimon's [When Digivolving] effects.",
                "【お互いのターン】名称に「ブイドラモン」を含む自分のデジモンがレストしたとき、このテイマーをレストさせることで、そのデジモンの【進化時】効果1つを発揮する。",
                "【雙方回合】我方名稱包含「V龍獸」的數碼寶貝休息時，使此馴獸師休息，發揮該數碼寶貝1項【進化時】的效果。",
                "【双方的回合】当我方名称中包含“V龙兽”的数码宝贝转换为休息状态时，可将此驯兽师转换为休息状态，并发动该数码宝贝的1个【进化时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your blue Digimon becomes unsuspended, gain 1 memory.",
                "【自分のターン】[ターンに1回]青の自分のデジモンがアクティブになったとき、メモリー+1。",
                "【我方回合】［每回合1次］我方藍色數碼寶貝為活動狀態時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的蓝色数码宝贝转换为活跃状态时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_grant(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_VEEDRAMON_SUSPENDED_STAGES,
            },
        ),
        Effect::new(
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_blue_unsuspended(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Veedramon] Digimon whose [When Digivolving] DRAWS 1 (the invoke canary).
    fn veedramon_when_digivolving_draw(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }
    static VEEDRAMON: CardDef = CardDef {
        number: "T-VEED",
        name: "ブイドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| veedramon_when_digivolving_draw(ctx),
            },
        )],
        ..CardDef::EMPTY
    };
    static VEEMON: CardDef = CardDef {
        number: "T-VEE",
        name: "ブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A friendly [Main] source that suspends iid 10 (drives the WhenSuspended reactor).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: grant a [Veemon] Digimon ＜Blocker＞ + ＜Evade＞.
    #[test]
    fn on_play_grants_blocker_and_evade() {
        let reg = Registry::new(vec![&CARD, &VEEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-VEE"], false));
        g.players[0].hand = vec!["BT11-112".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "[Veemon] gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Evade),
            "[Veemon] gained ＜Evade＞"
        );
    }

    // [All Turns]: a [Veedramon] becoming suspended lets Rina suspend herself to activate its
    // [When Digivolving] (draws 1).
    #[test]
    fn veedramon_suspend_invokes_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &VEEDRAMON, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-112"], false)); // Rina, unsuspended
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // the suspender
        g.players[0].battle.push(inst(10, &["T-VEED"], false)); // the [Veedramon] to be suspended
        g.players[0].deck = vec!["T-VEE".into(); 5];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "[Veedramon] suspended"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Rina suspended (cost)"
        );
        assert_eq!(
            deck_before - c.players[0].deck.len(),
            1,
            "the invoked [When Digivolving] drew 1"
        );
    }

    // [Your Turn][OPT]: a blue Digimon becoming unsuspended gains 1 memory.
    #[test]
    fn blue_unsuspend_gains_memory() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-112"], false)); // Rina (carries the OPT box)
        g.players[0].battle.push(inst(2, &["T-VEE"], true)); // a suspended blue Digimon
        // Drive an unsuspend of the blue Digimon via an effect.
        static UNSUS: CardDef = CardDef {
            number: "T-UNS",
            name: "Unsusmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(2),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg2 = Registry::new(vec![&CARD, &VEEMON, &UNSUS]);
        g.players[0].battle.push(inst(3, &["T-UNS"], false));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg2);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "blue Digimon unsuspended"
        );
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "gained 1 memory on the blue unsuspend"
        );
    }

    // [Security]: play this Tamer without paying its memory cost.
    #[test]
    fn security_plays_this_card_free() {
        static ATTACKER112: CardDef = CardDef {
            number: "T-ATK112",
            name: "Atkmon112",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER112]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-ATK112"], false));
        g.players[1].security = vec!["BT11-112".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT11-112")),
            "Rina was played from security"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem,
            "played without paying its memory cost"
        );
    }
}
