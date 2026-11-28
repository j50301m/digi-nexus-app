//! EX9-031 Etemon（エテモン） — Yellow Digimon, Lv.5, DP 8000, play cost 8, Ultimate, Puppet/DM/Ver.3, Virus.
//! Digivolve: Yellow cost 4 from Lv.4.
//! [Special Digivolution Condition] [Digivolve] [Sukamon]: Cost 3 / Lv.4 w/[DM] trait: Cost 4.
//! Effect: When any of your [Ver.3] trait Digimon would digivolve into this card, for each of their
//!         face-down digivolution cards, reduce the digivolution cost by 1.
//!         ＜Security A. +1＞
//!         [When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom
//!         face-down digivolution card, ＜Recovery +1 ≪Deck≫＞.
//! Inherited: [All Turns] [Once Per Turn] When your security stack is removed from, 1 of your
//!            opponent's Digimon gets -4000 DP for the turn.
//! Security: (none)
//!
//! References: §15-7-2, §15-7-4, §16-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_031::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex9_031::TRASH_RECOVERY_GATE;

/// effect[0]: a [Ver.3] source digivolving into this card reduces the cost by its face-down count.
fn cost_reduce_ver3(ctx: &IncomingDigivolutionCtx) -> RunResult {
    common::cost_reduce_per_facedown_by_trait(
        ctx,
        &crate::card_query::catalog::ex9_031::TRAIT_EXACT_1,
    )
}

/// effect[1] `[When Digivolving][When Attacking][OPT]`: by trashing this Digimon's bottom face-down
/// digivolution card, ＜Recovery +1 ≪Deck≫＞. Unpayable (no face-down card) ⇒ the box does nothing.
static TRASH_FACEDOWN_RECOVERY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_RECOVERY_GATE),
    payment: CostPlan::One(CostPart::TrashBottomFacedown {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }]))
    }),
});

