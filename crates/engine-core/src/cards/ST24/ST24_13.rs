//! ST24-13 Marcus Damon & Thomas H. Norstein（大門大＆トーマ・H・ノルシュタイン） — Yellow/Blue Tamer, play cost 4,
//! [DATA SQUAD].
//! Effect: [Start of Your Main Phase] [On Play] You may place the top card of your deck face
//!         down under this Tamer. Then, if your opponent has a Digimon, gain 1 memory.
//!         [Your Turn] When effects trash cards from under this Tamer, by suspending this
//!         Tamer, 1 of your [DATA SQUAD] trait Digimon gains ＜Jamming＞ for the turn.
//!         ＜Rule＞ Name: Also treated as [Marcus Damon]/[Thomas H. Norstein].
//! Inherited: (none)
//! Security: [Security] Play this card without paying the cost.
//! JA effect: 【自分のメインフェイズ開始時】【登場時】自分のデッキの上から1枚をこのテイマーの下に
//!            裏向きで置ける。その後、相手のデジモンがいるなら、メモリー+1。
//!            【自分のターン】このテイマーの下のカードが効果で破棄されたとき、このテイマーを
//!            レストさせることで、ターン終了まで、特徴「セイバーズ」を持つ自分のデジモン1体は
//!            ≪ジャミング≫を得る。
//!            〈ルール〉名称:「大門大」/「トーマ・H・ノルシュタイン」としても扱う。
//!
//! The ST23-13/14 template twin:
//!
//! References: §15-7, §15-7-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_13::JAMMING_TARGET;
use crate::decision::prompt::catalog::st24_13::PLACE_GATE;
use crate::decision::prompt::catalog::st24_13::SUSPEND_GATE;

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

