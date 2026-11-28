//! BT25-057 Monarchlizamon.
//! digimon; green, black; play cost D; level 5; DP 8000.
//! Traits: Cyborg, Glowing Dawn, BEATBREAK.
//! Form: Ultimate. Attribute: Data.
//! Digivolve:
//! green/black Lv.4: Cost 4.
//! DUAL: green; use cost 4.
//! Effect:
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Glowing Dawn] trait: Cost 3
//! [When Digivolving] [When Attacking] [Once Per Turn] By trashing the bottom face-down card under any of your Tamers, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.[When Digivolving] This Digimon may battle 1 of your opponent's Digimon.
//! [DUAL Effect] ＜Use Req. ([Glowing Dawn] trait)＞ (Specified cards let you ignore color requirements.)[Main] 1 of your Digimon gains ＜Rush＞, ＜Security A. +1＞ and +5000 DP until your opponent's turn ends. Then, it may attack.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_057::BATTLE_GATE;
use crate::decision::prompt::catalog::bt25_057::BATTLE_PICK;
use crate::decision::prompt::catalog::bt25_057::COST_GATE;
use crate::decision::prompt::catalog::bt25_057::DEDIG_PICK;
use crate::decision::prompt::catalog::bt25_057::GRANT_PICK;

/// effect[0] `[When Digivolving][When Attacking][OPT]`: by trashing the bottom stored face-down
/// card under any of your Tamers, ＜De-Digivolve 1＞ 1 opponent Digimon.
static COST_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if let Event::Attacking { iid, .. } = ctx.event.clone()
            && ctx.self_iid.clone() != Some(iid)
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DeDigivolve {
                iid: target,
                max: 1,
            }]))
        }),
    }),
};

/// effect[1] `[When Digivolving]`: this Digimon may battle 1 opponent Digimon (C1).
fn may_battle(ctx: &ActivationCtx) -> RunResult {
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    if opps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&BATTLE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(opps, 1, 1, &BATTLE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BattleByEffect {
            attacker,
            target,
            comparison: BattleComparison::Rules,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// DUAL `[Main]`: 1 of your Digimon gains ＜Rush＞/＜Security A. +1＞/+5000 DP until the
/// current turn ends; then it may attack (player OR Digimon — C2 `Any` scope).
fn dual_main(ctx: &Ctx) -> RunResult {
    let yours = ctx.all_digimons(Filter::your_digimon());
    if yours.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(yours, 1, 1, &GRANT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = Duration::ThisTurn;
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Rush,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::SecurityAttack(1),
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: target.clone(),
            delta: 5000,
            duration: dur,
        },
        // "Then, it may attack." — the decline is built into the op's mode offer (C2).
        Op::OptionalDigimonAttack {
            attacker: target,
            scope: OptionalAttackScope::Any,
            end_of_turn: false,
        },
    ]))
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    glowing_dawn(card, &crate::card_query::catalog::bt25_057::TRAIT_EXACT_1)
}