/// Inherited `[All Turns][Once Per Turn]` `When::WhenSecurityRemoved`: when YOUR OWN security stack
/// is removed from, 1 opponent Digimon gets -4000 DP for the turn (mandatory pick if any target).
fn inherited_on_own_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "when YOUR security stack is removed from"
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-031",
    name: "エテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Sukamon]: Cost 3.
        DigivolveReq {
            name_exact: Some("スカモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DM] trait: Cost 4.
        DigivolveReq {
            level: Some(4),
            cost: 4,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_3,
    ],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【お互いのターン】[ターンに1回]自分のセキュリティが減ったとき、ターン終了まで、相手のデジモン1体をDP-4000。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing this Digimon's bottom face-down digivolution card, ＜Recovery +1 ≪Deck≫＞.",
                "【進化時】【アタック時】[ターンに1回]このデジモンの裏向きの進化元を下から1枚破棄することで、≪リカバリー+1《デッキ》≫。",
                "【進化時】【攻擊時】［每回合1次］從下面廢除此數碼寶貝背面朝上的進化元卡1張，《復活+1《卡組》》。",
                "【进化时】【攻击时】[每回合1次]可丢弃此数码宝贝最下方的1张正面朝下的进化源，并《恢复+1〈卡组〉》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When any of your [Ver.3] trait Digimon would digivolve into this card, for each of their face-down digivolution cards, reduce the digivolution cost by 1.",
                "特徴に「Ver.3」を持つ自分のデジモンがこのカードに進化するとき、そのデジモンの裏向きの進化元1枚ごとに、支払う進化コスト-1。",
                "我方擁有「Ver.3」特徵的數碼寶貝進化成這張卡片時，該數碼寶貝每有1張背面朝上的進化元卡，耗費進化消耗值-1。",
                "当我方拥有“Ver.3”特征的数码宝贝将要进化成此卡牌时，该数码宝贝每持有1张正面朝下的进化源，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        // "When any of your [Ver.3] Digimon would digivolve into this card, reduce the cost per
        // face-down dvc" — off-field reducer on this card.
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cost_reduce_ver3(ctx),
        }),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &TRASH_FACEDOWN_RECOVERY_STAGES,
            },
        ),
        // Inherited [All Turns][Once Per Turn] on YOUR security removal → -4000 DP an opponent.
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_own_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Ver.3] Lv.4 source whose printed line accepts a Lv.3 yellow host — used to test the
    // off-field cost reducer digivolving INTO Etemon.
    static VER3_SRC: CardDef = CardDef {
        number: "T-V3S",
        name: "Ver3src",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            crate::TypeTrait::PUPPET,
            crate::TypeTrait::DM,
            crate::TypeTrait::VER_3,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p0 Digimon whose [Main] trashes the TOP of p0's OWN security (drives WhenSecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-STR",
        name: "SecTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0]: a [Ver.3] source with 2 face-down digivolution cards digivolving into Etemon gets
    // its cost reduced by 2 (line cost 4 → 2 paid).
    #[test]
    fn ver3_source_gets_cost_reduced_by_facedown_count() {
        let reg = Registry::new(vec![&CARD, &VER3_SRC, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        // The source (VER3_SRC, Lv.4) with 2 face-down digivolution cards; Etemon in hand.
        let mut src = inst(1, &["T-V3S"]);
        src.set_facedown_digivolution(vec!["T-JUNK".into(), "T-JUNK".into()]);
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-031".into()];
        g.players[0].deck = vec!["T-JUNK".into(); 2]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        // Digivolve the source into Etemon (line cost 4, reduced by 2 face-down = 2 paid).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let answer = match d.kind.selection_kind() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(d.prompt.intent, PickIntent::DigivolveCost);
                    assert_eq!(labels.len(), 2);
                    Answer::Number(0)
                }
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(false),
                other => panic!("unexpected decision {other:?}"),
            };
            r = e.answer_choice(answer);
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("EX9-031"),
            "digivolved into Etemon"
        );
        assert_eq!(
            c.memory,
            6 - 2,
            "line cost 4 reduced by 2 face-down cards → 2 paid"
        );
    }

    // effect[1] `[When Digivolving]` driven through the real `Engine`: a [Ver.3] source with 2
    // face-down digivolution cards digivolves into Etemon, the box offers its §15-7-4 gate, and
    // accepting really trashes the bottom face-down card and moves the deck top onto security.
    #[test]
    fn when_digivolving_trashes_facedown_and_recovers_through_the_engine() {
        let reg = Registry::new(vec![&CARD, &VER3_SRC, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 40;
        let mut src = inst(1, &["T-V3S"]);
        src.set_facedown_digivolution(vec!["T-JUNK".into(), "T-JUNK".into()]);
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["EX9-031".into()];
        // 1 for the §8-1-3 digivolve draw, 1 for ＜Recovery +1 ≪Deck≫＞, 1 left over to prove the
        // recovery moved exactly one.
        g.players[0].deck = vec!["T-JUNK".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("a readable decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let mine = d.prompt.label.as_ref() == Some(&TRASH_RECOVERY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate;
                    saw_gate |= mine;
                    e.answer_choice(Answer::Bool(mine))
                }
                DecisionKind::ChooseMode { ref labels, .. } => {
                    e.answer_choice(Answer::Number(labels.len().saturating_sub(1) as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the trash-the-face-down cost was offered as a gate"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("EX9-031"),
            "digivolved into Etemon"
        );
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "the bottom face-down digivolution card was paid as the cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-JUNK"),
            "…and it went to the trash: {:?}",
            c.players[0].trash
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "＜Recovery +1 ≪Deck≫＞ put the deck top onto an empty security stack"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "3 − 1 (§8-1-3 draw) − 1 (the recovery) — exactly one card, not the whole deck"
        );
    }
    // effect[1] `[When Attacking][OPT]`: by trashing the bottom face-down dvc, ＜Recovery +1 ≪Deck≫＞.
    #[test]
    fn trash_facedown_recovers_one_security() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-031"]);
        me.set_facedown_digivolution(vec!["T-JUNK".into()]); // 1 bottom face-down to trash
        g.players[0].battle.push(me);
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()]; // Recovery source
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-031".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashBottomFacedownDigivolution { iid: 1 })),
            "trashes the bottom face-down dvc (cost)"
        );
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::ToSecurityFromDeck { n: 1, .. })),
            "＜Recovery +1 ≪Deck≫＞"
        );

        // No face-down dvc → the cost is unpayable → the box does nothing (REVERT-PROOF).
        let mut g2 = Game::new();
        g2.players[0].battle.push(inst(1, &["EX9-031"])); // no face-down cards
        let ctx2 = (Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("EX9-031".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx2).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "no face-down dvc → unpayable, box skipped"
        );
    }

    // §15-7-4: trashing the face-down digivolution card is the player's choice — a face-down card is
    // worth keeping for the cards that count them, so declining must be possible.
    #[test]
    fn declining_the_gate_keeps_the_facedown_card() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        let mut me = inst(1, &["EX9-031"]);
        me.set_facedown_digivolution(vec!["T-JUNK".into()]);
        g.players[0].battle.push(me);
        g.players[0].deck = vec!["T-JUNK".into(), "T-JUNK".into()];
        let answers = [Answer::Optional(None)];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-031".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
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
            "declined → nothing trashed, no ＜Recovery＞"
        );
    }

    // Inherited [All Turns][Once Per Turn]: when YOUR OWN security is removed from, 1 opponent
    // Digimon gets -4000 DP for the turn. An OPPONENT's security removal does NOT trigger it.
    #[test]
    fn inherited_debuffs_on_own_security_removed() {
        let reg = Registry::new(vec![&CARD, &OPP, &JUNK]);
        // Own removal (player == controller 0) → -4000 on the opponent Digimon.
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-031", "T-JUNK"])); // carrier below a top
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let answers = [Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-031".into()),
            0,
            crate::LiveEvent::SecurityRemoved {
                players: vec![0],
                cause: SecurityRemovalCause::EffectTrash,
            },
            When::WhenSecurityRemoved,
            None,
            None,
            None,
            &answers,
            0,
        );
        match inherited_on_own_security_removed(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(&(o), crate::OpData::ModifyDp {
                        iid: expected_instance_0,
                        delta: -4000,
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                "-4000 DP on the chosen opponent Digimon"
            ),
            other => panic!("expected ops, got {other:?}"),
        }

        // The OPPONENT's security removal (player 1 ≠ controller 0) → no-op ("YOUR security").
        let ctx_opp = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-031".into()),
            0,
            crate::LiveEvent::SecurityRemoved {
                players: vec![1],
                cause: SecurityRemovalCause::EffectTrash,
            },
            When::WhenSecurityRemoved,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            matches!(
                inherited_on_own_security_removed(&ctx_opp).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "the opponent's security removal does not trigger this (YOUR security only)"
        );
    }

    // effect[2] inherited `[All Turns][OPT]` end-to-end: a real removal from p0's own security stack
    // (the SecTrasher's [Main]) fires the box through the Engine.
    #[test]
    fn inherited_debuffs_on_own_security_removed_end_to_end() {
        let reg = Registry::new(vec![&CARD, &OPP, &JUNK, &SEC_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-031", "T-JUNK"])); // the carrier
        g.players[0].battle.push(inst(2, &["T-STR"])); // removes from p0's OWN security
        g.players[0].security = vec!["T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 6000 DP
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the security card was removed — that removal is the trigger"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000 - 4000,
            "the opponent's Digimon took -4000 DP for the turn"
        );
    }
}
