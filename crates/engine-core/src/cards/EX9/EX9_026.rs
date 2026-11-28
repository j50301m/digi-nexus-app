//! EX9-026 Angemon（エンジェモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Champion, [Angel]/[DM]/[Ver.2],
//!   Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! [Effect]
//!   ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face down
//!     as this Digimon's bottom digivolution card. This effect can also activate in the breeding area.)
//!   [On Play] [When Digivolving] By placing 1 Digimon card in your hand face down as this Digimon's
//!     bottom digivolution card, give 1 of your opponent's Digimon ＜Security A. -1＞ and -3000 DP until
//!     their turn ends.
//! [Inherited]
//!   [On Deletion] If you have 3 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.
//! [Security] (none)
//!
//! - digivolve: printed Yellow Lv.3 line (cost 2) + the SDC "Lv.3 w/[DM] trait: Cost 2" (no colour gate).
//!
//! References: §15-7-2, §15-7-4, §17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_026::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex9_026::PLACE_DEBUFF_GATE;

/// `[On Play][When Digivolving]`: by placing 1 hand card face down, give 1 opponent Digimon
/// ＜Security A. -1＞ and -3000 DP until their turn ends.
static ON_PLAY_WHEN_DIG_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_DEBUFF_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandFacedownUnder {
            host: CostPlacementHost::This,
            prompt: &PLACE_ONE_HAND_FACEDOWN,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let duration = until_their_turn_end(ctx);

            // §15-7-5: the cost stands even when the debuff has no target.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::SecurityAttack(-1),
                    duration: duration.clone(),
                },
                Op::ModifyDp {
                    iid: target,
                    delta: -3000,
                    duration,
                },
            ]))
        }),
    }),
};