pub static CARD: CardDef = CardDef {
    number: "BT25-057",
    name: "モナークリザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["グローイングドーン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    properties: &[Property::ArtsDigivolve],
    dual: Some(DualSide {
        name: "ファイナルジャッジメント",
        colors: &[Color::Green],
        use_cost: CardNumber::new(4),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual_main(ctx),
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon gains ＜Rush＞, ＜Security A. +1＞ and +5000 DP until your opponent's turn ends. Then, it may attack.",
                "【メイン】ターン終了まで、自分のデジモン1体は≪速攻≫と≪Sアタック+1≫を得て、DP+5000。その後、そのデジモンでアタックできる。",
                "【主要】在回合結束前，我方1隻數碼寶貝獲得《速攻》和《S攻擊+1》、DP值+5000。之後，可以使用該數碼寶貝進行攻擊。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除）",
                "【主要】直到回合结束为止，我方的1只数码宝贝获得《速攻》和《安防攻击+1》效果，且DP+5000。此后，可以用该数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] By trashing the bottom face-down card under any of your Tamers, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【進化時】【アタック時】[ターン1回]自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、相手のデジモン1体を≪退化1≫。",
                "【進化時】【攻擊時】［每回合1次］從最下面廢除1張我方馴獸師下面背面朝上的卡片，並將對方1隻數碼寶貝《退化1》。",
                "【进化时】【攻击时】[每回合1次]可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] This Digimon may battle 1 of your opponent's Digimon.",
                "【進化時】このデジモンと相手のデジモン1体でバトルできる。",
                "【進化時】此數碼寶貝可以與對方1隻數碼寶貝對戰。",
                "【进化时】可以用此数码宝贝和对方的1只数码宝贝进行战斗。\n选项：最终审判\n\n《使用条件《特征“光辉黎明”》》（我方存在指定的卡牌也可以无视颜色条件）",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &COST_DEDIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_battle(ctx),
            },
        ),
    ],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Lv.4 with [Glowing Dawn]: the trait-line digivolve source AND ＜Use Req.＞ waiver.
    static GD4: CardDef = CardDef {
        number: "T-GD4",
        name: "GDFourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // Plain low-level field cards for the DUAL colour requirement (satisfy NO digivolve line,
    // so the post-use §18-2-2 arts-source pick never pauses).
    static GRN3: CardDef = CardDef {
        number: "T-GRN3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLK3: CardDef = CardDef {
        number: "T-BLK3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GD4, &GRN3, &BLK3, &TAMER, &OPP4, &OPP3, &FILL])
    }

    // The GD trait line costs 3, and BOTH [When Digivolving] boxes fire (Q6341): the by-cost
    // De-Digivolve pops the opponent's top digivolution card, and the effect battle deletes the
    // now-3000 target (8000 vs 3000, a §14 battle deletion).
    #[test]
    fn gd_line_digivolve_fires_dedigivolve_cost_and_effect_battle() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GD4"]));
        let mut tamer = inst(2, &["T-TAMER"]);
        tamer.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT25-057".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPP3", "T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options == vec![10] || options == vec![2]);
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [Glowing Dawn] trait line costs 3");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|t| t.stored_facedown().is_empty()),
            "the by-cost trashed the Tamer's stored face-down card"
        );
        assert!(
            e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. })),
            "the effect battle is a visible log fact"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "De-Digivolve stripped the 4000 top, then the battle deleted the 3000 remainder"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Monarchlizamon (8000) survived the battle"
        );
    }

    // DUAL [Main] (use cost 4): the picked Digimon gains ＜Rush＞/＜Security A. +1＞/+5000 DP and
    // the `Any`-scope attack offer includes the player — attacking checks security.
    #[test]
    fn dual_main_grants_and_optional_attack_hits_the_player() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GRN3"]));
        g.players[0].battle.push(inst(2, &["T-BLK3"]));
        g.players[0].hand = vec!["BT25-057".into()];
        g.players[1].security = vec![SecCard::down("T-TAMER".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_attack_offer = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseMode { labels, .. } => {
                    saw_attack_offer = true;
                    assert!(
                        labels.iter().any(|l| l.en == "player"),
                        "the Any scope offers the player"
                    );
                    let idx = labels.iter().position(|l| l.en == "player").unwrap_or(0);
                    e.answer_choice(Answer::Number(idx as i32))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_attack_offer, "the optional attack was offered");
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4, "the Option side pays use cost 4");
        assert_eq!(
            c.players[1].security.len(),
            0,
            "the granted attack checked security (＜Security A. +1＞ over an empty stack stops at 1)"
        );
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker on field");
        assert!(attacker.suspended, "the attack suspended on declaration");
        assert_eq!(
            c.players[0].trash,
            vec!["BT25-057".to_string()],
            "§9-1-5 trash after use"
        );
    }

    // Fail-quiet edges: with no opponent Digimon and no stored-facedown Tamer, a digivolve pauses
    // on NOTHING (both boxes skip silently) and no battle fact is logged.
    #[test]
    fn digivolve_with_no_targets_is_silent() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-GD4"]));
        g.players[0].hand = vec!["BT25-057".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // T-GD4 satisfies both the GD-trait line (cost 3) and the standard line (cost 4) — the
        // Choose the cost line, then the order of the two triggered effects.
        if r == StepResult::AwaitDecision {
            assert!(
                matches!(
                    e.decision().map(|d| d.kind.selection_kind().clone()),
                    Some(DecisionKind::ChooseMode { .. })
                ),
                "only the digivolve-line mode pick may pause"
            );
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::AwaitDecision);
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        r = e.answer_choice(Answer::Number(2));
        assert_eq!(
            r,
            StepResult::Idle,
            "no payable cost + no opponent Digimon → no effect pauses"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::BattleByEffect { .. })),
            "no battle happened"
        );
    }
    #[test]
    fn dual_monarchlizamon_grants_only_for_the_current_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["ST4-09"])];
            game.players[owner].hand = vec!["BT25-057".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::UseOption {
                        player: owner,
                        hand_idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Number(0)),
                StepResult::Idle
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 1), 12000);
            for keyword in [Property::Rush, Property::SecurityAttack(1)] {
                assert!(crate::has_keyword(engine.game(), &registry, 1, keyword));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 1),
                7000,
                "the Japanese DUAL side says the current turn"
            );
            for keyword in [Property::Rush, Property::SecurityAttack(1)] {
                assert!(!crate::has_keyword(engine.game(), &registry, 1, keyword));
            }
        }
    }
}