// [Your Turn] When effects trash cards from under this Tamer, by suspending this Tamer,
// 1 of your [DATA SQUAD] trait Digimon gains <Jamming> for the turn.
const UNDER_TRASHED_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // [Your Turn]
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        // Self-trigger: the event names THIS Tamer (engine-keyed; re-checked defensively).
        if !ctx
            .event
            .tamer_stored_trashes()
            .any(|(tamer, _)| tamer == self_iid)
        {
            return false;
        }
        // "by suspending this Tamer" — §15-7-4 fail-closed: an already-suspended or
        // suspend-restricted Tamer can't pay. §15-7-5: owning a [DATA SQUAD] Digimon is not part of
        // that test.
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
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::your_digimon()
                    .with_trait(&crate::card_query::catalog::st24_13::TRAIT_EXACT_1),
                false,
                &JAMMING_TARGET,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![target],
                keyword: Kw::Jamming,
                duration: Duration::ThisTurn,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST24-13",
    name: "大門大＆トーマ・H・ノルシュタイン",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow, Color::Blue],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::DATA_SQUAD],
    // ＜Rule＞ Name: Also treated as [Marcus Damon]/[Thomas H. Norstein].
    also_named: &["大門大", "トーマ・H・ノルシュタイン"],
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
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When effects trash cards from under this Tamer, by suspending this Tamer, 1 of your [DATA SQUAD] trait Digimon gains ＜Jamming＞ for the turn.＜Rule＞ Name: Also treated as [Marcus Damon]/[Thomas H. Norstein].",
                "【自分のターン】このテイマーの下のカードが効果で破棄されたとき、このテイマーをレストさせることで、ターン終了まで、特徴「セイバーズ」を持つ自分のデジモン1体は≪ジャミング≫を得る。",
                "【我方回合】此馴獸師下面的卡片因效果被廢除時，使此馴獸師休息，在回合結束前，我方1隻擁有「拯救隊」特徵的數碼寶貝獲得《干擾》。",
                "【我方的回合】当此驯兽师下方的卡牌因效果被丢弃时，可将此驯兽师转换为休息状态，直到回合结束为止，我方1只拥有“拯救队”特征的数码宝贝获得《干扰》效果。",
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
                turn: TurnScope::YourTurn,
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

    // A [DATA SQUAD] Digimon — the reactor's grant target.
    static DSDIG: CardDef = CardDef {
        number: "T-DSD",
        name: "DSdigi",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A plain opponent Digimon (satisfies "if your opponent has a Digimon").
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
    // A fixture whose `[Main]` is an EFFECT trashing the bottom stored card of Tamer iid 5 —
    // the only emit site of `Event::UnderTamerTrashed`.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        Registry::new(vec![&CARD, &DSDIG, &OPP, &TRASHER])
    }

    // [On Play], accepting the placement: the top deck card is stored AND the memory is
    // gained (the opponent has a Digimon).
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
        g.players[0].hand = vec!["ST24-13".into()];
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
            .find(|i| i.stack_top().map(String::as_str) == Some("ST24-13"))
            .expect("the Tamer entered play");
        assert_eq!(tamer.stored_facedown(), vec!["T-D".to_string()]);
        assert!(c.players[0].deck.is_empty());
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
        g.players[0].battle.push(inst(5, &["ST24-13"]));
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

    // The load-bearing ja ruling 「置ける。その後、…」: DECLINING the placement still gains
    // the memory — the "Then" sentence is independent, not gated on the placement.
    #[test]
    fn on_play_decline_placement_still_gains_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[0].hand = vec!["ST24-13".into()];
        g.players[0].deck = vec!["T-D".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stored_facedown().is_empty())
        );
        assert_eq!(c.players[0].deck.len(), 1, "the deck top stayed");
        assert_eq!(c.memory, 10 - 4 + 1, "the memory is still gained");
    }

    // The reactor: an EFFECT trashing a stored card fires `UnderTamerTrashed`; paying the
    // suspend cost grants a [DATA SQUAD] Digimon ＜Jamming＞ for THIS turn.
    #[test]
    fn reactor_suspends_and_grants_jamming_this_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        let mut tamer = inst(5, &["ST24-13"]);
        tamer.set_stored_facedown(vec!["T-X".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(6, &["T-DSD"]));
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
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
        assert_eq!(e.answer_choice(Answer::Iids(vec![6])), StepResult::Idle);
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
        assert!(crate::has_keyword(c, &reg, 6, Property::Jamming));
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 6)
                .is_some_and(|i| i.buffs().iter().any(|b| matches!(
                    b.kind,
                    BuffKind::Keyword(Kw::Jamming)
                ) && matches!(
                    b.duration,
                    crate::DurationData::ThisTurn
                ))),
            "＜Jamming＞ for the turn (Duration::ThisTurn)"
        );
    }

    // [Your Turn]: on the OPPONENT'S turn the reactor stays silent (the trash still happens —
    // it was the other effect's op).
    #[test]
    fn reactor_silent_on_opponents_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; their trasher fires the event
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        let mut tamer = inst(5, &["ST24-13"]);
        tamer.set_stored_facedown(vec!["T-X".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(6, &["T-DSD"]));
        g.players[1].battle.push(inst(7, &["T-TRASH"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 7 }),
            StepResult::Idle,
            "no suspend gate on the opponent's turn"
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-X".to_string()]);
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| !i.suspended),
            "the Tamer never paid"
        );
        assert!(!crate::has_keyword(c, &reg, 6, Property::Jamming));
    }

    // §15-7-2 fail-closed: an already-suspended Tamer can't pay — no question.
    #[test]
    fn reactor_suspended_tamer_asks_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        let mut tamer = inst(5, &["ST24-13"]);
        tamer.set_stored_facedown(vec!["T-X".into()]);
        tamer.suspended = true;
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(6, &["T-DSD"]));
        g.players[0].battle.push(inst(7, &["T-TRASH"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 7 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash, vec!["T-X".to_string()]);
        assert!(!crate::has_keyword(c, &reg, 6, Property::Jamming));
    }

    // [Security]: the Tamer is played for free; its [On Play] then runs for the defender —
    // the attacker on the opponent's side satisfies "if your opponent has a Digimon".
    #[test]
    fn security_plays_free_then_on_play_runs() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-OPP"])); // the attacker
        g.players[1].security = vec!["ST24-13".into()];
        g.players[1].deck = vec!["T-D".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "the played Tamer's [On Play] gate"
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST24-13")),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
        assert_eq!(
            c.memory,
            5 - 1,
            "p1 gained 1 memory (the p0-signed marker moved)"
        );
    }

    // ＜Rule＞: the §A7 name aliases answer name requirements for both single names.
    #[test]
    fn rule_name_aliases_match() {
        assert!(crate::test_name_contains(&CARD, "大門大"));
        assert!(crate::test_name_contains(
            &CARD,
            "トーマ・H・ノルシュタイン"
        ));
    }

    // §15-7-5 (ruling 99): with the suspend payable the gate is offered even when there is no
    // [DATA SQUAD] Digimon to receive the effect. Opting in really suspends the Tamer, the second
    // half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_suspend_gate_is_offered_with_no_data_squad_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        let mut tamer = inst(5, &["ST24-13"]);
        tamer.set_stored_facedown(vec!["T-X".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(7, &["T-TRASH"])); // no [DATA SQUAD] Digimon on the board
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut saw_gate = false;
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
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
}
