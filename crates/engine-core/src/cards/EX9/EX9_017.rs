//! EX9-017 Garurumon（ガルルモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, Beast/DM/Ver.2, Vaccine.
//! Digivolve: Blue cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face
//!         down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [On Play] [When Digivolving] By placing 1 card in your hand face down as this Digimon's
//!         bottom digivolution card, for each of its face-down digivolution cards, trash any 1
//!         digivolution card from your opponent's Digimon.
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//!
//! Q&A references: Q4758.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_017::PLACE_TRASH_GATE;

use crate::decision::prompt::catalog::ex9_017::TRASH_PER_FACEDOWN;

static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_TRASH_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
            host: CostPlacementHost::This,
            prompt: &PLACE_ONE_HAND_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            let n = facedown_digivolution_count(ctx.game, me);
            Ok(Outcome::Sequence(trash_any_n_dv_under_opponent(
                ctx,
                n,
                &TRASH_PER_FACEDOWN,
            )?))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-017",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
        crate::TypeTrait::BEAST,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, for each of its face-down digivolution cards, trash any 1 digivolution card from your opponent's Digimon.",
                "【登場時】【進化時】自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、このデジモンの裏向きの進化元1枚ごとに、相手のデジモンの進化元を選んで1枚破棄する。",
                "【登場時】【進化時】將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，此數碼寶貝每有1張背面朝上的進化元卡，選擇並廢除1張對方數碼寶貝的進化元卡。",
                "【登场时】【进化时】可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，且此数码宝贝每持有1张正面朝下的进化源，选择并丢弃对方1只数码宝贝的1张进化源。",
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
                stages: &ON_PLAY_WHEN_DIG_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_WHEN_DIG_STAGES,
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
            grants: &[Modifier::Keyword(Property::Jamming)],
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

    /// A blue Lv.3 for Garurumon to digivolve off.
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g
    }

    /// Two opponent Digimon, each carrying one digivolution card.
    fn add_two_opponents(g: &mut Game) {
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-UNDER", "T-OPP"]));
    }

    #[test]
    fn the_placement_is_the_cost_and_the_rest_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-017"]));
        g.players[0].hand = vec!["T-OPP".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-017".into()),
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

    // ＜Training＞ (`[Main]`): suspends itself and places the deck's top card face down.
    #[test]
    fn training_suspends_and_places_the_deck_top_facedown() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &SRC3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-017"]));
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
            .expect("still on the board");
        assert!(me.suspended);
        assert_eq!(me.facedown_digivolution().len(), 1);
    }

    // [On Play]: a freshly played Garurumon has 1 face-down card after paying the cost, so exactly
    // 1 opponent digivolution card is trashed.
    #[test]
    fn on_play_trashes_one_opp_dv_card() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &SRC3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-017".into(), "T-UNDER".into()];
        add_two_opponents(&mut g);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // place the remaining hand card face down (the cost)
                Answer::Indices(vec![0]), // trash 1 opponent digivolution card
            ],
        );
        let c = e.committed();
        let trashed = c.players[1]
            .battle
            .iter()
            .filter(|i| i.stack().len() == 1)
            .count();
        assert_eq!(trashed, 1, "exactly one opponent lost its dv card");
        assert!(c.players[0].hand.is_empty(), "the cost card left the hand");
    }

    // [When Digivolving]: with 1 pre-existing face-down card, placing 1 more (the cost) makes the
    // count 2, so 2 opponent digivolution cards are trashed (Q4758: may span multiple Digimon).
    #[test]
    fn when_digivolving_trashes_opp_dv_per_facedown() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &SRC3]);
        let mut g = base_game();
        let mut src = inst(1, &["T-S3"]);
        src.set_facedown_digivolution(vec!["T-UNDER".into()]); // 1 pre-existing face-down card
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-017".into(), "T-UNDER".into()];
        g.players[0].deck = vec!["T-UNDER".into()]; // §8-1-3 digivolve draw
        add_two_opponents(&mut g);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // place a hand card face down (the cost)
                Answer::Indices(vec![0, 1]), // trash 2 opponent dv cards, one per Digimon
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.stack().len() == 1),
            "both opponents lost their digivolution card"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .facedown_digivolution()
                .len(),
            2
        );
    }

    // An empty hand makes the §15-7-2 cost unpayable, so the whole effect is skipped.
    #[test]
    fn empty_hand_skips_the_effect() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &SRC3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-017".into()]; // nothing left after playing it
        add_two_opponents(&mut g);
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .all(|i| i.stack().len() == 2)
        );
    }

    // §15-7-4: the placement is the player's choice — declining keeps the hand card and leaves the
    // opponent's digivolution cards alone.
    #[test]
    fn declining_the_gate_keeps_the_hand_card() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &SRC3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX9-017".into(), "T-UNDER".into()];
        add_two_opponents(&mut g);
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
                    == Some(&PLACE_TRASH_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLACE_TRASH_GATE)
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
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-UNDER"),
            "declined → the hand card stays"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.stack().len() == 2),
            "declined → no digivolution card was trashed"
        );
    }

    #[test]
    fn inherited_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-017", "T-OPP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
