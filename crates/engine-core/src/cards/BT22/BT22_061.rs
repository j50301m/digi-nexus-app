//! BT22-061 Vademon（ベーダモン） — Digimon / Black / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Alien][DM][Ver.2].
//! Digivolve: Black Lv.4: Cost 4.
//!   [Special Digivolution Condition] [Digivolve] [Vegiemon]: Cost 3 / Lv.4 w/[DM] trait: Cost 4.
//! [Effect]
//!   When any of your [Ver.2] trait Digimon would digivolve into this card, for each of its face-down
//!     digivolution cards, reduce the digivolution cost by 1.
//!   ＜Fragment ≪3≫＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's
//!     Digimon. Then, by trashing this Digimon's bottom face-down digivolution card, return 1 of your
//!     opponent's play cost 4 or lower Digimon or Tamers to the hand.
//! [Inherited] [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may
//!   change the attack target to this Digimon.
//! [Security] (none)
//! Q&A: Q4915 — the face-down reduction STACKS with other reductions (e.g. EX9-070 [Meat]).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_061::BOUNCE_GATE;
use crate::decision::prompt::catalog::bt22_061::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt22_061::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt22_061::REDIRECT_GATE;

/// effect[0]: a [Ver.2] source digivolving into this card reduces the cost by its face-down count.
fn cost_reduce_per_facedown(ctx: &IncomingDigivolutionCtx) -> RunResult {
    common::cost_reduce_per_facedown_by_trait(
        ctx,
        &crate::card_query::catalog::bt22_061::TRAIT_EXACT_1,
    )
}

/// effect[2] `[When Digivolving][When Attacking][OPT]`: ＜De-Digivolve 1＞ then (by trashing the
/// bottom face-down dvc) bounce a cost-4-or-lower opponent Digimon/Tamer.
static DEDIGIVOLVE_THEN_BOUNCE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // Part 1: ＜De-Digivolve 1＞ 1 opponent Digimon (mandatory pick if any).
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if !opps.is_empty()
            && let Some(t) = ctx
                .pick_from_iids_prompt(opps, 1, 1, &DEDIGIVOLVE_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::DeDigivolve { iid: t, max: 1 });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&BOUNCE_GATE),
        payment: CostPlan::One(CostPart::TrashBottomFacedown {
            host: CostPlacementHost::This,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let targets: Vec<Iid> = ctx
                .game
                .battle(1 - ctx.controller)
                .filter(|inst| {
                    top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                        (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(4)
                    })
                })
                .map(|inst| inst.iid())
                .collect();
            let Some(target) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &BOUNCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
        }),
    }),
};