/// Inherited `[On Deletion]`: if you have ≤3 security cards, ＜Recovery +1 ≪Deck≫＞.
fn on_deletion_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-026",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[DM] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANGEL,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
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
                "[On Deletion] If you have 3 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.",
                "【消滅時】自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫。",
                "【消滅時】若我方安全區卡片在3張以下，《復活+1《卡組》》。",
                "【消灭时】若我方持有的安防卡牌不多于3张，则《恢复+1〈卡组〉》。",
            ),
        },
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
                "[On Play] [When Digivolving] By placing 1 Digimon card in your hand face down as this Digimon's bottom digivolution card, give 1 of your opponent's Digimon ＜Security A. -1＞ and -3000 DP until their turn ends.",
                "【登場時】【進化時】自分の手札1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、DP-3000。",
                "【登場時】【進化時】將我方1張手牌背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》、DP值-3000。",
                "【登场时】【进化时】可将我方1张手牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果，且其DP-3000。",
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
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_recovery(ctx),
            },
        ),
    ],
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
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
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Digimon hand card to place face down (the cost).
    static HANDDIG: CardDef = CardDef {
        number: "T-HD",
        name: "Handdigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-Digimon (Option) hand card — NOT payable as the cost.
    static HANDOPT: CardDef = CardDef {
        number: "T-HO",
        name: "Handoption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place 1 Digimon hand card face down (cost) → grant opp ＜Security A. -1＞ and -3000 DP.
    // A Yellow Lv.3 body — the printed digivolve line's source (no [DM] trait, so only one line
    // matches and there is no cost choice).
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // ＜Training＞ [Main] (effect index 0): suspending Angemon places the deck's top card face down
    // as its own bottom digivolution card.
    #[test]
    fn training_main_places_deck_top_facedown() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDDIG, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-026"]));
        g.players[0].deck = vec!["T-HD".into(), "T-SRC3".into()]; // tail = deck top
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
            .expect("エンジェモン");
        assert!(
            me.suspended,
            "＜Training＞ suspends this Digimon as its cost"
        );
        assert_eq!(
            me.facedown_digivolution(),
            vec!["T-SRC3".to_string()],
            "the deck's TOP card went under it face down"
        );
        assert_eq!(c.players[0].deck.len(), 1, "…off the deck");
    }

    // [On Play] (effect index 1) end-to-end: paying the printed play cost places the hand Digimon
    // face down and debuffs an opponent.
    #[test]
    fn on_play_end_to_end_places_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDDIG, &HANDOPT, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX9-026".into(), "T-HD".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // §15-7-4: accept the placement cost
                Answer::Indices(vec![0]), // the Digimon hand card placed face down (the cost)
                Answer::Iids(vec![10]),   // the debuff target
            ],
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "both cards left the hand");
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000 - 3000,
            "the opponent took -3000 DP"
        );
        assert!(
            crate::has_keyword(c, &reg, 10, Property::SecurityAttack(-1)),
            "…and ＜Security A. -1＞"
        );
        assert_eq!(c.memory, 6 - 5, "the printed play cost was paid");
    }

    // [When Digivolving] (effect index 2) end-to-end: the same body off the digivolve registration.
    #[test]
    fn when_digivolving_end_to_end_places_and_debuffs() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDDIG, &HANDOPT, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["EX9-026".into(), "T-HD".into()];
        g.players[0].deck = vec!["T-HO".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.facedown_digivolution().len()),
            Some(1),
            "the hand Digimon was placed face down as its bottom digivolution card"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000 - 3000,
            "the opponent took -3000 DP"
        );
        assert_eq!(c.memory, 6 - 2, "the Yellow Lv.3 line cost 2");
    }

    #[test]
    fn on_play_places_digimon_and_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDDIG]);
        // place hand[0] (the Digimon) face down → pick opp iid 10 as the debuff target.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
        ];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-026"]));
        g.players[0].hand = vec!["T-HD".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-026".into()),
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
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::PlaceFacedownAsDigivolution { .. })),
                    "pays the place-Digimon-hand-facedown cost, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::GrantKeyword {
                            keyword: Kw::SecurityAttack(-1),
                            ..
                        }
                    )),
                    "grants ＜Security A. -1＞, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::ModifyDp {
                            iid: 10,
                            delta: -3000,
                            ..
                        }
                    )),
                    "gives -3000 DP, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // The cost pool is ANY hand card (the JA/zh text carries no card-type restriction, and the JA
    // card list takes priority over the EN "1 Digimon card"): a hand holding only an Option pays it.
    #[test]
    fn a_non_digimon_hand_card_pays_the_cost() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDOPT]);
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Iids(vec![10]),
        ];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-026"]));
        g.players[0].hand = vec!["T-HO".into()]; // only an Option in hand
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-026".into()),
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
        let ops = flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::PlaceFacedownAsDigivolution {
                    source: FacedownSource::Hand { index: 0 },
                    ..
                }
            )),
            "the Option in hand is a legal cost, got {ops:?}"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::GrantKeyword {
                    keyword: Kw::SecurityAttack(-1),
                    ..
                }
            )),
            "…and it buys the debuff, got {ops:?}"
        );
    }

    // An EMPTY hand is what makes the cost unpayable — the whole effect is then skipped.
    #[test]
    fn on_play_empty_hand_skips_effect() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDOPT]);
        let answers: [Answer; 0] = [];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-026"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-026".into()),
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
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an empty hand → the cost is unpayable → nothing happens"
        );
    }

    // §15-7-4: with a payable cost the gate is offered, and declining it ends the whole effect —
    // no placement, no debuff.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &HANDDIG]);
        let answers = [Answer::Optional(
            (false).then(|| Box::new(Answer::Indices(vec![0]))),
        )];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-026"]));
        g.players[0].hand = vec!["T-HD".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-026".into()),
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
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "declined → nothing is placed and nothing is debuffed"
        );
    }

    // A 5000 opponent to kill EX9-026's carrier in battle (drives the inherited [On Deletion]).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.5 top so EX9-026's INHERITED [On Deletion] is live (Angemon is an under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // Inherited [On Deletion]: the carrier dies attacking a bigger suspended Digimon; with ≤3
    // security it ＜Recovery +1 ≪Deck≫＞ (deck top → security).
    #[test]
    fn inherited_recovers_with_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &BIG, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // A weak 2000 top over Angemon → the inherited [On Deletion] is live; the top loses in battle.
        g.players[0].battle.push(inst(1, &["EX9-026", "T-TOP"]));
        g.players[0].security = vec!["T-BIG".into()]; // 1 ≤ 3 → recover
        g.players[0].deck = vec!["T-BIG".into()]; // the Recovery source
        g.players[1].battle.push({
            let mut i = inst(2, &["T-BIG"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier died in battle"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "≤3 security → Recovery +1 (deck top → security)"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the Recovery consumed the deck top"
        );
    }

    // Inherited [On Deletion]: with >3 security no Recovery happens.
    #[test]
    fn inherited_no_recovery_with_four_or_more_security() {
        let reg = Registry::new(vec![&CARD, &BIG, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["EX9-026", "T-TOP"]));
        g.players[0].security = vec!["T-BIG".into(); 4]; // 4 > 3 → no recovery
        g.players[0].deck = vec!["T-BIG".into()];
        g.players[1].battle.push({
            let mut i = inst(2, &["T-BIG"]);
            i.suspended = true;
            i
        });
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 4, ">3 security → no Recovery");
        assert_eq!(c.players[0].deck.len(), 1, "deck untouched");
    }
}
