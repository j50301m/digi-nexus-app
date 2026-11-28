//! ST24-14 Yoshino Fujieda & Keenan Crier（藤枝淑乃＆イクト） — Green/Purple Tamer, play cost 4, [DATA SQUAD].
//! Effect: [Start of Your Main Phase] [On Play] You may place the top card of your deck face
//!         down under this Tamer. Then, if your opponent has a Digimon, gain 1 memory.
//!         [All Turns] When effects trash cards from under this Tamer, by suspending this
//!         Tamer, suspend 1 of your opponent's Digimon.
//!         ＜Rule＞ Name: Also treated as [Yoshino Fujieda]/[Keenan Crier].
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//! JA effect: 【自分のメインフェイズ開始時】【登場時】自分のデッキの上から1枚をこのテイマーの下に
//!            裏向きで置ける。その後、相手のデジモンがいるなら、メモリー+1。
//!            【お互いのターン】このテイマーの下のカードが効果で破棄されたとき、このテイマーを
//!            レストさせることで、相手のデジモン1体をレストさせる。
//!            〈ルール〉名称:「藤枝淑乃」/「イクト」としても扱う。
//!
//! References: §1-3-3, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_14::PLACE_GATE;
use crate::decision::prompt::catalog::st24_14::SUSPEND_GATE;
use crate::decision::prompt::catalog::st24_14::SUSPEND_TARGET;

// [Start of Your Main Phase] [On Play] You may place the top deck card face down under this
// Tamer. Then (independent), if your opponent has a Digimon, gain 1 memory.
fn place_top_then_memory(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.deck_len(ctx.controller) > 0 && ctx.pick_yesno_prompt(&PLACE_GATE)? {
        Ok(Outcome::then_sequence(
            vec![Op::PlaceUnderTamerFacedownFromDeckTop { tamer: self_iid }],
            |ctx, _| memory_after_place(ctx),
        ))
    } else {
        memory_after_place(ctx)
    }
}

// Independent even when placement was declined, unavailable, or failed.
fn memory_after_place(ctx: &Ctx) -> RunResult {
    Ok(
        if controls_field_digimon(ctx.game, ctx.registry, ctx.controller ^ 1, |_| true) {
            Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }])
        } else {
            Outcome::Nothing
        },
    )
}

