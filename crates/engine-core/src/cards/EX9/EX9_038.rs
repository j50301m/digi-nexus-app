//! EX9-038 Kuwagamon（クワガーモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, Insectoid/DM/Ver.4, Virus.
//! Digivolve: Green cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face
//!         down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [On Play] [When Attacking] By placing 1 card in your hand face down as this Digimon's bottom
//!         digivolution card, suspend 1 of your opponent's Digimon. It can't unsuspend in their next
//!         unsuspend phase.
//! Inherited: ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle, it
//!            checks security before the attack ends.)
//! Security: (none)
//!
//! Q&A references: Q4791, Q4792.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_038::PLACE_SUSPEND_GATE;

use crate::decision::prompt::catalog::ex9_038::SUSPEND_LOCK_PICK;

/// `[On Play][When Attacking]`: place 1 hand card face down (cost), then suspend 1 opponent Digimon +
/// lock its next unsuspend phase (Q4792: the lock lands even if it was already suspended).
static PLACE_THEN_SUSPEND_LOCK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_SUSPEND_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
            host: CostPlacementHost::This,
            prompt: &PLACE_ONE_HAND_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_LOCK_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::Suspend {
                    iid: target.clone(),
                },
                Op::SkipNextUnsuspend { iid: target },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-038",
    name: "クワガーモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::INSECTOID,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_4,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, suspend 1 of your opponent's Digimon. It can't unsuspend in their next unsuspend phase.",
                "【登場時】【アタック時】自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体をレストさせる。そのデジモンは次の相手のアクティブフェイズでアクティブにならない。",
                "【登場時】【攻擊時】將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，並使對方1隻數碼寶貝休息。該數碼寶貝在對方下一個活動階段無法為活動狀態。",
                "【登场时】【攻击时】可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，并将对方的1只数码宝贝转换为休息状态。该数码宝贝在下个对方的激活阶段中无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face down as this Digimon's bottom digivolution card. This effect can also activate in the breeding area.)",
                "≪トレーニング≫（メイン中、このデジモンをレストさせることで、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く。この効果は育成エリアでも発揮できる）",
                "《鍛鍊》（在主要階段中，使此數碼寶貝休息，即可從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面。此效果在育成區也可以發揮）",
                "《训练》（主要阶段中，可将此数码宝贝转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方。此效果在养成区中也可以发动）",
            ),
        },
    ],
    effects: &[
        Effect::staged(When::Main, TRAINING_BOX),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_SUSPEND_LOCK_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_SUSPEND_LOCK_STAGES,
            },
        ),
    ],
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8; // above the play cost 4
        g.next_iid = 60;
        g
    }

    #[test]
    fn the_placement_is_the_cost_and_the_rest_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-038"]));
        g.players[0].hand = vec!["T-OPP".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-038".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("the face-down placement must gate the rest of the box (§15-7-2)");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::PlaceFacedownAsDigivolution {
                    source: FacedownSource::Hand { .. },
                    ..
                }]
            ),
            "the cost batch holds the placement and nothing else: {cost:?}"
        );
    }

    // [On Play]: place 1 hand card face down as the cost, then suspend the picked opponent Digimon
    // and lock its next unsuspend phase.
    #[test]
    fn place_then_suspend_and_lock() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-038".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-038"))
            .expect("Kuwagamon on the field");
        assert_eq!(me.facedown_digivolution().len(), 1, "the cost was paid");
        assert!(c.players[0].hand.is_empty());
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("still there");
        assert!(foe.suspended, "suspended by the effect");
        assert!(
            foe.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "…and locked out of its next unsuspend phase, buffs: {:?}",
            foe.buffs()
        );
    }

    // Empty hand ⇒ the §15-7-2 cost is unpayable ⇒ the box is skipped (nothing is asked).
    #[test]
    fn empty_hand_skips_the_box() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-038".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20 && i.suspended),
            "no suspend without the cost"
        );
    }

    // §15-7-4: the placement is the player's choice — declining keeps the hand card and leaves the
    // opponent unsuspended.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-038".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("a readable decision").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&PLACE_SUSPEND_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLACE_SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(saw_gate, "the placement cost was offered as a gate");
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "declined → the card stays");
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20 && i.suspended),
            "declined → nothing was suspended"
        );
    }

    // [When Attacking] runs the same body: the cost is paid and the opponent's Digimon is locked.
    #[test]
    fn when_attacking_places_then_suspends() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-038"]));
        g.players[0].hand = vec!["T-OPP".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 20 && i.suspended)
        );
        assert!(c.players[0].hand.is_empty(), "the hand card paid the cost");
    }

    // ＜Training＞ ([Main]): suspend Kuwagamon to bury the deck top face down beneath it.
    #[test]
    fn training_suspends_and_buries_the_deck_top() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-038"]));
        g.players[0].deck = vec!["T-OPP".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 1 },
            &[Answer::Bool(true)], // accept the ＜Training＞ gate
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert!(me.suspended);
        assert_eq!(me.facedown_digivolution().len(), 1);
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // Inherited ＜Piercing＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-038", "T-OPP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }
}
