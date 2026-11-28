//! BT8-088 Davis Motomiya & Ken Ichijoji（本宮大輔＆一乗寺賢） — Blue/Green Tamer, play cost 4.
//! Effect: [Start of Your Main Phase] If you have a blue Digimon in play, gain 1 memory. If you have
//!           a green Digimon in play, gain 1 memory.
//!         [Your Turn] When one of your Digimon digivolves into a Digimon with 2 or more colors, you
//!           may suspend this Tamer to unsuspend that Digimon.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Whole-card ownership: three boxes.
//!
//! References: Q1766, Q1767, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_088::SUSPEND_GATE;

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Blue))
        .is_empty()
    {
        gain_with_green(ctx)
    } else {
        Ok(Outcome::then_sequence(
            vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }],
            |ctx, _| gain_with_green(ctx),
        ))
    }
}

fn gain_with_green(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Green))
        .is_empty()
    {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    }
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // The M5 sweep delivers `Event::Digivolved { iid }` for the digivolved instance; "into a Digimon
        // with 2 or more colors" reads the new top's EFFECTIVE colours.
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        // "one of YOUR Digimon": the digivolving instance must be the controller's (the sweep reaches
        // both players' other instances, so scope explicitly).
        if crate::find_instance(ctx.game, &dv).is_none_or(|(p, _)| p != ctx.controller) {
            return false;
        }
        if ctx.game.effective_colors(ctx.registry, &dv).len() < 2 {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer.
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
            let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: dv }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT8-088",
    name: "本宮大輔＆一乗寺賢",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Green],
    play_cost: CardNumber::new(4),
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
                "[Start of Your Main Phase] If you have a blue Digimon in play, gain 1 memory. If you have a green Digimon in play, gain 1 memory.",
                "【自分のメインフェイズ開始時】青の自分のデジモンがいるとき、メモリー+1。緑の自分のデジモンがいるとき、メモリー+1。",
                "【我方主要階段開始時】場上存在我方藍色數碼寶貝時，記憶體+1。場上存在我方綠色數碼寶貝時，記憶體+1。",
                "【我方的主要阶段开始时】当我方的场上存在蓝色数码宝贝时，内存值+1。当我方的场上存在绿色数码宝贝时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your Digimon digivolves into a Digimon with 2 or more colors, you may suspend this Tamer to unsuspend that Digimon.",
                "【自分のターン】自分のデジモンが2色以上のデジモンに進化したとき、このテイマーをレストさせることで、そのデジモンをアクティブにする。",
                "【我方回合】我方數碼寶貝進化成2色以上的數碼寶貝時，使此馴獸師休息，該數碼寶貝置為活動狀態。",
                "【我方的回合】当我方数码宝贝进化成颜色为2种或更多的数码宝贝时，可将此驯兽师转换为休息状态，并将该数码宝贝转换为活跃状态。",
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
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_YOU_DIGIVOLVE_STAGES,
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

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN: CardDef = CardDef {
        number: "T-GRN",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 base that digivolves into the 2-color Lv.5.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 2-color (blue/green) Lv.5 with a digivolve line from a blue Lv.4.
    static TWO_COLOR: CardDef = CardDef {
        number: "T-2C",
        name: "Twocolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A mono-color (blue) Lv.5 with a digivolve line from a blue Lv.4 (must NOT open the window).
    static ONE_COLOR: CardDef = CardDef {
        number: "T-1C",
        name: "Onecolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Main Phase]: both a blue AND a green Digimon → +2 memory (Q1766/Q1767).
    #[test]
    fn start_of_main_gains_two_with_blue_and_green() {
        let reg = Registry::new(vec![&CARD, &BLUE, &GREEN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // Unsuspend->Draw->Breeding->Main: one AdvancePhase from Breeding reaches Main
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT8-088"));
        g.players[0].battle.push(on_field(2, "T-BLU"));
        g.players[0].battle.push(on_field(3, "T-GRN"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            2,
            "blue +1 and green +1 = +2"
        );
    }

    // [Start of Your Main Phase] (Q1767): a SINGLE blue/green multicolor Digimon satisfies BOTH
    // clauses → +2.
    #[test]
    fn start_of_main_single_multicolor_gains_two() {
        let reg = Registry::new(vec![&CARD, &TWO_COLOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // Unsuspend->Draw->Breeding->Main: one AdvancePhase from Breeding reaches Main
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT8-088"));
        g.players[0].battle.push(on_field(2, "T-2C")); // one blue/green Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            2,
            "one blue/green Digimon satisfies both clauses"
        );
    }

    // [Start of Your Main Phase]: only a blue Digimon → +1 (one clause).
    #[test]
    fn start_of_main_gains_one_with_only_blue() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // Unsuspend->Draw->Breeding->Main: one AdvancePhase from Breeding reaches Main
        g.turn_count = 3;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT8-088"));
        g.players[0].battle.push(on_field(2, "T-BLU"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(crate::memory_from(e.committed(), 0), 1, "only blue → +1");
    }

    // [Your Turn]: digivolving INTO a 2-color Digimon → suspend the Tamer, unsuspend that Digimon.
    #[test]
    fn digivolve_into_two_color_suspends_tamer_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &BASE, &TWO_COLOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT8-088")); // Tamer (unsuspended)
        let mut base = on_field(2, "T-BASE");
        base.suspended = true; // suspended base → after digivolve it stays suspended until unsuspended
        g.players[0].battle.push(base);
        g.players[0].hand = vec!["T-2C".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true)); // suspend the Tamer to unsuspend the digivolved Digimon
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
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the digivolved Digimon was unsuspended"
        );
    }

    // [Your Turn]: digivolving INTO a mono-color Digimon does NOT open the window.
    #[test]
    fn digivolve_into_mono_color_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &BASE, &ONE_COLOR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT8-088"));
        g.players[0].battle.push(on_field(2, "T-BASE"));
        g.players[0].hand = vec!["T-1C".into()];
        let mut e = Engine::new(g, &reg);
        let mut gates = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                gates += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            gates, 0,
            "a mono-color digivolve target does not open the window"
        );
    }

    // [Security]: play this Tamer for free off a security check.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &BLUE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-BLU"));
        g.players[0].security = vec!["BT8-088".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT8-088")),
            "Davis & Ken was played from security for free"
        );
    }
}