/// Inherited `[Opponent's Turn][OPT]`: change the attacking opponent's target to the carrier.
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&REDIRECT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
        target: AttackTarget::Digimon(me),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-061",
    name: "ベーダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Vegiemon]: Cost 3 — a BARE bracket (§2-3-1-2 EXACT name,): [RedVegiemon] only
        // CONTAINS it.
        DigivolveReq {
            name_exact: Some("ベジーモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Lv.4 w/[DM] trait: Cost 4.
        DigivolveReq {
            level: Some(4),
            cost: 4,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ALIEN,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
    ],
    properties: &[Property::Fragment { count: 3 }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to this Digimon.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象をこのデジモンに変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為此數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为此数码宝贝。",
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
                "[When Digivolving] [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, by trashing this Digimon's bottom face-down digivolution card, return 1 of your opponent's play cost 4 or lower Digimon or Tamers to the hand.",
                "【進化時】【アタック時】[ターンに1回]相手のデジモン1体を≪退化1≫。その後、このデジモンの裏向きの進化元を下から1枚破棄することで、登場コスト4以下の相手のデジモン/テイマー1体を手札に戻す。",
                "【進化時】【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。之後，從下面廢除此數碼寶貝背面朝上的進化元卡1張，並將對方1隻登場消耗值4以下的數碼寶貝/馴獸師放回手牌。",
                "【进化时】【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。此后，可丢弃此数码宝贝最下方的1张正面朝下的进化源，并将对方1只登场费用不高于4的数码宝贝/驯兽师放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When any of your [Ver.2] trait Digimon would digivolve into this card, for each of its face-down digivolution cards, reduce the digivolution cost by 1.",
                "特徴に「Ver.2」を持つ自分のデジモンがこのカードに進化するとき、そのデジモンの裏向きの進化元1枚ごとに、支払う進化コスト-1。",
                "我方擁有「Ver.2」特徵的數碼寶貝進化成這張卡片時，該數碼寶貝每有1張背面朝上的進化元卡，耗費進化消耗值-1。",
                "当我方拥有“Ver.2”特征的数码宝贝将要进化成此卡牌时，该数码宝贝每持有1张正面朝下的进化源，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| cost_reduce_per_facedown(ctx),
        }),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &DEDIGIVOLVE_THEN_BOUNCE_STAGES,
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[
            crate::TypeTrait::ALIEN,
            crate::TypeTrait::DM,
            crate::TypeTrait::VER_2,
        ],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn structure_fragment_reducer_and_redirect() {
        assert!(CARD.properties.contains(&Property::Fragment { count: 3 }));
        assert!(CARD.effects.iter().any(|e| e.when == When::WouldDigivolve));
        assert!(
            CARD.effects
                .iter()
                .any(|e| e.when == When::WhenOpponentAttacks)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ベジーモン") && r.cost == 3)
        );
    }

    // [When Digivolving]: ＜De-Digivolve 1＞ the opponent (part 2 skipped — no face-down dvc).
    // effect[0] `When::WouldDigivolve`: a [Ver.2] trait source with 2 face-down dvc digivolving
    // into this card reduces the digivolve cost by 2 (line cost 4 → paid 2).
    #[test]
    fn would_digivolve_reduces_cost_by_source_facedown_count() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        let mut src = inst(1, &["T-SRC"], false);
        src.set_facedown_digivolution(vec!["T-SRC".into(), "T-SRC".into()]);
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT22-061".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("DM"))
        );
        r = e.answer_choice(Answer::Number(1));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Bool(false));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 6, "line cost 4 - 2 face-down = paid 2");
    }

    // Inherited `[Opponent's Turn][OPT]` (effect[2]): redirect an opponent's attack to the carrier.
    // BT22-061 must be BURIED (not top of stack) for its ActiveAt::Inherited box to be live.
    #[test]
    fn inherited_redirects_opponent_attack_to_self() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_BASE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn is attacking
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-061", "T-SRC"], false)); // carrier, BT22-061 buried
        g.players[1].battle.push(inst(10, &["T-OB"], false));
        g.players[0].security = vec!["T-OB".into()]; // security should be untouched (redirected)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "attack was redirected to the carrier, not the security stack"
        );
    }

    #[test]
    fn digivolving_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC"], false));
        g.players[0].hand = vec!["BT22-061".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"], false)); // Lv.5 over Lv.4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("DM"))
        );
        r = e.answer_choice(Answer::Number(1));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(vec![
                    options.into_iter().find(|&x| x == 10).unwrap_or(0),
                ])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opponent ＜De-Digivolve 1＞'d to its Lv.4 base"
        );
    }
    // Regression: "play cost 4 or lower" is the bounce target's CURRENT play cost (N2,
    // Q2647 — a `Modifier::PlayCost` on the instance folds in). The printed-6 foe under a −2 buff
    // costs 4 NOW and is bounceable. (The printed read saw 6 and never offered the bounce.)
    #[test]
    fn bounce_target_is_judged_by_its_current_play_cost() {
        let reg = Registry::new(vec![&CARD, &SRC, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        let mut src = inst(1, &["T-SRC"], false);
        src.set_facedown_digivolution(vec!["T-SRC".into()]); // the "by trashing" cost is payable
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT22-061".into()];
        g.players[0].deck = vec!["T-SRC".into()];
        let mut foe = inst(10, &["T-OT"], false); // printed 6 (a single card: the de-digivolve no-ops)
        foe.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-2),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Black") && labels[1].en.contains("DM"))
        );
        r = e.answer_choice(Answer::Number(1));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10)
                && c.players[1].hand.iter().any(|x| x == "T-OT"),
            "cost 6 − 2 = 4 NOW ⇒ bounceable ⇒ returned to hand"
        );
    }

    /// The `[Special Digivolution Condition]` bracket is BARE, so it is a §2-3-1-2 EXACT
    /// name (`name_exact`), never the §2-3-1-3 "in its name" contains field. BT10-047 [RedVegiemon] merely CONTAINS the bracketed name.
    ///
    /// Both fixtures are off-colour and off-level for the printed line, so the special line is the
    /// only one that can accept them — which is what makes the second assertion mean "the name
    /// criterion rejected it" and not "some other line happened not to match".
    #[test]
    fn special_line_reads_an_exact_name_not_a_contains() {
        static EXACT_SRC: CardDef = CardDef {
            number: "T-EX",
            name: "ベジーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CONTAINS_SRC: CardDef = CardDef {
            number: "T-CT",
            name: "レッドベジーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EXACT_SRC, &CONTAINS_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-EX"], false));
        g.players[0].battle.push(inst(2, &["T-CT"], false));
        g.players[0].hand = vec!["BT22-061".into()];
        g.players[0].deck = vec!["T-EX".into(), "T-EX".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an exact [Vegiemon] satisfies the bare bracket"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "[RedVegiemon] only CONTAINS the bracketed name, so no line accepts it"
        );
    }
}
