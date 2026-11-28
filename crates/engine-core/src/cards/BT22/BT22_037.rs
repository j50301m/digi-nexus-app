//! BT22-037 Chirinmon（チィリンモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Holy Beast][CS].
//! Digivolve: Yellow Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[CS] trait:
//!   Cost 3.
//! [Effect]
//!   When effects trash this card from the security stack, 1 of your opponent's Digimon gets -8000 DP
//!     for the turn.
//!   [When Digivolving] By trashing your top security card, this Digimon may digivolve into a Digimon
//!     card with [Kentaurosmon] or [Mitamamon] in its name or the [CS] trait in the hand with the
//!     digivolution cost reduced by 2.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the
//!   turn.
//! [Security] (none)
//!
//! - inherited `[When Attacking][OPT]`: 1 opponent Digimon -4000 DP for the turn.
//!
//! References: §13, §15-7-5.

use crate::card_query::catalog::bt22_037 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_037::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt22_037::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt22_037::INHERITED_PICK;
use crate::decision::prompt::catalog::bt22_037::SECURITY_PICK;

/// A hand digivolve target: a Digimon with [Kentaurosmon]/[Mitamamon] in name OR the [CS] trait.
fn digivolve_target(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_1.matches(&d)
            || query::NAME_CONTAINS_2.matches(&d)
            || crate::card_query::catalog::bt22_037::TRAIT_EXACT_1.matches(&d))
}

/// N9c head box: on the EFFECT-trash carrier, 1 opponent Digimon -8000 DP for the turn.
fn security_box(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECURITY_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -8000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `(hand index, card)` for every hand [Kentaurosmon]/[Mitamamon]/[CS] Digimon card `me` may
/// digivolve into — the engine's own enumeration on the axes the op below declares.
fn digivolve_targets(ctx: &Ctx, me: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt22_037::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &digivolve_target,
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// `[When Digivolving]`: by trashing your top security card, digivolve into a hand
/// [Kentaurosmon]/[Mitamamon]/[CS] card whose line accepts Chirinmon, for its cost reduced by 2.
const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        let p = ctx.controller;

        if ctx.game.security_len(p) == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&DIGIVOLVE_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-7-2 / §15-8-3-7: the hand slots and their lines are read, and chosen, on the
            // post-cost board — the trashed security card's own effect can move hand cards.
            let cands = digivolve_targets(ctx, me.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(&(hand_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_TARGET)?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me,
                hand_index,
                payment: Payment::PrintedCost { discount: 2 },
                requirements: crate::effect_evolution::catalog::bt22_037::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }]))
        }),
    }),
};

