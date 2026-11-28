//! BT9-089 Daigo Nishijima（西島大吾） — Black Tamer, play cost 3.
//! Effect: [All Turns] When an opponent's Digimon becomes unsuspended during a main phase, you may
//!           suspend this Tamer to gain 1 memory.
//!         [Your Turn] When one of your Digimon digivolves into a black level 6 Digimon, it gains
//!           ＜Blocker＞ until the end of your opponent's turn. (When an opponent's Digimon attacks,
//!           you may suspend this Digimon to force the opponent to attack it instead.)
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: §4-13-1-1, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_089::SUSPEND_GATE;

const ON_OPP_UNSUSPENDS_IN_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Unsuspended { members } = &ctx.event else {
            return false;
        };
        if !members.iter().any(|m| {
            m.owner != ctx.controller && m.facts.is_digimon && ctx.game.phase() == Phase::Main
        }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

fn when_you_digivolve(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "one of YOUR Digimon digivolves into a black level 6 Digimon": the digivolving instance must be
    // the controller's; the new top is black (EFFECTIVE colour, NEW-5) AND printed level 6.
    if crate::find_instance(ctx.game, &dv).is_none_or(|(p, _)| p != ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    if !ctx
        .game
        .effective_colors(ctx.registry, &dv)
        .contains(&Color::Black)
    {
        return Ok(Outcome::Nothing);
    }
    if top_level(ctx.game, ctx.registry, dv.clone()) != 6 {
        return Ok(Outcome::Nothing);
    }
    // MANDATORY grant — no "you may", no suspend cost.
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![dv],
        keyword: Kw::Blocker,
        duration: Duration::UntilNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-089",
    name: "西島大吾",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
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
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an opponent’s Digimon becomes unsuspended during a main phase, you may suspend this Tamer to gain 1 memory.",
                "【お互いのターン】相手のデジモンがメインフェイズでアクティブになったとき、このテイマーをレストさせることで、メモリー+1。",
                "【雙方回合】對方的數碼寶貝在主要階段為活動狀態時，使此馴獸師休息，記憶體+1。",
                "【双方的回合】当对方的数码宝贝在主要阶段中转换为活跃状态时，可将此驯兽师转换为休息状态，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into a black level 6 Digimon, it gains ＜Blocker＞ until the end of your opponent’s turn. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【自分のターン】自分のデジモンが黒のLv.6のデジモンに進化したとき、次の相手のターン終了まで、そのデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンをレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【我方回合】我方數碼寶貝進化成黑色Lv.6的數碼寶貝時，在下一個對方回合結束前，該數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，使此數碼寶貝休息，並將攻擊對象變為此數碼寶貝）。",
                "【我方的回合】当我方数码宝贝进化成Lv.6的黑色数码宝贝时，直到下个对方的回合结束为止，该数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenUnsuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_OPP_UNSUSPENDS_IN_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_you_digivolve(ctx),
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

    // A black Lv.5 base.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A black Lv.6 with a digivolve line from a black Lv.5.
    static BLACK6: CardDef = CardDef {
        number: "T-B6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A RED Lv.6 with a digivolve line from a black Lv.5 (does NOT get Blocker — not black).
    static RED6: CardDef = CardDef {
        number: "T-R6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Your Turn]: digivolving into a black Lv.6 → it gains ＜Blocker＞ (mandatory).
    #[test]
    fn digivolve_into_black_lv6_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLACK6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 13;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-089")); // Tamer
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-B6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the digivolved black Lv.6 gained ＜Blocker＞"
        );
    }

    // [Your Turn]: digivolving into a RED Lv.6 does NOT grant Blocker.
    #[test]
    fn digivolve_into_red_lv6_no_blocker() {
        let reg = Registry::new(vec![&CARD, &BASE, &RED6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 13;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-089"));
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-R6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 2, Property::Blocker),
            "a red Lv.6 does not gain ＜Blocker＞"
        );
    }

    // [All Turns]: an opponent's Digimon unsuspends during a main phase → suspend the Tamer, +1 memory.
    #[test]
    fn opp_unsuspend_in_main_suspends_tamer_for_memory() {
        // Unsuspend the opponent in Main to exercise the Tamer trigger.
        static UNSUSPENDER: CardDef = CardDef {
            number: "T-UNS",
            name: "Unsmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0), // cost 0 so only the Tamer box's +1 moves memory (isolate the gain)
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend {
                                iid: ctx.game.test_reference(10),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &UNSUSPENDER, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT9-089")); // Tamer
        let mut opp = on_field(10, "T-BASE");
        opp.suspended = true; // opponent's suspended Digimon
        g.players[1].battle.push(opp);
        g.players[0].hand = vec!["T-UNS".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        assert!(crate::memory_from(c, 0) > before, "gained memory");
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-BASE"));
        g.players[0].security = vec!["BT9-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT9-089")),
            "Daigo was played from security for free"
        );
    }
}
