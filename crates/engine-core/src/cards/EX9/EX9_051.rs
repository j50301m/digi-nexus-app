//! EX9-051 Monochromon（モノクロモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, Ankylosaur/DM/Ver.4,
//! Data.
//! Digivolve: Black cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face
//!         down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [On Play] [When Attacking] By placing 1 card in your hand face down as this Digimon's
//!         bottom digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Inherited: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_051::PLACE_DEDIGI_GATE;

use crate::decision::prompt::catalog::ex9_051::DEDIGI_PICK;

/// `[On Play][When Attacking]`: place 1 hand card face down (cost), then ＜De-Digivolve 1＞ 1 opponent
/// Digimon.
static PLACE_THEN_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_DEDIGI_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
            host: CostPlacementHost::This,
            prompt: &PLACE_ONE_HAND_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(iid) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-051",
    name: "モノクロモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
        crate::TypeTrait::ANKYLOSAUR,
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
                "[On Play] [When Attacking] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【アタック時】自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のデジモン1体を≪退化1≫。",
                "【登場時】【攻擊時】將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，並將對方1隻數碼寶貝《退化1》。",
                "【登场时】【攻击时】可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，并将对方的1只数码宝贝《退化1》。",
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
                stages: &PLACE_THEN_DEDIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_DEDIGIVOLVE_STAGES,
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
            grants: &[Modifier::Keyword(Property::Blocker)],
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
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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
        g.players[0].battle.push(inst(1, &["EX9-051"]));
        g.players[0].hand = vec!["T-OPP".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-051".into()),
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

    // effect[2] `[When Attacking]`: the same body off a declared attack. Monochromon swings at the
    // PLAYER, so the ＜De-Digivolve＞ target is a bystander the battle never touches.
    #[test]
    fn when_attacking_places_then_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-051"])); // 4000 DP, ready to attack
        g.players[0].hand = vec!["T-UNDER".into()]; // the §15-7-2 cost card
        g.players[1].battle.push(inst(20, &["T-UNDER", "T-OPP"])); // the bystander target
        g.players[1].security = vec!["T-UNDER".into()]; // 2000 DP — the attacker survives it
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
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Monochromon survived the security battle");
        assert_eq!(
            me.facedown_digivolution(),
            vec!["T-UNDER".to_string()],
            "the hand card paid the cost face down"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-UNDER".to_string()]),
            "§16-12 ＜De-Digivolve 1＞ peeled the bystander's top card"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OPP"),
            "the peeled card goes to the trash"
        );
    }

    // [On Play]: place 1 hand card face down as the cost, then ＜De-Digivolve 1＞ the picked
    // opponent Digimon (its top card goes back to hand, the card below becomes the new top).
    #[test]
    fn place_then_dedigivolve_opp() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-051".into(), "T-UNDER".into()];
        g.players[1].battle.push(inst(20, &["T-UNDER", "T-OPP"]));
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
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-051"))
            .expect("Monochromon on the field");
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "the hand card was placed FACE DOWN as a digivolution card (§4-7-9)"
        );
        assert!(c.players[0].hand.is_empty(), "it left the hand");
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the opponent's Digimon is still there");
        assert_eq!(
            foe.stack(),
            vec!["T-UNDER".to_string()],
            "§16-12 ＜De-Digivolve 1＞ peeled the top card; the one below is the new form"
        );
        assert_eq!(
            c.players[1].trash,
            vec!["T-OPP".to_string()],
            "the peeled card goes to the trash"
        );
    }

    // Empty hand ⇒ the §15-7-2 cost is unpayable ⇒ the box is skipped (nothing is even asked).
    #[test]
    fn empty_hand_skips_the_box() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-051".into()]; // playing it empties the hand
        g.players[1].battle.push(inst(20, &["T-UNDER", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(2),
            "no ＜De-Digivolve＞ without the cost"
        );
    }

    // §15-7-4: the placement is the player's choice — declining keeps the hand card and the
    // opponent's stack intact.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-051".into(), "T-UNDER".into()];
        g.players[1].battle.push(inst(20, &["T-UNDER", "T-OPP"]));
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
                    == Some(&PLACE_DEDIGI_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLACE_DEDIGI_GATE)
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
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(2),
            "declined → no ＜De-Digivolve＞"
        );
    }

    // ＜Training＞ ([Main]): suspend Monochromon to bury the deck top face down beneath it.
    #[test]
    fn training_suspends_and_buries_the_deck_top() {
        let reg = Registry::new(vec![&CARD, &UNDER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-051"]));
        g.players[0].deck = vec!["T-UNDER".into(), "T-UNDER".into()];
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
        assert!(
            me.suspended,
            "＜Training＞ suspends this Digimon as the cost"
        );
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "the deck top went under"
        );
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // Inherited ＜Blocker＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-051", "T-OPP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }
}
