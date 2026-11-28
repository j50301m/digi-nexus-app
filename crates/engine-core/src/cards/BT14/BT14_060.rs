//! BT14-060 Hi-Commandramon（ハイコマンドラモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / digivolve Black 2 from Lv.3
//! Traits: Cyborg / D-Brigade / DigiPolice · Form Champion · Attribute Virus
//! [Effect]
//!   [When Attacking] Reveal the top 3 cards of your deck. You may play 1 card with the [D-Brigade] or
//!     [DigiPolice] trait and a play cost of 3 or less among them without paying the cost. Return the
//!     rest to the bottom of the deck.
//!   (Rule) Name: Also treated as [Commandramon].
//! [Inherited]
//!   [All Turns][Once Per Turn] When this Digimon would leave the battle area other than by one of
//!     your effects, by deleting 1 of your other Digimon with the [D-Brigade] trait, prevent it from leaving.
//! [Security] (none)
//!
//! References: Q2428, Q2429, Q2430, Q2431.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_060::LEAVE_GATE;
use crate::decision::prompt::catalog::bt14_060::LEAVE_PICK;
use crate::decision::prompt::catalog::bt14_060::PLAY_PICK;

/// "a card with the [D-Brigade] or [DigiPolice] trait and a play cost of 3 or less" (any card type).
fn d_brigade_or_digipolice_le3(d: &impl CardTraits) -> bool {
    (crate::card_query::catalog::bt14_060::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_060::TRAIT_EXACT_2.matches(&d))
        && d.is_play_cost_at_most(3)
}

/// `[When Attacking]`: reveal top 3, may play 1 matching cost-≤3 card free, rest to deck bottom.
fn when_attacking(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let picked = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(
                    ctx,
                    &reveal,
                    d_brigade_or_digipolice_le3,
                    0,
                    1,
                    &PLAY_PICK,
                ),
            )?;
            let mut ops: Vec<Op> = picked
                .into_iter()
                .map(|offset| Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                })
                .collect();
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// inherited `[All Turns][Once Per Turn]` `When::WouldLeave` (W6): prevent a leave (other than by
/// your effect) by deleting 1 of your OTHER [D-Brigade] Digimon. (Same box as BT14-056.)
static INHERITED_PREVENT_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        if by_player == Some(ctx.controller) {
            return false; // "other than by one of YOUR effects"
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                            crate::card_query::catalog::bt14_060::TRAIT_EXACT_1.matches(&d)
                        })
                    })
                    .collect()
            },
            read: None,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-060",
    name: "ハイコマンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::DIGIPOLICE,
    ],
    also_named: &["コマンドラモン"], // (Rule) Name: Also treated as [Commandramon] (Q2428/29 — exact too)
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Reveal the top 3 cards of your deck. You may play 1 card with the [D-Brigade] or [DigiPolice] trait and a play cost of 3 or less among them without paying the cost. Return the rest to the bottom of the deck.",
                "【アタック時】自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つ登場コスト3以下のカード1枚をコストを支払わずに登場できる。残りはデッキの下に戻す。",
                "【攻擊時】從我方卡組最上面翻開3張卡片。其中1張擁有「D-旅團」/「數對」特徵登場消耗值3以下的卡片不需耗費消耗值即可登場。其餘卡片放回卡組下面。",
                "【攻击时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“D-旅团”/“数码部队”特征且登场费用不高于3的卡牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに１回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon would leave the battle area other than by one of your effects, by deleting 1 of your other Digimon with the [D-Brigade] trait, prevent it from leaving.",
                "【お互いのターン】［ターンに１回］このデジモンが自分の効果以外でバトルエリアを離れるとき、特徴に「D-ブリガード」を持つ他の自分のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅我方1隻其他擁有「D-旅團」特徵的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方另1只拥有“D-旅团”特征的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PREVENT_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLAYABLE: CardDef = CardDef {
        number: "T-PLAY",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn also_named_commandramon() {
        assert!(
            crate::test_name_is(&CARD, "コマンドラモン"),
            "treated as [Commandramon] exactly (Q2429)"
        );
        assert!(crate::test_name_contains(&CARD, "コマンドラモン"));
    }

    // [When Attacking]: reveal 3, play the [D-Brigade] cost-3 Digimon free, rest to deck bottom.
    #[test]
    fn when_attacking_plays_revealed_brigade() {
        let reg = Registry::new(vec![&CARD, &PLAYABLE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-060"])); // the attacker
        // top 3 = PLAYABLE (offset0), FILLER, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-PLAY".into()];
        g.players[1].security = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let before_battle = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the brigade
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.len() > before_battle,
            "the revealed [D-Brigade] Digimon was played for free"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "rest go to deck bottom, not trash"
        );
    }

    // Inherited W6 prevent-leave fires on a NON-own-effect leave (smoke: the box is wired).
    #[test]
    fn inherited_box_is_would_leave() {
        assert!(
            CARD.effects
                .iter()
                .any(|e| matches!(e.when, When::WouldLeave)
                    && matches!(e.active_at, ActiveAt::Inherited))
        );
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST60",
        name: "Hostmon60",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Option that bounces 1 of YOUR Digimon to hand (an effect-driven leave).
    fn bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(t),
            },
        ]))
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC60",
        name: "Bouncer60",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    // W6: the inherited box prevents the host's leave (an opponent bounce) by deleting 1 other
    // [D-Brigade] Digimon.
    #[test]
    fn inherited_prevents_opponent_bounce_by_deleting_d_brigade() {
        let reg = Registry::new(vec![&CARD, &PLAYABLE, &BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's bounce
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 10;
        // p0 host stack [Hi-Commandramon (dv-card), Hostmon (top)] → the inherited box protects it.
        g.players[0].battle = vec![inst(1, &["BT14-060", "T-HOST60"]), inst(2, &["T-PLAY"])];
        g.players[1].hand = vec!["T-BNC60".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // p1 bounces the host
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2])) // sacrifice the [D-Brigade]
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "host didn't leave (W6 paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [D-Brigade] was deleted as the cost"
        );
    }

    // §15-7-2 (Q5599): the only [D-Brigade] sacrifice can't be deleted by effects, so the W6
    // cost goes unpaid — and an unpaid cost buys no prevention. The host is bounced after all.
    #[test]
    fn an_undeletable_d_brigade_lets_the_bounce_through() {
        let reg = Registry::new(vec![&CARD, &PLAYABLE, &BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 10;
        let mut sac = inst(2, &["T-PLAY"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![inst(1, &["BT14-060", "T-HOST60"]), sac];
        g.players[1].hand = vec!["T-BNC60".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [D-Brigade] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the host left"
        );
    }
}
