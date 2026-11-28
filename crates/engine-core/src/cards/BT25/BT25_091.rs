//! BT25-091 Monica Simmons（モニカ・シモンズ） — Tamer / Black / play cost 4 / [TS] / SR.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [On Play] You may return 1 [TS] trait Option card from your trash to the hand. If this
//!     effect didn't return, ＜Draw 1＞.
//!   [Your Turn] When you use [TS] trait Option cards, by suspending this Tamer, 1 of your
//!     opponent's Digimon can't attack until their turn ends.
//! [Security] Play this card without paying the cost.
//! (ja) 【自分のターン開始時】メモリーが2以下なら、3にする。
//!   【登場時】自分のトラッシュから、特徴「TS」を持つオプションカード1枚を手札に戻せる。
//!   この効果で戻らなかったなら、≪1ドロー≫。
//!   【自分のターン】自分が特徴「TS」を持つオプションカードを使用したとき、このテイマーを
//!   レストさせることで、相手のターン終了まで、相手のデジモン1体はアタックできない。
//!   【セキュリティ】このカードをコストを支払わず登場させる。
//!
//! References: Q6404, Q6430, Q6431, Q6432, Q6433, §15-7, §15-7-5, §15-8-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_091::RESTRICT_PICK;
use crate::decision::prompt::catalog::bt25_091::RETURN_PICK;
use crate::decision::prompt::catalog::bt25_091::SUSPEND_GATE;

/// "[TS] trait Option card" — a DUAL card with the trait counts (the Q6404 family reading).
fn ts_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && crate::card_query::catalog::bt25_091::TRAIT_EXACT_1.matches(&d)
}

/// `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[On Play]`: you may return 1 [TS] trait Option card from your trash to the hand; if this
/// effect didn't return (declined OR no candidate), ＜Draw 1＞.
fn on_play_return_or_draw(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ts_option))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
            .first()
            && let Some((trash_idx, _)) = cands.get(pos)
        {
            // "If this effect DIDN'T return" is a question about the op, so it reads the op's
            // own report (Q6431: a return that did not happen still takes the draw).
            return Ok(Outcome::then_sequence(
                vec![Op::MoveToHand {
                    player: p,
                    zone: CardZone::Trash,
                    indices: vec![*trash_idx],
                }],
                move |_ctx, applied| {
                    Ok(if applied.took_effect(0) {
                        Outcome::Nothing
                    } else {
                        Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }])
                    })
                },
            ));
        }
    }
    // Q6430/Q6431: "didn't return" = declined OR impossible — both take the ＜Draw 1＞.
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
}