/// inherited `[When Attacking][OPT]`: 1 opponent Digimon -4000 DP for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INHERITED_PICK)? {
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
    number: "BT22-037",
    name: "チィリンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::CS],
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing your top security card, this Digimon may digivolve into a Digimon card with [Kentaurosmon] or [Mitamamon] in its name or the [CS] trait in the hand with the digivolution cost reduced by 2.",
                "【進化時】自分のセキュリティを上から1枚破棄することで、このデジモンを手札の名称に「スレイプモン」/「ミタマモン」を含むか特徴に「CS」を持つデジモンカードに支払う進化コスト-2で進化できる。",
                "【進化時】從我方安全區最上面廢除1張卡片，此數碼寶貝可以耗費進化消耗值-2進化成手牌中名稱包含「八腳馬獸」/「御魂獸」或擁有「CS」特徵的數碼寶貝卡。",
                "【进化时】可丢弃我方安防区最上方的1张卡牌，并可以将此数码宝贝以需支付的进化费用-2进化成手牌中的名称中包含“斯雷普兽”/“御魂兽”或拥有“CS”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from the security stack, 1 of your opponent's Digimon gets -8000 DP for the turn.",
                "このカードがセキュリティから効果で破棄されたとき、ターン終了まで、相手のデジモン1体をDP-8000。",
                "這張卡片因效果而從安全區中被廢除時，在回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "当此卡牌因效果从安防区中被丢弃时，直到回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_box(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static KENTAUROS: CardDef = CardDef {
        number: "T-KENT",
        name: "スレイプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::CS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// Same [CS] trait, but its only line wants a BLUE Lv.5 — this yellow Lv.5 never meets it.
    static KENTAUROS_BLUE_LINE: CardDef = CardDef {
        number: "T-KENTB",
        name: "スレイプモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::CS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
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

    /// Runs to idle, recording every card list the run offered.
    fn run_to_idle(e: &mut Engine<'_>, mut r: StepResult) -> Vec<Vec<CardId>> {
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        offered
    }

    // [When Digivolving]: digivolve into Kentaurosmon (Lv.6, cost 4) reduced by 2 = 2, by trashing top
    // security.
    #[test]
    fn when_digivolving_into_hand_reduced_cost() {
        let reg = Registry::new(vec![&CARD, &SRC4, &KENTAUROS, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        // A Lv.4 [CS] source in play → digivolve into Chirinmon this turn.
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT22-037".into(), "T-KENT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4]; // §8-1-3 draws
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        // First digivolve Chirinmon onto the Lv.4 source (fires [When Digivolving]).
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
            if labels.len() == 2 && labels[0].en.contains("Yellow") && labels[1].en.contains("CS"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-KENT")),
            "Chirinmon digivolved into Kentaurosmon from hand"
        );
        assert!(
            c.players[0].security.is_empty(),
            "top security trashed as the cost"
        );
    }

    // A cost reduction is not a requirement waiver — a blue Lv.5 line refuses this yellow Lv.5
    // source, so beside a [Kentaurosmon] that does accept it only the usable one is offered.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &SRC4, &KENTAUROS, &KENTAUROS_BLUE_LINE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT22-037".into(), "T-KENTB".into(), "T-KENT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(0)); // Chirinmon's own yellow Lv.4 line, cost 3
        let offered = run_to_idle(&mut e, r);
        assert_eq!(
            offered,
            vec![vec!["T-KENT".to_string()]],
            "the blue-line [Kentaurosmon] is not a candidate"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Chirinmon");
        assert_eq!(me.stack_top().map(String::as_str), Some("T-KENT"));
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-KENTB"),
            "the blue-line copy stayed in hand"
        );
    }

    // With ONLY the blue-line copy in hand there is nothing to offer, and the §15-7-5 security
    // cost is still paid.
    #[test]
    fn a_card_the_source_cannot_reach_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &SRC4, &KENTAUROS_BLUE_LINE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT22-037".into(), "T-KENTB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(0)); // Chirinmon's own yellow Lv.4 line, cost 3
        let memory_after_digivolve = 8 - 3;
        let offered = run_to_idle(&mut e, r);
        assert!(
            offered.is_empty(),
            "no line accepts the source → nothing offered"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Chirinmon");
        assert_eq!(
            me.stack(),
            ["T-SRC4", "BT22-037"],
            "the stack is untouched by the effect"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-KENTB"),
            "the card stayed in hand"
        );
        assert_eq!(
            c.memory, memory_after_digivolve,
            "the effect's digivolution paid nothing"
        );
        assert!(c.players[0].security.is_empty(), "the cost was still paid");
    }

    // §15-7-5: with no hand card whose line accepts Chirinmon, the security trash is still offered
    // and still paid — a player may want the security card in the trash for its own sake.
    #[test]
    fn the_security_gate_is_offered_with_no_hand_target() {
        let reg = Registry::new(vec![&CARD, &SRC4, &KENTAUROS, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        // Only Chirinmon itself in hand: nothing left to digivolve into once it is played.
        g.players[0].hand = vec!["BT22-037".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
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
            if labels.len() == 2 && labels[0].en.contains("Yellow") && labels[1].en.contains("CS"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DIGIVOLVE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DIGIVOLVE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate was offered with no hand target");
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the cost was really paid — the top security card is gone"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // Inherited [When Attacking][Once Per Turn] (effect index 2): attacking gives 1 opponent
    // Digimon -4000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_opponent() {
        static FOE: CardDef = CardDef {
            number: "T-FOE",
            name: "Foemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT22-037", "T-FILL"])); // buried under a top card
        g.players[1].battle.push(inst(20, &["T-FOE"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 20), 8000, "12000 - 4000");
    }

    // N9c: an EFFECT trash of Chirinmon from security → 1 opponent Digimon gets -8000 DP.
    #[test]
    fn effect_trash_from_security_debuffs() {
        static OPP_TRASH: CardDef = CardDef {
            number: "T-OPPTRASH",
            name: "Opptrashmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP_TRASH, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 40;
        g.players[1].battle.push(inst(20, &["T-OPPTRASH"]));
        g.players[0].security = vec![SecCard::down("BT22-037".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            12000 - 8000,
            "-8000 for the turn"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &SRC4, &KENTAUROS, &FILL]);
            let mut g = crate::cards::common::choice_obligation_game(8, 40);
            g.players[0].battle.push(inst(1, &["T-SRC4"]));
            g.players[0].hand = vec!["BT22-037".into(), "T-KENT".into()];
            g.players[0].deck = vec!["T-FILL".into(); 4];
            g.players[0].security = vec![SecCard::down("T-FILL".into())];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                },
            );
            let pending = crate::cards::common::choice_obligation_until(
                &mut e,
                first,
                DIGIVOLVE_TARGET.text(),
            );
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].security.is_empty());
            assert!(c.players[seat].trash.iter().any(|v| v == "T-FILL"));
            assert_eq!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("Chirinmon")
                    .stack_top()
                    .map(String::as_str),
                Some("BT22-037")
            );
            assert!(c.players[seat].hand.iter().any(|v| v == "T-KENT"));
        }
    }
}
