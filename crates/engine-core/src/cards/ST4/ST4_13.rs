//! ST4-13 HerculesKabuterimon（ヘラクルカブテリモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, [Insectoid], Vaccine.
//! Digivolve: cost 4 from a Lv.5 Green.
//! Effect: ＜Piercing＞  /  [Main] ＜Digi-Burst 2＞ ・Suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st4_13::MAIN_GATE;

use crate::decision::prompt::catalog::st4_13::SUSPEND_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST4-13",
    name: "ヘラクルカブテリモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    // M3: declare the ＜Digi-Burst 2＞ icon so "a Digimon with ＜Digi-Burst＞" is
    // detectable by BT4 cards. Detection only — the burst behaviour is the `[Main]` body below.
    properties: &[Property::Piercing, Property::DigiBurst(2)],
    effect_texts: &[EffectText {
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
            "[Main] ＜Digi-Burst 2＞ (Trash 2 of this Digimon's Digivolution cards to activate the effect below.)・Suspend 1 of your opponent's Digimon.",
            "【メイン】≪デジバースト2≫（このデジモンの進化元を、選んで2枚破棄することで、以下の効果を発揮する）・相手のデジモン1体をレストさせる。",
            "【主要】《數碼爆裂2》（選擇並廢除2張此數碼寶貝的進化元卡，發揮以下的效果）・使對方1隻數碼寶貝休息。",
            "【主要】≪数码爆裂2≫（可选择并丢弃此数码宝贝的2张进化源，并发动以下效果）\n·将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            // F9: the SAME ＜Digi-Burst 2＞ gate `run` re-checks below, surfaced as the
            // §15-8-4 `condition` so `legal_actions` stops offering the activation once the
            // digivolution cards are spent (an unpayable cost can't be declared, §16-14).
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid
                    .clone()
                    .clone()
                    .is_some_and(|me| trashable_digivolution_card_count(ctx, me) >= 2)
            })),
            stages: &EffectStage::By(CostClause {
                clause: CostClauseId::DigiBurst,
                offer: CostOffer::Optional(&MAIN_GATE),
                payment: CostPlan::One(CostPart::DigiBurst {
                    count: 2,
                    may_decline: false,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    let Some(iid) =
                        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
                }),
            }),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The BT9-109 shape: a buried card whose own inherited box bars effects from trashing it
    // (Q1923 — the controller's own ＜Digi-Burst＞ cost included).
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::UnderCardTrashGuard(UnderCardGuard::NameIs(
                    &const { crate::NameRef::test_exact("X抗体") },
                ))]
            }),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn a_short_digi_burst_suspends_nothing_and_says_so() {
        let reg = Registry::new(vec![&CARD, &BASE, &WEAK, &XAB]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-XAB", "T-BASE", "ST4-13"], false));
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    e.answer_choice(Answer::Indices((0..options.len()).collect()))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle[0].suspended,
            "a ＜Digi-Burst 2＞ that only trashed 1 card buys no suspend"
        );
        assert!(
            c.players[0].battle[0].stack().iter().any(|x| x == "T-XAB"),
            "the guarded card stayed"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("ST4-13")
            )),
            "an unpayable cost was not declared: {:?}",
            e.events()
        );
        assert!(c.players[0].trash.is_empty());
    }

    #[test]
    fn digi_burst_trashes_two_and_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Hercules over 2 digivolution cards (BASE, BASE).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "ST4-13"], false));
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false)); // sole opponent ⇒ forced
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced suspend target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["ST4-13".to_string()]); // 2 cards trashed
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-BASE").count(),
            2
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        ); // suspended
    }

    #[test]
    fn digi_burst_cannot_activate_without_two_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &BASE, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "ST4-13"], false)); // only 1 under-card
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-BASE".to_string(), "ST4-13".to_string()]
        ); // intact
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        ); // no suspend
    }

    #[test]
    fn piercing_checks_security_after_a_battle_deletion() {
        // <Piercing>: Hercules (12000) deletes a suspended 4000 Digimon and survives ⇒ it
        // performs a security check before end-of-attack (§16-7).
        let reg = Registry::new(vec![&CARD, &BASE, &WEAK, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "ST4-13"], false)); // plain base (no M-B)
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], true)); // suspended target
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()]; // 2-card stack
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // target deleted
        assert!(c.players[0].battle.iter().any(|i| i.iid == 1)); // Hercules survives
        assert_eq!(c.players[1].security.len(), 1); // <Piercing> checked 1 security card
    }

    // §15-7-4: declining the gate trashes nothing and suspends nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "ST4-13"], false));
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            3,
            "no digivolution cards were trashed"
        );
        assert!(!c.players[1].battle[0].suspended, "nothing was suspended");
    }
}

#[cfg(test)]
mod granted_dp_reduction_tests {
    use super::*;

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // (§15-8-4 / §16-14): once the ＜Digi-Burst 2＞ cost is unpayable (<2
    // digivolution cards), `legal_actions` must stop offering the `[Main]` activation —
    // the `condition` gate keeps legality and execution in lock-step. Revert the card's
    // `condition` (back to `None`) and the first assertion fails (a no-op action offered).
    // §4-7-9: a face-down digivolution card cannot be chosen for the burst, so a stack with one
    // face-up card and two face-down ones cannot pay ＜Digi-Burst 2＞ — offering it would trash the
    // one card for nothing (§15-7-2/-3).
    // §4-3-2: face-down digivolution cards are digivolution cards, so they pay the burst.
    #[test]
    fn face_down_digivolution_cards_pay_the_burst() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(
            stack_of(1, &["T-BASE", "ST4-13"], false)
                .with_facedown_digivolution(vec!["T-BASE".into(), "T-BASE".into()]),
        );
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            actions.contains(&Action::ActivateMain { iid: 1 }),
            "face-down cards make the burst payable"
        );
    }

    #[test]
    fn legal_actions_drops_digi_burst_without_cost() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "ST4-13"], false)); // 1 under-card
        g.players[0]
            .battle
            .push(stack_of(2, &["T-BASE", "T-BASE", "ST4-13"], false)); // 2
        let actions = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !actions.contains(&Action::ActivateMain { iid: 1 }),
            "unpayable Digi-Burst must not be offered"
        );
        assert!(
            actions.contains(&Action::ActivateMain { iid: 2 }),
            "payable Digi-Burst stays offered"
        );
    }
}