/// `[Your Turn]`: when you use a [TS] trait Option card, by suspending this Tamer, 1 of your
/// opponent's Digimon can't attack until their turn ends.
const TS_OPTION_USED_RESTRICT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "when YOU use [TS] trait Option cards" — scope the N4 broadcast.
        let Event::OptionUsed { player, card, .. } = &ctx.event else {
            return false;
        };
        if *player != ctx.controller || !ctx.registry.get(card).is_some_and(ts_option) {
            return false;
        }
        // §15-7-2 fail-closed: an unpayable suspend is never offered. §15-7-5 (ruling 99): whether
        // the opponent has a Digimon to restrict is the benefit's own business — the target is
        // picked on the post-cost board and its absence does not withhold the offer.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RESTRICT_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Restrict {
                iid: target,
                restriction: Restriction::Attack,
                // "until their turn ends" — fired on your own turn ⇒ UntilNextTurn.
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-091",
    name: "モニカ・シモンズ",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::TS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わず登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】若記憶體在2以下，增加至3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may return 1 [TS] trait Option card from your trash to the hand. If this effect didn't return, ＜Draw 1＞.",
                "【登場時】自分のトラッシュから、特徴「TS」を持つオプションカード1枚を手札に戻せる。この効果で戻らなかったなら、≪1ドロー≫。",
                "【登場時】從我方廢卡區中，可將1張擁有「TS」特徵的行動卡放回手牌。若以此效果沒有放回手牌，《1抽》。",
                "【登场时】可以从我方的废弃区中，将1张拥有“TS”特征的选项卡牌放回到手牌中。若通过此效果没有放回，则《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you use [TS] trait Option cards, by suspending this Tamer, 1 of your opponent's Digimon can't attack until their turn ends.",
                "【自分のターン】自分が特徴「TS」を持つオプションカードを使用したとき、このテイマーをレストさせることで、相手のターン終了まで、相手のデジモン1体はアタックできない。",
                "【我方回合】使用我方擁有「TS」特徵的行動卡時，使此馴獸師休息，在對方回合結束前，對方1隻數碼寶貝無法攻擊。",
                "【我方的回合】当我方使用拥有“TS”特征的选项卡牌时，可将此驯兽师转换为休息状态，直到对方的回合结束为止，对方的1只数码宝贝无法进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_set_memory(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_return_or_draw(ctx),
            },
        ),
        Effect::staged(
            When::WhenOptionUsed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TS_OPTION_USED_RESTRICT_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A black [TS] Option, use cost 2, no-op [Main] — the return target / use trigger.
    static TS_OPT: CardDef = CardDef {
        number: "T-TSOPT",
        name: "TSoption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::TS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    // A black Option WITHOUT the [TS] trait — the trigger's trait-scope control.
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Plainoption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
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
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &TS_OPT, &PLAIN_OPT, &OPP, &FILL])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // [On Play], accepting: the [TS] Option returns from the trash — and NO draw happens.
    #[test]
    fn on_play_returns_ts_option_without_drawing() {
        let reg = registry();
        let mut g = base();
        g.players[0].trash = vec!["T-POPT".into(), "T-TSOPT".into()];
        g.players[0].hand = vec!["BT25-091".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. }
                    if label.as_ref() == Some(&RETURN_PICK) =>
                {
                    assert_eq!(
                        options,
                        vec!["T-TSOPT".to_string()],
                        "only the [TS] Option is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-TSOPT".to_string()],
            "the Option returned — no draw (the deck stayed at 3)"
        );
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "no ＜Draw 1＞ on the return path"
        );
    }

    // Q6430: declining the return still draws 1.
    // Q6431: "if this effect didn't return" reads the return op's own report — a return that did
    // not happen still takes the ＜Draw 1＞.
    #[test]
    fn the_draw_follows_a_return_that_did_not_happen() {
        let reg = registry();
        let mut g = base();
        g.players[0].trash = vec!["T-TSOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let answers = [Answer::Indices(vec![0])];
        let ctx = || {
            Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("BT25-091".into()),
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 1 },
                When::OnPlay,
                None,
                None,
                None,
                &answers,
                0,
            )
        };
        let returned = ctx();
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_return_or_draw(&returned).expect("no pause")
        else {
            panic!("expected the two-step return-then-maybe-draw shape");
        };
        assert!(
            matches!(
                ops.as_slice(),
                [crate::OpData::MoveToHand {
                    player: 0,
                    zone: CardZone::Trash,
                    ..
                }]
            ),
            "step 1 is the return alone, got {ops:?}"
        );
        assert!(matches!(
            then(
                &returned,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
            )
            .expect("no pause"),
            crate::OutcomeData::Nothing
        ));
        let refused = ctx();
        let crate::OutcomeData::ThenSequence { then, .. } =
            on_play_return_or_draw(&refused).expect("no pause")
        else {
            panic!("expected the two-step shape");
        };
        let outcome = then(
            &refused,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Failed]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Sequence(ref o) if matches!(o.as_slice(), [crate::OpData::Draw { player: 0, n: 1 }])),
            "nothing returned ⇒ ＜Draw 1＞, got {outcome:?}"
        );
    }

    #[test]
    fn on_play_decline_draws_one() {
        let reg = registry();
        let mut g = base();
        g.players[0].trash = vec!["T-TSOPT".into()];
        g.players[0].hand = vec!["BT25-091".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 1, "nothing returned");
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "＜Draw 1＞ fired"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // Q6431: an empty trash (no candidate) skips the gate and draws 1.
    #[test]
    fn on_play_empty_trash_draws_one() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-091".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no gate — nothing to return"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL".to_string()],
            "＜Draw 1＞ fired"
        );
    }

    // [Your Turn] use trigger: using a [TS] Option → suspend Monica → the picked opponent
    // Digimon can't attack (its attack is gone from legal_actions on THEIR next turn) —
    // and the restriction lapses after their turn ends.
    #[test]
    fn ts_use_suspends_and_restricts_attack_until_their_turn_end() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-091"], false));
        g.players[0].hand = vec!["T-TSOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&SUSPEND_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&RESTRICT_PICK) =>
                {
                    assert_eq!(options, vec![9]);
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Monica suspended as the cost"
        );
        // Their turn: the restricted Digimon can't declare an attack.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().turn, 1);
        assert!(
            !legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 9, .. })),
            "can't attack during their turn (UntilNextTurn)"
        );
        // After their turn ends the restriction lapses.
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p1 → p0
        assert_eq!(e.act(Action::Pass), StepResult::Idle); // p0 → p1
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 9, .. })),
            "the restriction lapsed at the end of their turn"
        );
    }

    // §15-7-4/-5 (ruling 99): with NO opponent Digimon to restrict the suspend offer still
    // stands; answering yes really suspends Monica and the restriction finds nobody.
    #[test]
    fn the_suspend_gate_is_offered_without_opponent_digimon() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-091"], false));
        g.players[0].hand = vec!["T-TSOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SUSPEND_GATE)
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
                        == Some(&SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate was offered with nothing to restrict");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Start of Your Turn] (effect index 0): at 2 or less memory the marker is SET to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = registry();
        let mut g = base();
        g.phase = Phase::Unsuspend; // advancing out of Unsuspend fires [Start of Your Turn]
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["BT25-091"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3, "1 ≤ 2 → set to 3");
    }

    // Above 2 the box is inert — the same drive, one field changed.
    #[test]
    fn start_of_turn_leaves_memory_above_two() {
        let reg = registry();
        let mut g = base();
        g.phase = Phase::Unsuspend;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["BT25-091"], false));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 6, "6 > 2 → untouched");
    }

    // [Security] (effect index 3): the checked Tamer plays itself for free — the free play then
    // runs its own [On Play], which draws 1 off the empty trash (Q6431).
    #[test]
    fn security_plays_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        g.players[0].security = vec![SecCard::down("BT25-091".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-091")),
            "Monica entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // Scope: a non-[TS] Option use never fires the trigger.
    #[test]
    fn non_ts_use_fires_nothing() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-091"], false));
        g.players[0].hand = vec!["T-POPT".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle,
            "no gate for a traitless use"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Monica untouched"
        );
    }
}
