//! BT19-085 Henry Wong（李健良） — Green Tamer, play cost 3.
//! Effect: [Start of Your Main Phase] If you have a Digimon with [Terriermon], [Gargomon] or
//!           [Rapidmon] in its name, gain 1 memory.
//!         [All Turns] When any of your Digimon digivolve into a green Digimon, by suspending this
//!           Tamer, suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//!
//! Whole-card ownership: three boxes.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-7-5.

use crate::card_query::catalog::bt19_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_085::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt19_085::SUSPEND_PICK;

/// "[Terriermon], [Gargomon] or [Rapidmon] in its name" — §A7 alias-aware substring.
fn terrier_line(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_TERRIERMON)
        || d.matches_name(&query::NAME_CONTAINS_GARGOMON)
        || d.matches_name(&query::NAME_CONTAINS_RAPIDMON)
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if !controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| terrier_line(d)) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        // "one of YOUR Digimon digivolves into a green Digimon": the digivolving instance is the
        // controller's, and its new top's EFFECTIVE colours include green.
        if crate::find_instance(ctx.game, &dv).is_none_or(|(p, _)| p != ctx.controller) {
            return false;
        }
        if !ctx
            .game
            .effective_colors(ctx.registry, &dv)
            .contains(&Color::Green)
        {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer: unavailable if already suspended / locked. §15-7-5: the
        // opponent Digimon to suspend is the BENEFIT's candidate — an empty board does not withhold it.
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
            let Event::Digivolved { iid: _dv, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-085",
    name: "李健良",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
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
                "[Security] Play this card without paying the cost.",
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
                "[Start of Your Main Phase] If you have a Digimon with [Terriermon], [Gargomon] or [Rapidmon] in its name, gain 1 memory.",
                "【自分のメインフェイズ開始時】名称に「テリアモン」/「ガルゴモン」/「ラピッドモン」を含む自分のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方名稱包含「大耳獸」/「加魯哥獸」/「拉比獸」的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若我方场上存在名称中包含“梗犬兽”/“加鲁哥兽”/“拉比兽”的数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your Digimon digivolve into a green Digimon, by suspending this Tamer, suspend 1 of your opponent's Digimon.",
                "【お互いのターン】自分のデジモンが緑のデジモンに進化したとき、このテイマーをレストさせることで、相手のデジモン1体をレストさせる。",
                "【雙方回合】我方數碼寶貝進化成綠色數碼寶貝時，使此馴獸師休息，使對方1隻數碼寶貝休息。",
                "【双方的回合】当我方的数码宝贝进化成绿色数码宝贝时，可将此驯兽师转换为休息状态，并将对方的1只数码宝贝转换为休息状态。",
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
                turn: TurnScope::Always,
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

    static TERRIERMON: CardDef = CardDef {
        number: "T-TERR",
        name: "テリアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A green Lv.3 base + its green Lv.4 evolution (opens the digivolve-into-green window).
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A BLACK Lv.4 (digivolves from green Lv.3) — does NOT open the window (not green).
    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Main Phase]: a [Terriermon]-named Digimon in play → +1 memory.
    #[test]
    fn start_of_main_gains_memory_with_terrier_line() {
        let reg = Registry::new(vec![&CARD, &TERRIERMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase reaches Main
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT19-085"));
        g.players[0].battle.push(on_field(2, "T-TERR"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "[Terriermon] in play → +1 memory"
        );
    }

    // [Start of Your Main Phase]: no Terrier-line Digimon → no memory.
    #[test]
    fn start_of_main_no_gain_without_terrier_line() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT19-085"));
        g.players[0].battle.push(on_field(2, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            0,
            "no Terrier line → +0"
        );
    }

    // [All Turns]: digivolving into a green Digimon → suspend Henry + 1 opponent Digimon.
    #[test]
    fn digivolve_into_green_suspends_tamer_and_opponent() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &GREEN4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT19-085")); // Henry
        g.players[0].battle.push(on_field(2, "T-G3"));
        g.players[0].hand = vec!["T-G4".into()];
        g.players[1].battle.push(on_field(10, "T-FOE"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
            "Henry suspended (the §15-7 cost)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the opponent's Digimon was suspended"
        );
    }

    // §15-7-5: an opponent with no Digimon is the benefit being empty — the cost's gate is still
    // offered, Henry really suspends, and no "processing condition unmet" is reported.
    #[test]
    fn the_suspend_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &GREEN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT19-085"));
        g.players[0].battle.push(on_field(2, "T-G3"));
        g.players[0].hand = vec!["T-G4".into()];
        // p1 has no Digimon at all.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SUSPEND_GATE)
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
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the suspend gate was still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [All Turns]: digivolving into a NON-green Digimon does not open the window.
    #[test]
    fn digivolve_into_non_green_does_not_offer() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &BLACK4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(on_field(1, "BT19-085"));
        g.players[0].battle.push(on_field(2, "T-G3"));
        g.players[0].hand = vec!["T-B4".into()];
        g.players[1].battle.push(on_field(10, "T-FOE"));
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
            "a non-green digivolve target does not open the window"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Henry stays unsuspended"
        );
    }

    // [Security]: play Henry for free off a security check.
    #[test]
    fn security_plays_henry_free() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(on_field(1, "T-FOE"));
        g.players[0].security = vec!["BT19-085".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-085")),
            "Henry played from security for free"
        );
    }
}
