//! P-147 Pal / パル — digimon; colors: yellow.
//! Lv: 3; DP: 2000; play/use: 3; form: Rookie; attribute: Vaccine.
//! Traits: 獣人型.
//! 進化条件1: 黄 Lv.2から0.
//! [特殊進化] 〔進化〕「ビビモン」:コスト0
//! [効果] 【アタック時】[ターンに1回]自分の手札から、「パルスモン」の記述があるLv.4のカード1枚をこのデジモンの進化元の下に置くことで、置いたカードの【進化時】効果1つをこのデジモンの効果として発揮する。
//! [効果] 【自分のターン】自分のテイマーがいる間、このデジモンをDP+3000。
//! [効果] 〈ルール〉名称:「パルスモン」としても扱う。
//! Q&A: Q4263, Q4264.

use crate::card_query::catalog::p_147 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_147::*;

fn tamer(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| d.is_tamer())
}
static ATTACK: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_PROMPT),
    payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
        accept: |d| d.printed_level().equal_to(4) && query::PULSE.matches(&d),
        prompt: &CARD_PROMPT,
        bottom: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
            target_iid: me.clone(),
            invocation: EffectInvocation {
                as_this_effect: Some(me),
                all_boxes: false,
                under_card: None,
                optional: false,
            },
            when: When::WhenDigivolving,
            include_under: false,
            only_bottom: true,
            only_top_under: false,
        }]))
    }),
});
pub static CARD: CardDef = CardDef {
    number: "P-147",
    name: "パル",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Rookie,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[TypeTrait::BEASTKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ビビモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing 1 level 4 card with [Pulsemon] in its text from your hand as this Digimon's bottom digivolution card, activate 1 [When Digivolving] effect on the placed card as an effect of this Digimon.",
                "【アタック時】[ターンに1回]自分の手札から、「パルスモン」の記述があるLv.4のカード1枚をこのデジモンの進化元の下に置くことで、置いたカードの【進化時】効果1つをこのデジモンの効果として発揮する。",
                "【攻擊時】［每回合1次］從我方手牌中，將1張有記載「脈衝獸」Lv.4的卡片放置在此數碼寶貝的進化元下面，放置的卡片中1項【進化時】效果將作為此數碼寶貝的效果發揮。",
                "【攻击时】[每回合1次]可从我方的手牌中，将1张记述有“脉冲兽”的Lv.4卡牌置于此数码宝贝的进化源最下方，并将放置卡牌的1个进化时效果作为此数码宝贝的效果发动。\n",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-dp",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] While you have a Tamer, this Digimon gets +3000 DP.",
                "【自分のターン】自分のテイマーがいる間、このデジモンをDP+3000。",
                "【我方回合】場上存在我方馴獸師時，此數碼寶貝的DP值+3000。",
                "【我方的回合】我方的场上存在驯兽师期间，此数码宝贝的DP+3000。\n",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &ATTACK,
        },
    )],
    also_named: &["パルスモン"],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: tamer,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 10;
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 20];
            player.security = vec![SecCard::down("ST1-03".into()); 6];
        }
        game
    }
    fn scripted<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        action: Action,
        answers: &[Answer],
    ) {
        let mut step = input(engine, registry, Ok(action));
        let mut cursor = 0;
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let raw = match engine
                .decision()
                .expect("real public pause")
                .kind
                .selection_kind()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let result = answers
                        .get(cursor)
                        .unwrap_or_else(|| {
                            panic!("missing scenario answer at {:?}", engine.decision())
                        })
                        .clone();
                    cursor += 1;
                    result
                }
            };
            step = answer(engine, registry, raw);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(
            cursor,
            answers.len(),
            "every declared answer reached a public pause"
        );
    }
    #[test]
    fn placed_exermon_invokes_its_mandatory_digivolving_box_as_pal_and_keeps_both_security_branches()
     {
        let registry = registry();
        let mut game = board();
        game.players[0].security = vec![SecCard::down("ST1-03".into()); 3];
        game.players[0].battle = vec![
            instance(1, &["P-147"], false),
            instance(2, &["BT1-085"], false),
        ];
        game.players[0].hand = vec!["P-150".into(), "BT6-038".into()];
        game.players[1]
            .battle
            .push(instance(10, &["BT1-085"], false));
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::Iids(vec![10]),
                Answer::Iids(vec![10]),
            ],
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["P-150", "P-147"]
        );
        assert_eq!(engine.committed().players[0].hand, vec!["BT6-038"]);
        assert!(engine.committed().players[1].battle[0].suspended);
        assert!(crate::restriction_active(
            engine.committed(),
            &registry,
            10,
            Restriction::Unsuspend
        ));
        assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 5000);
        assert!(engine.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated {source,invoked_from:Some(invoked),..} if source.card.as_deref()==Some("P-147") && invoked.card.as_deref()==Some("P-150"))));
    }
    #[test]
    fn absent_tamer_has_no_dp_bonus_and_decline_pays_no_card() {
        let registry = registry();
        let mut game = board();
        game.players[0].battle.push(instance(1, &["P-147"], false));
        game.players[0].hand = vec!["P-150".into()];
        assert_eq!(crate::effective_dp(&game, &registry, 1), 2000);
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(None)],
        );
        assert_eq!(engine.committed().players[0].hand, vec!["P-150"]);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "P-147"),
            "the 2000-DP Pal loses its security battle"
        );
    }
    #[test]
    fn a_synthetic_level_four_pulsemon_card_without_a_digivolving_box_is_still_a_payable_card() {
        static NO_EVOLVE: CardDef = CardDef {
            number: "T536-PULSE4-NO-EVOLVE",
            name: "パルスモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&NO_EVOLVE);
        let registry = Registry::new(cards);
        let mut game = board();
        game.players[0].battle = vec![
            instance(1, &["P-147"], false),
            instance(2, &["BT1-085"], false),
        ];
        game.players[0].hand = vec![NO_EVOLVE.number.into()];
        let mut engine = Engine::new(game, &registry);
        scripted(
            &mut engine,
            &registry,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0])],
        );
        assert_eq!(
            engine.committed().players[0].battle[0].stack(),
            vec!["T536-PULSE4-NO-EVOLVE", "P-147"]
        );
        assert!(engine.committed().players[0].hand.is_empty());
        assert!(!engine.events().iter().any(|event|matches!(event,ClientEvent::EffectActivated {invoked_from:Some(card),..} if card.card.as_deref()==Some(NO_EVOLVE.number))));
    }

    #[test]
    fn paid_exermon_requires_its_real_digivolving_target_choice() {
        let registry = registry();
        let mut game = board();
        game.players[0].security = vec![SecCard::down("ST1-03".into()); 3];
        game.players[0].battle = vec![
            instance(1, &["P-147"], false),
            instance(2, &["BT1-085"], false),
        ];
        game.players[0].hand = vec!["P-150".into()];
        game.players[1]
            .battle
            .push(instance(10, &["BT1-085"], false));
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            input(
                &mut engine,
                &registry,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player
                })
            ),
            StepResult::AwaitDecision
        );
        assert!(
            matches!(engine.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseCards {options, ..} if options == &["P-150"])
        );
        assert_eq!(
            answer(&mut engine, &registry, Answer::Indices(vec![0])),
            StepResult::AwaitDecision,
            "the paid card must invoke its mandatory digivolving target choice"
        );
        let decision = engine.decision().unwrap();
        assert_eq!(decision.chooser, 0);
        assert_eq!(decision.prompt.source.as_deref(), Some("P-147"));
        assert_eq!(decision.prompt.invoked_from.as_deref(), Some("P-150"));
        assert!(
            matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon {options, ..} if options == &vec![10])
        );
        assert_eq!(
            engine.game().players[0].battle[0].stack(),
            vec!["P-150", "P-147"]
        );
        answer(&mut engine, &registry, Answer::Iids(vec![10]));
        answer(&mut engine, &registry, Answer::Iids(vec![10]));
        assert!(engine.committed().players[1].battle[0].suspended);
        assert!(crate::restriction_active(
            engine.committed(),
            &registry,
            10,
            Restriction::Unsuspend
        ));
    }
}
