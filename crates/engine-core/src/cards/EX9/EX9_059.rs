//! EX9-059 Ogremon（オーガモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, Demon/DM/Ver.3, Virus.
//! Digivolve: Purple cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face
//!         down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 card in your hand face down
//!         as this Digimon's bottom digivolution card, delete 1 of your opponent's level 4 or lower
//!         Digimon.
//! Inherited: [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
//! Security: (none)
//!
//! References: §15-7-4.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex9_059::PLACE_DELETE_GATE;

use crate::decision::prompt::catalog::ex9_059::DELETE_PICK;

/// `[When Digivolving][When Attacking][OPT]`: place 1 hand card face down (cost), then delete 1
/// opponent Digimon of level 4 or lower.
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
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-059",
    name: "オーガモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
        crate::TypeTrait::DEMON,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_3,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.",
                "【アタック時】[ターンに1回]≪1ドロー≫し、自分の手札1枚を破棄する。",
                "【攻擊時】［每回合1次］《1抽》、廢除我方手牌1張。",
                "【攻击时】[每回合1次]《抽1张卡》，并丢弃我方的1张手牌。",
            ),
        },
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
                "[When Digivolving] [When Attacking] [Once Per Turn] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, delete 1 of your opponent's level 4 or lower Digimon.",
                "【進化時】【アタック時】[ターンに1回]自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【進化時】【攻擊時】［每回合1次］將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【进化时】【攻击时】[每回合1次]可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方1只等级不高于Lv.4的数码宝贝。",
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
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            // [Inherited] [When Attacking] [Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand.
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| draw_one_then_trash_one(ctx),
                },
            ),
        ]
    },
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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
        let reg = Registry::new(vec![&CARD, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-059"]));
        g.players[0].hand = vec!["T-LV4".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-059".into()),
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
        g.players[0].battle.push(inst(1, &["EX9-059"]));
        g.players[0].deck = vec!["EX9-059".into()];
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
        assert!(me.suspended, "＜Training＞ suspends this Digimon");
        assert_eq!(me.facedown_digivolution().len(), 1);
        assert!(c.players[0].deck.is_empty());
    }

    // [When Digivolving]: place 1 hand card (cost), then delete the picked level-4 opponent Digimon.
    // A level-5 opponent is NOT a candidate (`max_level(4)`).
    #[test]
    fn when_digivolving_places_then_deletes_lv4_or_lower() {
        static RED3: CardDef = CardDef {
            number: "T-RED3",
            name: "Red3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV4, &LV5, &FILL, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8; // above the digivolve cost of 2
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[0].hand = vec!["EX9-059".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(10, &["T-LV4"]));
        g.players[1].battle.push(inst(11, &["T-LV5"])); // out of range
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
                Answer::Iids(vec![10]), // delete opp 10 (the only ≤Lv.4 candidate)
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-059"));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deletes the level-4 opponent Digimon"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-5 opponent is out of range"
        );
    }

    // [When Attacking]: same body, driven through a real attack.
    #[test]
    fn when_attacking_places_then_deletes_lv4_or_lower() {
        let reg = Registry::new(vec![&CARD, &LV4, &LV5, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-059"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-LV4"]));
        g.players[1].battle.push(inst(11, &["T-LV5"]));
        g.players[1].security = vec!["T-SEC".into()];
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
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty());
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deletes the level-4 opponent Digimon"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-5 opponent is out of range"
        );
    }

    // Empty hand ⇒ the cost is unpayable ⇒ the box is skipped (no delete).
    #[test]
    fn empty_hand_skips_the_box() {
        let reg = Registry::new(vec![&CARD, &LV4, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-059"]));
        g.players[1].battle.push(inst(10, &["T-LV4"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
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

    // §15-7-4: the placement is the player's choice — declining keeps the hand card and the
    // ≤Lv.4 opponent alive.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LV4, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-059"]));
        g.players[0].hand = vec!["T-LV4".into()];
        g.players[1].battle.push(inst(10, &["T-LV4"]));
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
                    if d.prompt.label.as_ref() == Some(&PLACE_DELETE_GATE)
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
            "declined → nothing was deleted"
        );
    }

    // Inherited [When Attacking][OPT]: ＜Draw 1＞ and trash 1 card in hand. Buried under a host so the
    // ＜Training＞/[When Digivolving]/[When Attacking] TOP boxes stay dormant.
    #[test]
    fn inherited_draws_one_then_trashes_one() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-059", "T-HOST"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // the card ＜Draw 1＞ draws
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            // Trash the ORIGINAL hand card (index 0); the just-drawn one (index 1) survives.
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert!(c.players[0].deck.is_empty(), "＜Draw 1＞ drew the deck top");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "1 drawn − 1 trashed = 1 left in hand"
        );
        assert_eq!(c.players[0].trash.len(), 1, "the trashed card landed here");
    }
}
