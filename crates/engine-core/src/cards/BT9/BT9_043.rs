//! BT9-043 Magnadramon (X Antibody)（ホーリードラモンX抗体） — Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Holy Dragon]/[Four Great Dragons]/[X Antibody], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [Magnadramon]
//!         [When Digivolving] If [Magnadramon] or [X Antibody] is in this Digimon's digivolution
//!           cards, all of your opponent's Digimon and Security Digimon get -1000 DP for the turn for
//!           each card in your security stack.
//!         [End of Attack][Once Per Turn] You may add the top card of your security stack to your
//!           hand to unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt9_043 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_043::UNSUSPEND_GATE;

/// Q1836: whether a digivolution card (below the active top) of `me` has a NAME equal to
/// "Magnadramon" or "X Antibody" (alias-aware). The [X Antibody] TRAIT does NOT count.
fn has_named_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_EXACT_MAGNADRAMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_named_under_card(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    // N = the controller's own security card count.
    let n = ctx.game.security_len(ctx.controller) as i32;
    if n == 0 {
        return Ok(Outcome::Nothing); // -1000 * 0 = no change
    }
    let delta = -1000 * n;
    let opp = 1 - ctx.controller;
    let mut ops: Vec<Op> = vec![Op::AddTimedDigimonAura {
        controller: ctx.controller,
        dp: delta,
        restriction: None,
        max_digivolution_cards: None,
        max_level: None,
        suspended: None,
        side: AuraSide::Opponent,
        duration: Duration::ThisTurn,
    }];
    // "and Security Digimon" — the opponent's Security Digimon also get -1000 * N for the turn.
    ops.push(Op::ModifySecurityDp {
        player: opp,
        delta,
        duration: Duration::ThisTurn,
    });
    Ok(Outcome::Sequence(ops))
}

/// `[End of Attack][Once Per Turn]`: add the security top to hand to unsuspend this Digimon.
static END_OF_ATTACK_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT9-043",
    name: "ホーリードラモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Magnadramon] — bare-bracket exact name.
        DigivolveReq {
            cost: 1,
            name_exact: Some("ホーリードラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If [Magnadramon] or [X Antibody] is in this Digimon’s digivolution cards, all of your opponent’s Digimon and Security Digimon get -1000 DP for the turn for each card in your security stack.",
                "【進化時】このデジモンの進化元に、「ホーリードラモン」か「X抗体」があるとき、自分のセキュリティ1枚ごとに、このターンの間、相手のデジモンとセキュリティデジモン全てをDP-1000。",
                "【進化時】此數碼寶貝的進化元中，有「聖龍獸」或「X抗體」時，我方安全區每有1張卡片，在這個回合，對方全數數碼寶貝和安全區數碼寶貝的DP值-1000。",
                "【进化时】当此数码宝贝的进化源中存在“圣龙兽”或“X抗体”时，我方每持有1张安防卡牌，本回合中，对方所有数码宝贝和安防数码宝贝的DP-1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] You may add the top card of your security stack to your hand to unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]自分のセキュリティを上から1枚手札に加えることで、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］從最上面將1張我方安全區的卡片加入手牌，並將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]可将我方安防区最上方的1张卡牌加入手牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_ATTACK_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MAGNA: CardDef = CardDef {
        number: "T-MAGNA",
        name: "ホーリードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red], // off-colour so only the exact-name X-evo line satisfies
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // X-evo from [Magnadramon] (cost 1): the named under-card check passes; with 3 security cards,
    // every opponent Digimon gets -3000 (-1000 * 3) for the turn.
    #[test]
    fn x_evo_debuffs_all_opponents_per_security() {
        let reg = Registry::new(vec![&CARD, &MAGNA, &FOE, &SEC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-MAGNA"], false)); // off-colour Magnadramon → X-evo line
        g.players[0].hand = vec!["BT9-043".into()];
        g.players[0].security = vec!["T-SEC".into(); 3]; // N = 3
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-FOE"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            6000,
            "9000 - 3000 (3 security)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            6000,
            "all opponent Digimon hit"
        );
    }

    // [End of Attack][OPT]: while suspended, add the security top to hand → unsuspend this Digimon.
    // An inert security Option: no [Security] effect, no battle — the check just trashes it,
    // so the attack no longer wins outright (§1-2 would end the game before [End of Attack]).
    static SEC_INERT_TSEC043: CardDef = CardDef {
        number: "T-SEC043",
        name: "T-SEC043",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    #[test]
    fn end_of_attack_adds_security_to_hand_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILL, &SEC_INERT_TSEC043]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        // Magnadramon X on the field (suspended after attacking the player) with a security top.
        g.players[0].battle.push(inst(1, &["BT9-043"], false));
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].security = vec!["T-SEC043".into()]; // keep the game undecided
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // add security top → unsuspend
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "[End of Attack] offered the unsuspend gate");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "security top added to hand"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Magnadramon X unsuspended"
        );
    }

    // §15-7-5 (ruling 99): the security-add cost is payable, so the gate is offered even when this
    // Digimon is already unsuspended. Opting in really moves the security top to hand, the unsuspend
    // half changes nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_security_gate_is_offered_while_already_unsuspended() {
        // An inherited [When Attacking] that unsuspends the carrier — so by [End of Attack] the
        // attacker is unsuspended again.
        static UNSUSPENDER: CardDef = CardDef {
            number: "T-UNSU",
            name: "Unsuspendmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            effects: &[Effect::new(
                When::WhenAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Inherited,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let Some(me) = ctx.self_iid.clone() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Unsuspend { iid: me },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SEC, &FILL, &SEC_INERT_TSEC043, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-UNSU", "BT9-043"], false));
        g.players[0].security = vec!["T-SEC".into()];
        g.players[1].security = vec!["T-SEC043".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&UNSUSPEND_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&UNSUSPEND_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEC"),
            "the cost really was paid — the security top is in hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
