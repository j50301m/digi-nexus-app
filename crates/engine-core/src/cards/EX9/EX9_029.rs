//! EX9-029 Unimon（ユニモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, Mythical Beast/DM/Ver.3,
//! Vaccine.
//! Digivolve: Yellow cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face
//!         down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [When Digivolving] [When Attacking] [Once Per Turn] By placing 1 card in your hand face down
//!         as this Digimon's bottom digivolution card, if you have as many or fewer security cards as
//!         this Digimon has face-down digivolution cards, ＜Recovery +1 ≪Deck≫＞.
//! Inherited: [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! - inherited `[When Attacking][OPT]`: 1 opponent Digimon gets -2000 DP for the turn (EX8-032 idiom).
//!
//! References: Q4783, §15-7-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_029::PLACE_RECOVERY_GATE;

use crate::decision::prompt::catalog::ex9_029::RECOVERY_DEBUFF;

/// `[When Digivolving][When Attacking][OPT]`: place 1 hand card face down; if own security cards ≤ this
/// Digimon's face-down digivolution cards (counting the just-placed one, Q4783), ＜Recovery +1 ≪Deck≫＞.
static PLACE_THEN_RECOVERY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_RECOVERY_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
            host: CostPlacementHost::This,
            prompt: &PLACE_ONE_HAND_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            let facedown = facedown_digivolution_count(ctx.game, me);
            if ctx.game.security_len(ctx.controller) > facedown {
                return Ok(Outcome::Nothing);
            }
            // ＜Recovery +1 ≪Deck≫＞: place the top card of your deck onto your security stack (§16-6).
            Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

/// Inherited `[When Attacking][OPT]`: 1 opponent Digimon gets -2000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RECOVERY_DEBUFF)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-029",
    name: "ユニモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        crate::TypeTrait::MYTHICAL_BEAST,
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
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
                "[When Digivolving] [When Attacking] [Once Per Turn] By placing 1 card in your hand face down as this Digimon's bottom digivolution card, if you have as many or fewer security cards as this Digimon has face-down digivolution cards, ＜Recovery +1 ≪Deck≫＞.",
                "【進化時】【アタック時】[ターンに1回]自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、自分のセキュリティ枚数がこのデジモンの裏向きの進化元枚数以下なら、≪リカバリー+1《デッキ》≫。",
                "【進化時】【攻擊時】［每回合1次］將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，若我方安全區卡片張數少於等於此數碼寶貝背面朝上的進化元卡張數，《復活+1《卡組》》。",
                "【进化时】【攻击时】[每回合1次]可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，且若我方安防卡牌张数不多于此数码宝贝正面朝下的进化源张数，则《恢复+1〈卡组〉》。",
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
            stages: &PLACE_THEN_RECOVERY_STAGES,
        };
        &[
            Effect::staged(When::Main, TRAINING_BOX),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            // [Inherited] [When Attacking] [Once Per Turn] 1 opp Digimon gets -2000 DP for the turn.
            Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| inherited_debuff(ctx),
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

    static YEL3: CardDef = CardDef {
        number: "T-YEL3",
        name: "Yel3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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

    #[test]
    fn the_placement_is_the_cost_and_the_rest_is_what_it_buys() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-029"]));
        g.players[0].hand = vec!["T-FILL".into()];

        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-029".into()),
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
        g.players[0].battle.push(inst(1, &["EX9-029"]));
        g.players[0].deck = vec!["EX9-029".into()];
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

    // [When Digivolving]: with 0 pre-existing face-down cards, placing 1 (cost) makes the count 1;
    // own security count is 0 ≤ 1, so ＜Recovery +1＞ fires (the deck top moves to security).
    #[test]
    fn when_digivolving_recovers_when_gate_passes() {
        let reg = Registry::new(vec![&CARD, &YEL3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8; // above the digivolve cost of 2
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-YEL3"]));
        g.players[0].hand = vec!["EX9-029".into(), "T-FILL".into()];
        // Deck: [security-recovery card, §8-1-3 draw card] — the draw pops the tail first.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[0].security = Vec::new(); // 0 security ≤ 1 face-down ⇒ gate passes
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))], // accept, then place the cost card
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the board");
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "pays the place-hand-facedown cost"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1＞ fires (security 0 ≤ face-down 1)"
        );
    }

    // [When Attacking]: own security count (2) > face-down count (1 after the place). Q4783: the
    // COST is still paid (the place still happens), but no ＜Recovery＞.
    // The DECK is stocked deliberately: ＜Recovery +1 ≪Deck≫＞ is `Op::ToSecurityFromDeck`, which is
    // a silent no-op on an empty deck — without cards to move, "security stayed at 2" would be true
    // whether or not the gate held, and widening `security <= facedown` would leave this green.
    #[test]
    fn when_attacking_pays_cost_but_no_recovery_when_gate_fails() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-029"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // a recovery WOULD have somewhere to draw from
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        // A weak, suspended target (§11-2) so EX9-029 (4000 DP) survives the battle unscathed.
        let mut target = inst(10, &["T-FILL"]);
        target.suspended = true;
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the board");
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "the cost is still paid (Q4783)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "no ＜Recovery＞ when security (2) > face-down (1)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "…and the deck was never touched"
        );
    }

    // §15-7-2: with an EMPTY hand the "by placing 1 card in your hand face down" cost is unpayable,
    // so the WHOLE box is skipped — the gated ＜Recovery＞ never gets a chance to run either. The
    // board is rigged so a box that DID run would be loud: 0 security ≤ 1 face-down passes the gate,
    // and the deck has cards for the recovery to move. Only the hand is empty.
    // REVERT-PROOF: change the `let … else { return Nothing }` to push the place op only when it
    // exists (continuing past an unpayable cost) and the recovery fires — security 0 → 1, deck 2 → 1.
    #[test]
    fn empty_hand_skips_the_box() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-029"]));
        g.players[0].hand = Vec::new(); // the cost cannot be paid
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].security = Vec::new(); // 0 ≤ 1 — the gate WOULD pass if the box ran
        let mut target = inst(10, &["T-FILL"]);
        target.suspended = true; // §11-2 attackable; 2000 DP loses to EX9-029's 4000
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the attacker survived");
        assert!(
            me.facedown_digivolution().is_empty(),
            "nothing was placed — the cost was unpayable"
        );
        assert!(
            c.players[0].security.is_empty(),
            "and no ＜Recovery＞ ran off the back of an unpaid cost"
        );
        assert_eq!(c.players[0].deck.len(), 2, "the deck is untouched");
    }

    // §15-7-4: the placement is the player's choice. The board would pass the ＜Recovery＞ gate
    // (0 security ≤ 1 face-down), so declining is the only reason nothing happens.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["EX9-029"]));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].security = Vec::new();
        let mut target = inst(10, &["T-FILL"]);
        target.suspended = true;
        g.players[1].battle.push(target);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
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
                    == Some(&PLACE_RECOVERY_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLACE_RECOVERY_GATE)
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
            c.players[0].security.is_empty(),
            "declined → no ＜Recovery＞"
        );
    }

    // Inherited [When Attacking][OPT]: 1 opponent Digimon gets -2000 DP for the turn. Buried under a
    // host so the ＜Training＞/place-then-recovery TOP boxes stay dormant (isolates the inherited box).
    #[test]
    fn inherited_debuffs_opponent_dp() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-029", "T-HOST"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000 - 2000,
            "the picked opponent Digimon gets -2000 DP for the turn"
        );
    }
}
