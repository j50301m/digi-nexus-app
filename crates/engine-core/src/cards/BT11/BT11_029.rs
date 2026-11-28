//! BT11-029 AeroVeedramon（エアロブイドラモン） — Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Holy Dragon], Vaccine.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [Main][Once Per Turn] By suspending this Digimon, reveal the top 3 cards of your deck. Add
//!           all blue Tamer cards among them to your hand. Place the rest at the bottom of your deck in
//!           any order.
//! Inherited: [When Attacking][Once Per Turn] Activate 1 of your [Rina Shinomiya]'s [On Play] effects.
//! Security: (none)
//!
//! References: §15-7.

use crate::card_query::catalog::bt11_029 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_029::MAIN_GATE;
use crate::decision::prompt::catalog::bt11_029::RINA_PICK;

const MAIN_REVEAL_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: the "by suspending this Digimon" cost is unpayable if already suspended or
        // suspend-restricted → the whole [Main] does nothing.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-4: "by suspending this Digimon" is optional — the gate is the run's first question.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::reveal(
                ctx.controller,
                3,
                RevealRemainder::DeckBottom,
                |ctx, batch| {
                    let offsets = revealed_offsets_where(&ctx.revealed(&batch.clone()), |d| {
                        d.is_tamer_card() && d.printed_colors().contains(&Color::Blue)
                    });
                    let mut ops = Vec::new();
                    if !offsets.is_empty() {
                        ops.push(Op::AddRevealedToHand {
                            batch: batch.clone(),
                            offsets,
                        });
                    }
                    ops.push(Op::ReturnRevealed {
                        batch,
                        to_top_offsets: Vec::new(),
                    });
                    Ok(Outcome::Sequence(ops))
                },
            ))
        }),
    }),
};

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    // "Activate 1 of your [Rina Shinomiya]'s [On Play] effects" — a chosen field [Rina Shinomiya]
    // Tamer. `Filter::your_digimon` is Digimon-only (excludes Tamers), so scan the controller's
    // battle area directly for a Tamer top named [Rina Shinomiya]. Mandatory "activate 1" (no "may").
    let cands: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_EXACT_1))
        })
        .map(|i| i.iid())
        .collect();
    let Some(target) = cands.first().cloned() else {
        return Ok(Outcome::Nothing);
    };
    let chosen = if cands.len() == 1 {
        target
    } else {
        ctx.pick_from_iids_prompt(cands, 1, 1, &RINA_PICK)?
            .first()
            .cloned()
            .unwrap_or(target)
    };
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        invocation: EffectInvocation {
            as_this_effect: None,

            all_boxes: false,
            under_card: None,
            optional: false,
        },
        target_iid: chosen,
        when: When::OnPlay,
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-029",
    name: "エアロブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main][Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main][Once Per Turn] By suspending this Digimon, reveal the top 3 cards of your deck. Add all blue Tamer cards among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【メイン】[ターンに1回]このデジモンをレストさせることで、自分のデッキの上から3枚オープンする。その中の青のテイマーカード全てを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【主要】［每回合1次］使此數碼寶貝休息，從我方卡組最上面翻開3張卡片。將其中藍色馴獸師卡全數加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【主要】[每回合1次]可将此数码宝贝转换为休息状态，并翻开我方卡组最上方的3张卡牌。将其中的所有蓝色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Activate 1 of your [Rina Shinomiya]'s [On Play] effects.",
                "【アタック時】[ターンに1回]自分の「四ノ宮リナ」1体の【登場時】効果1つを発揮する。",
                "【攻擊時】［每回合1次］發揮我方1隻「四之宮莉娜」1項【登場時】的效果。",
                "【攻击时】[每回合1次]发动我方1张“四之宫莉娜”的1个【登场时】效果。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked source cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_REVEAL_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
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

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Rina Shinomiya]-named Tamer whose [On Play] GAINS 2 memory (the invoke canary).
    static RINA: CardDef = CardDef {
        number: "T-RINA",
        name: "四ノ宮リナ",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Main]: suspend self, reveal 3 (BlueTamer, RedTamer, Fill), add ALL blue Tamers (just BlueTamer),
    // rest to deck bottom.
    #[test]
    fn main_adds_all_blue_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC, &BLUE_TAMER, &RED_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        // stack top (last) = AeroVeedramon so its printed [Main] (ActiveAt::Top) is live; T-SRC is the
        // under (digivolution) card.
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC", "BT11-029"], false));
        // tail = top: reveal BlueTamer(o0), RedTamer(o1), Fill(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-RTMR".into(), "T-BTMR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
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

            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "self suspended (cost)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BTMR".to_string()),
            "blue Tamer added"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RTMR".to_string()),
            "red Tamer NOT added (blue only)"
        );
    }

    // Inherited [When Attacking]: invoke a field [Rina Shinomiya]'s [On Play] (gains 2 memory).
    #[test]
    fn when_attacking_invokes_rina_on_play() {
        let reg = Registry::new(vec![&CARD, &SRC, &RINA, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        // AeroVeedramon as a Lv.6 attacker's under-card so its INHERITED box is live.
        let mut atk = inst(1, &["BT11-029", "T-SRC"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["T-RINA"], false)); // a [Rina Shinomiya] in play
        g.players[1].security = vec!["T-FILL".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            crate::memory_from(c, 0) - mem_before >= 2,
            "Rina's invoked [On Play] gained 2 memory"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &SRC, &BLUE_TAMER, &RED_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["T-SRC", "BT11-029"], false)));
        g.players[0].deck = vec!["T-FILL".into(), "T-RTMR".into(), "T-BTMR".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked AeroVeedramon cannot declare the [Main]: {legal:?}"
        );
    }

    // §15-7-4: declining the gate suspends nothing, reveals nothing and leaves the [Once Per Turn]
    // unspent — the [Main] is still declarable afterwards.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC, &BLUE_TAMER, &RED_TAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-SRC", "BT11-029"], false));
        g.players[0].deck = vec!["T-FILL".into(), "T-RTMR".into(), "T-BTMR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("self")
                .suspended,
            "not suspended — the cost was never paid"
        );
        assert!(c.players[0].hand.is_empty(), "nothing added to hand");
        assert_eq!(c.players[0].deck.len(), 3, "the deck is untouched");
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the [Once Per Turn] is unspent"
        );
    }
}