// [All Turns] When effects trash cards from under this Tamer, by suspending this Tamer,
// suspend 1 of your opponent's Digimon.
const UNDER_TRASHED_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // [All Turns] — no turn gate (ja 【お互いのターン】, unlike ST24-13).
        // Self-trigger: the event names THIS Tamer (engine-keyed; re-checked defensively).
        if !ctx
            .event
            .tamer_stored_trashes()
            .any(|(tamer, _)| tamer == self_iid)
        {
            return false;
        }
        // "by suspending this Tamer" — §15-7-4 fail-closed: an already-suspended or
        // suspend-restricted Tamer can't pay. §15-7-5: an opponent Digimon to suspend is
        // not part of that test.
        if is_suspended(ctx.game, &self_iid) || ctx.restricted(&self_iid, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let targets = Filter::opponent_digimon();

            let Some(target) = ctx.pick_digimon_prompt(targets, false, &SUSPEND_TARGET)? else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST24-14",
    name: "藤枝淑乃＆イクト",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::DATA_SQUAD],
    // ＜Rule＞ Name: Also treated as [Yoshino Fujieda]/[Keenan Crier].
    also_named: &["藤枝淑乃", "イクト"],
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
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] You may place the top card of your deck face down under this Tamer. Then, if your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分のデッキの上から1枚をこのテイマーの下に裏向きで置ける。その後、相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】【登場時】可以從我方卡組上面將1張卡片背面朝上放置在此馴獸師下面。之後，若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】【登场时】可以将我方卡组最上方的1张卡牌正面朝下置于此驯兽师最下方。此后，若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When effects trash cards from under this Tamer, by suspending this Tamer, suspend 1 of your opponent's Digimon.＜Rule＞ Name: Also treated as [Yoshino Fujieda]/[Keenan Crier].",
                "【お互いのターン】このテイマーの下のカードが効果で破棄されたとき、このテイマーをレストさせることで、相手のデジモン1体をレストさせる。",
                "【雙方回合】此馴獸師下面的卡片因效果被廢除時，使此馴獸師休息，使對方1隻數碼寶貝休息。",
                "【双方的回合】当此驯兽师下方的卡牌因效果被丢弃时，可将此驯兽师转换为休息状态，并将对方的1只数码宝贝转换为休息状态。",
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
                run: |ctx| place_top_then_memory(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_top_then_memory(ctx),
            },
        ),
        Effect::staged(
            When::UnderTamerTrashed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &UNDER_TRASHED_REACTOR_STAGES,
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

    #[test]
    fn resting_control_an_already_rested_tamer_cannot_pay_its_suspension() {
        use crate::card_deadline_test_support as witness;
        use crate::decision::prompt::catalog::st24_11::{LOCK_GATE, SUSPEND_PICK};
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            let mut tamer = witness::instance(2, &["ST24-14"]);
            tamer.suspended = true;
            tamer.set_stored_facedown(vec!["ST5-02".into()]);
            game.players[owner].battle = vec![witness::instance(1, &["ST24-11"]), tamer];
            game.players[1 - owner].battle[1] = witness::instance(11, &["ST1-03"]);
            let mut engine = Engine::new(game, &registry);
            let mut step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                },
            );
            for _ in 0..8 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let question = engine.decision().unwrap();
                let label = question
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(question.prompt.label.as_ref());
                assert_ne!(
                    label,
                    Some(SUSPEND_GATE.text()),
                    "an already rested Tamer cannot pay a rest cost"
                );
                let answer = if let DecisionKind::ChoosePendingEffect { options } = &question.kind {
                    Answer::Number(options.len() as i32)
                } else if label == Some(SUSPEND_PICK.text()) {
                    if matches!(question.kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else {
                        Answer::Iids(vec![])
                    }
                } else if label == Some(LOCK_GATE.text()) {
                    Answer::Iids(vec![2])
                } else {
                    panic!("unexpected unpayable-cost control {question:?}");
                };
                step = witness::answer(&mut engine, &registry, answer);
            }
            assert_eq!(step, StepResult::Idle);
            assert!(
                engine.committed().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .stored_facedown()
                    .is_empty()
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(2))));
        }
    }

    #[test]
    fn resting_target_public_stored_card_payment_keeps_the_rested_benefit_target() {
        use crate::card_deadline_test_support as witness;
        use crate::decision::prompt::catalog::st24_11::{LOCK_GATE, SUSPEND_PICK};
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            let mut tamer = witness::instance(2, &["ST24-14"]);
            tamer.set_stored_facedown(vec!["ST5-02".into()]);
            game.players[owner].battle = vec![witness::instance(1, &["ST24-11"]), tamer];
            game.players[1 - owner].battle[1] = witness::instance(11, &["ST1-03"]);
            let mut engine = Engine::new(game, &registry);
            let mut step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                },
            );
            let mut saw_benefit = false;
            for _ in 0..12 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let question = engine.decision().unwrap();
                let label = question
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(question.prompt.label.as_ref());
                let answer = if let DecisionKind::ChoosePendingEffect { options } = &question.kind {
                    Answer::Number(options.len() as i32)
                } else if question.prompt.label.as_ref() == Some(SUSPEND_TARGET.text()) {
                    witness::assert_iid_pick(&engine, SUSPEND_TARGET.text(), &[10, 11]);
                    assert!(
                        engine.game().players[owner]
                            .battle
                            .iter()
                            .any(|i| i.iid == 2 && i.suspended)
                    );
                    saw_benefit = true;
                    Answer::Iids(vec![10])
                } else if label == Some(SUSPEND_PICK.text()) {
                    if matches!(question.kind, DecisionKind::Optional { .. }) {
                        Answer::Optional(None)
                    } else {
                        Answer::Iids(vec![])
                    }
                } else if label == Some(LOCK_GATE.text()) {
                    Answer::Iids(vec![2])
                } else if label == Some(SUSPEND_GATE.text()) {
                    Answer::Bool(true)
                } else {
                    panic!("unexpected real stored-card payment {question:?}");
                };
                step = witness::answer(&mut engine, &registry, answer);
            }
            assert!(saw_benefit);
            assert_eq!(step, StepResult::Idle);
            assert!(
                engine.committed().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .unwrap()
                    .stored_facedown()
                    .is_empty()
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
        }
    }

    // A plain opponent Digimon — the reactor's suspend target / "opponent has a Digimon".
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A fixture whose `[Main]` is an EFFECT trashing the bottom stored card of Tamer iid 5.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashUnderTamerFacedownBottom {
                            tamer: ctx.game.test_reference(5),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &OPP, &TRASHER])
    }

    // [On Play] mirror of the twin: the placement is stored and the independent memory gain
    // runs (the opponent has a Digimon).
    #[test]
    fn on_play_places_and_gains_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[0].hand = vec!["ST24-14".into()];
        g.players[0].deck = vec!["T-D".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(PLACE_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("ST24-14"))
            .expect("the Tamer entered play");
        assert_eq!(tamer.stored_facedown(), vec!["T-D".to_string()]);
        assert_eq!(c.memory, 10 - 4 + 1, "paid 4, gained 1");
    }

    // effect[0] [Start of Your Main Phase]: same place-top-then-memory body, driven by an
    // actual phase advance into Main.
    #[test]
    fn start_of_main_places_and_gains_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(5, &["ST24-14"]));
        g.players[0].deck = vec!["T-D".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase);
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(PLACE_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("the Tamer");
        assert_eq!(
            tamer.stored_facedown(),
            vec!["T-D".to_string()],
            "placed via [Start of Your Main Phase]"
        );
        assert_eq!(c.memory, 6, "gained 1 memory");
    }

    // effect[3] [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-OPP"]));
        g.players[0].security = vec!["ST24-14".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The played Tamer's [On Play] "you may place" gate + "gain memory" — decline the
        // placement (empty deck skips it silently; the memory half is independent).
        let mut r = r;
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST24-14")),
            "the Tamer played from security for free"
        );
    }

    // The reactor on YOUR turn: paying the suspend cost suspends an opponent Digimon.
    #[test]
    fn reactor_fires_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        let mut tamer = inst(5, &["ST24-14"]);
        tamer.set_stored_facedown(vec!["T-X".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(SUSPEND_GATE.text().clone())
        );
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::AwaitDecision); // the target pick (forced single, confirmed)
        assert_eq!(e.answer_choice(Answer::Iids(vec![9])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-X".to_string()]);
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the suspend cost was paid"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
    }

    // [All Turns] — the verbatim difference vs ST24-13: the reactor ALSO fires on the
    // OPPONENT'S turn (their effect trashing your store).
    #[test]
    fn reactor_fires_on_opponents_turn_too() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; their trasher fires the event
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        let mut tamer = inst(5, &["ST24-14"]);
        tamer.set_stored_facedown(vec!["T-X".into()]);
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(7, &["T-TRASH"]));
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        assert_eq!(r, StepResult::AwaitDecision, "[All Turns] — fires here too");
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(SUSPEND_GATE.text().clone())
        );
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Iids(vec![9])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the cost was paid on the opponent's turn"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .is_some_and(|i| i.suspended),
            "p0's reactor suspended p1's Digimon on p1's turn"
        );
    }

    // §15-7-5 (ruling 99): with the suspend payable the gate is offered even when every opponent
    // Digimon is already suspended. Paying suspends the Tamer, then §1-3-3 permits selecting
    // the rested Digimon without another suspension event.
    #[test]
    fn the_suspend_gate_is_offered_with_only_rested_targets() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        let mut tamer = inst(5, &["ST24-14"]);
        tamer.set_stored_facedown(vec!["T-X".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        let mut opp = inst(9, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut saw_gate = false;
        let mut saw_rested_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                _ if d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&d.kind))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(SUSPEND_TARGET.text()) =>
                {
                    assert_eq!(options, vec![9]);
                    saw_rested_pick = true;
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        assert!(saw_rested_pick, "the rested Digimon remains eligible");
        assert!(!e.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(9))));
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the cost really was paid — the Tamer suspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // ＜Rule＞: the §A7 name aliases answer name requirements for both single names.
    #[test]
    fn rule_name_aliases_match() {
        assert!(crate::test_name_contains(&CARD, "藤枝淑乃"));
        assert!(crate::test_name_contains(&CARD, "イクト"));
    }
}
