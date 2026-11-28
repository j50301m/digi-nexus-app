//! EX9-060 Devidramon（デビドラモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, Evil Dragon/DM/Ver.5,
//! Virus.
//! Digivolve: Purple cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face
//!         down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 card in your hand face down
//!         as this Digimon's bottom digivolution card, ＜Draw 1＞.
//! Inherited: [On Deletion] Delete 1 of your opponent's level 4 or lower Digimon.
//! Security: (none)
//!
//! References: §15-7-4.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex9_060::PLACE_DRAW_GATE;

use crate::decision::prompt::catalog::ex9_060::ON_DELETION_PICK;

/// `[When Digivolving][When Attacking][OPT]`: place 1 hand card face down (cost), then ＜Draw 1＞.
static PLACE_THEN_DRAW_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_DRAW_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
            host: CostPlacementHost::This,
            prompt: &PLACE_ONE_HAND_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

/// Inherited `[On Deletion]`: delete 1 opponent Digimon of level 4 or lower.
fn on_deletion_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &ON_DELETION_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-060",
    name: "デビドラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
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
        crate::TypeTrait::EVIL_DRAGON,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Delete 1 of your opponent's level 4 or lower Digimon.",
                "【消滅時】Lv.4以下の相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻Lv.4以下的數碼寶貝。",
                "【消灭时】消灭对方1只等级不高于Lv.4的数码宝贝。",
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
                "[When Digivolving] [When Attacking] [Once Per Turn] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, ＜Draw 1＞.",
                "【進化時】【アタック時】[ターンに1回]自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、≪1ドロー≫。",
                "【進化時】【攻擊時】［每回合1次］將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，並《1抽》。",
                "【进化时】【攻击时】[每回合1次]可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，并《抽1张卡》。",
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
            stages: &PLACE_THEN_DRAW_STAGES,
        };
        &[
            Effect::staged(When::Main, TRAINING_BOX),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            // [Inherited] [On Deletion] Delete 1 opponent Digimon of level 4 or lower.
            Effect::new(
                When::OnDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| on_deletion_delete(ctx),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    /// A Purple Lv.3 body: the printed Purple Lv.3 digivolve line's source. It has no [DM] trait, so
    /// only one line matches and no cost choice is asked.
    static P3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn the_placement_is_the_cost_and_the_rest_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-060"]));
        g.players[0].hand = vec!["T-FILL".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-060".into()),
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

    // effect[1] `[When Digivolving]`: the same body off a real digivolve registration — the hand card
    // paid the cost, and ＜Draw 1＞ replaced it.
    #[test]
    fn when_digivolving_places_then_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL, &P3]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["EX9-060".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw + the box's ＜Draw 1＞
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))], // accept, then the cost card
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("デビドラモン");
        assert_eq!(me.stack_top().map(String::as_str), Some("EX9-060"));
        assert_eq!(me.facedown_digivolution().len(), 1, "the cost was paid");
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the digivolve draw + ＜Draw 1＞"
        );
        assert_eq!(c.players[0].hand.len(), 2, "paid one, drew one");
        assert_eq!(c.memory, 8 - 2, "the Purple Lv.3 line cost 2");
    }

    // [When Attacking]: place 1 hand card face down as the cost, then ＜Draw 1＞.
    #[test]
    fn place_then_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILL, &LV4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-060"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-LV4".into(), "T-LV4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still there");
        assert_eq!(me.facedown_digivolution().len(), 1, "the cost was paid");
        assert_eq!(c.players[0].deck.len(), 1, "＜Draw 1＞ landed");
        assert_eq!(c.players[0].hand.len(), 1, "paid one, drew one");
    }

    // Empty hand ⇒ the cost is unpayable ⇒ the box is skipped (no draw, nothing asked).
    #[test]
    fn empty_hand_skips_the_box() {
        let reg = Registry::new(vec![&CARD, &FILL, &LV4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-060"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-LV4".into(), "T-LV4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "no draw");
        assert!(c.players[0].hand.is_empty());
    }

    // §15-7-4: the placement is the player's choice — declining keeps the hand card and draws nothing.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &FILL, &LV4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-060"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-LV4".into(), "T-LV4".into()];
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
                    == Some(&PLACE_DRAW_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLACE_DRAW_GATE)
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
        assert_eq!(c.players[0].deck.len(), 2, "declined → no draw");
        assert_eq!(c.players[0].hand.len(), 1, "declined → the card stays");
    }

    // ＜Training＞ ([Main]): suspend Devidramon to bury the deck top face down beneath it.
    #[test]
    fn training_suspends_and_buries_the_deck_top() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-060"]));
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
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
            .expect("still there");
        assert!(me.suspended);
        assert_eq!(me.facedown_digivolution().len(), 1);
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // Inherited [On Deletion]: the carrier dies in battle → delete 1 opponent Digimon of level 4
    // or lower; the Lv.5 attacker is out of range.
    #[test]
    fn inherited_on_deletion_deletes_lv4() {
        let reg = Registry::new(vec![&CARD, &LV4, &LV5, &FILL]);
        let mut g = base_game();
        g.turn = 1; // the opponent attacks
        g.memory = -3;
        // p0's 2000 carrier with Devidramon buried; it loses to the 7000 attacker.
        g.players[0].battle.push({
            let mut i = inst(1, &["EX9-060", "T-FILL"]);
            i.suspended = true;
            i
        });
        g.players[1].battle.push(inst(20, &["T-LV5"])); // Lv.5 attacker — not deletable
        g.players[1].battle.push(inst(21, &["T-LV4"])); // Lv.4 — the only candidate
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Digimon(1),
            },
            &[Answer::Iids(vec![21])],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.4 Digimon was deleted by the inherited [On Deletion]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.5 attacker was never a candidate"
        );
    }
}
