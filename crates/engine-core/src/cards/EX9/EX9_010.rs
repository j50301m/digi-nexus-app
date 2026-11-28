//! EX9-010 Tuskmon（タスクモン） — digimon / red / Lv.4 / DP 4000 / play 4 / Champion / Virus / [Dinosaur]·[DM]·[Ver.5].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: [特殊進化] 〔進化〕特徴に「DM」を持つLv.3:コスト2
//! ≪トレーニング≫（メイン中、このデジモンをレストさせることで、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く。この効果は育成エリアでも発揮できる）【進化時】【アタック時】[ターンに1回]自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: ≪突進≫（このデジモンがアタックしたとき、アタックの対象を最もDPの高いアクティブ状態の相手のデジモン1体に変更できる）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_010::PLACE_DELETE_GATE;

use crate::decision::prompt::catalog::ex9_010::DELETE_PICK;

static PLACE_THEN_DELETE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_DELETE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
            host: CostPlacementHost::This,
            prompt: &PLACE_ONE_HAND_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-010",
    name: "タスクモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
        crate::TypeTrait::DINOSAUR,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, delete 1 of your opponent's Digimon with 4000 DP or less.",
                "【進化時】【アタック時】[ターンに1回]自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、DP4000以下の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，並消滅對方1隻DP值4000以下的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方1只DP不高于4000的数码宝贝。",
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
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &PLACE_THEN_DELETE_STAGES,
        };
        &[
            Effect::staged(When::Main, TRAINING_BOX),
            // One [Once Per Turn] key shared by the [When Digivolving] + [When Attacking] triggers.
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
        ]
    },
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Raid)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A non-Digimon security filler: keeps the §13 check alive without risking a §13-1-8-3
    // Security-Digimon battle (a Digimon-type security card would fight the attacker on DP).
    static SEC_FILLER: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn the_placement_is_the_cost_and_the_rest_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-010"]));
        g.players[0].hand = vec!["T-LOW".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-010".into()),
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

    // ＜Training＞ (Main-phase [Main] activation): suspends this Digimon and places the deck top
    // face down as its bottom digivolution card.
    #[test]
    fn training_suspends_and_places_deck_top_facedown() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-010"]));
        g.players[0].deck = vec!["EX9-010".into()]; // the deck top to place face down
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
        assert!(
            me.suspended,
            "＜Training＞ suspends this Digimon as the cost"
        );
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "the deck top was placed as the bottom digivolution card"
        );
        assert!(c.players[0].deck.is_empty(), "the deck top was moved");
    }

    // [When Digivolving]: pays the place-hand-facedown cost, then deletes the ≤4000 DP opponent
    // Digimon (the 7000 DP one is not an eligible target).
    #[test]
    fn when_digivolving_places_cost_then_deletes_le_4000() {
        static RED3: CardDef = CardDef {
            number: "T-RED3",
            name: "Red3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8; // above the digivolve cost of 2
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        // EX9-010 digivolves target 1; T-LOW remains in hand to pay the placement cost.
        g.players[0].hand = vec!["EX9-010".into(), "T-LOW".into()];
        g.players[0].deck = vec!["T-LOW".into()]; // §8-1-3 digivolve bonus draw
        g.players[1].battle.push(inst(10, &["T-LOW"])); // 4000 DP → eligible
        g.players[1].battle.push(inst(11, &["T-HIGH"])); // 7000 DP → not eligible
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // place the remaining hand card face down (the cost)
                Answer::Iids(vec![10]), // delete the 4000 DP Digimon
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance is still on the board");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-010"));
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the placement cost spent the remaining hand card, leaving only the §8-1-3 draw"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 DP opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 7000 DP opponent is not an eligible target"
        );
    }

    // [When Attacking]: pays the place-hand-facedown cost, then deletes the ≤4000 DP opponent Digimon.
    //
    // REVERT-PROOF on `Filter::…max_dp(4000)`: the 7000 DP Digimon is asserted to be absent from the
    // OFFERED list. (asserting only that iid 11 is still alive afterwards proved nothing —
    // the script picks iid 10 either way, so deleting the whole `max_dp` clause left this test and
    // its [When Digivolving] twin green. Measured.)
    #[test]
    fn when_attacking_places_cost_then_deletes_le_4000() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // favours p0 (the attacker's own turn)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-010"]));
        g.players[0].hand = vec!["T-LOW".into()]; // one card to place as the cost
        g.players[1].battle.push(inst(10, &["T-LOW"])); // 4000 DP → eligible
        g.players[1].battle.push(inst(11, &["T-HIGH"])); // 7000 DP → not eligible
        g.players[1].security = vec!["T-SEC".into()]; // keep the security check alive
        let mut e = Engine::new(g, &reg);
        let mut digimon_picks: Vec<Vec<crate::Iid>> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]), // place hand card #0 face down (the cost)
                Answer::Iids(vec![10]),   // delete the 4000 DP Digimon
            ],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() {
                    digimon_picks.push(options.clone());
                }
            },
        );
        assert_eq!(
            digimon_picks,
            vec![vec![10]],
            "exactly one Digimon pick, offering ONLY the ≤4000 DP opponent — the 7000 DP one is \
             EXCLUDED by the filter, not merely unchosen"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the hand card was placed as the cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 DP opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 7000 DP opponent is not an eligible target"
        );
    }

    // Empty hand ⇒ the cost is unpayable ⇒ the effect is skipped entirely (no delete, no memory
    // change beyond nothing being paid).
    #[test]
    fn empty_hand_skips_effect() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-010"]));
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "an empty hand can't pay the cost, so nothing was deleted"
        );
    }

    // §15-7-4: the placement is the player's choice. The gate is offered even though it costs a
    // hand card, and declining keeps the card and leaves the opponent alone.
    #[test]
    fn declining_the_gate_keeps_the_hand_card() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-010"]));
        g.players[0].hand = vec!["T-LOW".into()];
        g.players[1].battle.push(inst(10, &["T-LOW"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                    == Some(&PLACE_DELETE_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLACE_DELETE_GATE)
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
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined → no delete"
        );
    }

    // Inherited ＜Raid＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_raid() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-010", "T-HOST"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Raid, true);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Raid));
    }
}
