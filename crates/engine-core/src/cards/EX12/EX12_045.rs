//! EX12-045 Sanzomon（サンゾモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Monk]/[Shambala]/[SW].
//! Digivolve (standard): Yellow Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Shambala] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] You may add your top security card to the hand. Then, if you
//!     have 2 or fewer security cards, ＜Recovery +1＞.
//!   [Your Turn] [Once Per Turn] When your security stack is removed from, you may play 1 card
//!     with [Gokuumon] in its text or the [SW] trait from your hand with the cost reduced by 2.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! [Security] (none)
//! Q6809 defines text references; Q6811 preserves play without its discount under Solarmon;
//! Q6812 allows activation but prevents the effect play under Pomumon.
//! The Japanese card text authorizes only play. Q6810 discusses combined discounts and is
//! not a direct ruling granting Option use (evidence A−).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_045::ADD_GATE;
use crate::decision::prompt::catalog::ex12_045::INH_DEBUFF;
use crate::decision::prompt::catalog::ex12_045::PLAY_GATE;
use crate::decision::prompt::catalog::ex12_045::PLAY_PICK;

/// box2's candidate: ANY card with [Gokuumon] in its text or the [SW] trait.
fn gokuumon_text_or_sw(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_045::TEXT_GOKUUMON.matches(&d)
        || crate::card_query::catalog::ex12_045::TRAIT_EXACT_1.matches(&d)
}

/// box1 `[On Play]`/`[When Digivolving]`: may add the TOP security card to hand; then, if the
/// security count (read AFTER the add) is ≤2, ＜Recovery +1＞.
fn add_top_security_then_recover(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let len = ctx.game.security_len(p);
    let recover = move |ctx: &Ctx| -> RunResult {
        Ok(if ctx.game.security_len(p) <= 2 {
            Outcome::Sequence(vec![Op::ToSecurityFromDeck { player: p, n: 1 }])
        } else {
            Outcome::Nothing
        })
    };
    // The optional add — skipped entirely with an empty stack (nothing to take).
    if len > 0 && ctx.pick_yesno_prompt(&ADD_GATE)? {
        return Ok(Outcome::then_sequence(
            vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Security,
                indices: vec![len - 1], // top = Vec tail (the EX12-072 bottom-index mirror)
            }],
            move |ctx, _| recover(ctx),
        ));
    }
    recover(ctx)
}

/// box2 `[Your Turn][OPT]`: YOUR security stack was removed from → may play 1 matching hand
/// card at cost −2.
fn on_own_security_removed(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "your security stack" — the opponent's doesn't count
    }
    let mut ops = Vec::new();
    gated_play_or_use_discounted(
        ctx,
        &mut ops,
        PlayUsePermission::PlayOnly,
        gokuumon_text_or_sw,
        2,
        &PLAY_GATE,
        &PLAY_PICK,
    )?;
    Ok(Outcome::Sequence(ops))
}

/// inherited `[When Attacking][OPT]`: 1 opponent Digimon gets -4000 DP for the turn (mandatory).
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &INH_DEBUFF)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-045",
    name: "サンゾモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::MONK,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::SW,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["シャンバラ"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターン1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may add your top security card to the hand. Then, if you have 2 or fewer security cards, ＜Recovery +1＞.",
                "【登場時】【進化時】自分のセキュリティを上から1枚手札に加えられる。その後、自分のセキュリティが2枚以下なら、≪リカバリー+1≫。",
                "【登場時】【進化時】可以從我方安全區最上面將1張卡片加入手牌。之後，若我方安全區卡片在2張以下，《復活+1》。",
                "【登场时】【进化时】可以将我方安防区最上方的1张卡牌加入手牌。此后，若我方持有的安防卡牌不多于2张，则《恢复+1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your security stack is removed from, you may play 1 card with [Gokuumon] in its text or the [SW] trait from your hand with the cost reduced by 2.",
                "【自分のターン】[ターン1回]自分のセキュリティが減ったとき、自分の手札から、「ゴクウモン」の記述があるか特徴「SW」を持つカード1枚を支払うコスト-2で登場できる。",
                "【我方回合】［每回合1次］我方安全區卡片減少時，從我方手牌中，1張有記載「孫悟空獸」或擁有「SW」特徵的卡片耗費消耗值-2即可登場。",
                "【我方的回合】[每回合1次]当我方的安防卡牌减少时，可以从我方的手牌中，以需支付的费用-2登场1张记述有“悟空兽”或拥有“SW”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_top_security_then_recover(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_top_security_then_recover(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_own_security_removed(ctx),
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // An [SW] Digimon in hand — box2's discounted-play candidate (play cost 4 → −2 = 2).
    static SW4: CardDef = CardDef {
        number: "T-SW445",
        name: "T-SW445",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SW],
        ..CardDef::EMPTY
    };
    static BASE4: CardDef = CardDef {
        number: "T-BASE45",
        name: "T-BASE45",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static VAN: CardDef = CardDef {
        number: "T-VAN45",
        name: "T-VAN45",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL45",
        name: "T-FILL45",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes p1's top security — the negative (opponent-side) trigger.
    static OPP_SEC_TRASH: CardDef = CardDef {
        number: "T-OPPSEC45",
        name: "T-OPPSEC45",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 1, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &SW4, &VAN, &FILL, &OPP_SEC_TRASH, &BASE4])
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 2, "Yellow Lv.4 + the Shambala SDC");
        assert_eq!(CARD.effects.len(), 4);
    }

    // box1's own add removes from YOUR security → box2 chains: the discounted play resolves,
    // and the ≤2 gate (counted AFTER the add: 3 → 2) recovers back to 3.
    #[test]
    fn on_play_add_chains_box2_and_recovers() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-045".into(), "T-SW445".into()];
        g.players[0].security = vec![
            SecCard::down("T-VAN45".into()),
            SecCard::down("T-VAN45".into()),
            SecCard::down("T-VAN45".into()),
        ];
        g.players[0].deck = vec!["T-FILL45".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // pays 7 → 13
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // add gate, then play gate
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // T-SW445
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "3 − 1 (add) = 2 ≤ 2 → ＜Recovery +1＞ back to 3"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VAN45"),
            "the top security card reached the hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-SW445")),
            "box2 chained off box1's own removal and played the [SW] card"
        );
        assert_eq!(
            c.memory,
            10 - 7 - 2,
            "play 7, then the −2 discounted play pays 4 − 2 = 2"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card may add the top security card, then recovers at ≤2.
    #[test]
    fn when_digivolving_add_chains_box2_and_recovers() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-BASE45"])); // Yellow Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-045".into(), "T-SW445".into()];
        g.players[0].security = vec![
            SecCard::down("T-VAN45".into()),
            SecCard::down("T-VAN45".into()),
            SecCard::down("T-VAN45".into()),
        ];
        g.players[0].deck = vec!["T-FILL45".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // add gate, then play gate
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // T-SW445
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "3 − 1 (add) = 2 ≤ 2 → ＜Recovery +1＞ back to 3"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-VAN45"),
            "the top security card reached the hand"
        );
    }

    // Box coverage: inherited [When Attacking][Once Per Turn] (effect[3]) — attacking
    // debuffs 1 opponent Digimon -4000 DP for the turn.
    #[test]
    fn inherited_debuffs_bystander_digimon_on_attack() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-045", "T-VAN45"])); // buried → inherited box live
        g.players[1].battle.push(inst(10, &["T-BASE45"])); // dp 5000 — survives the -4000 debuff
        g.players[1].security = vec![SecCard::down("T-VAN45".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            5000 - 4000,
            "the inherited box gave -4000 DP for the turn to the untouched bystander"
        );
    }

    // The OPPONENT's security removal does not trigger box2 (the wording names YOUR stack).
    #[test]
    fn opponent_security_removal_does_not_trigger() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-045"]));
        g.players[0].battle.push(inst(2, &["T-OPPSEC45"]));
        g.players[0].hand = vec!["T-SW445".into()];
        g.players[1].security = vec![SecCard::down("T-VAN45".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::Idle,
            "their removal — box2 stays silent"
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty());
        assert_eq!(
            c.players[0].hand,
            vec!["T-SW445".to_string()],
            "nothing was played"
        );
    }

    // Declining the add still runs the "Then" clause: 2 security ≤ 2 → ＜Recovery +1＞.
    #[test]
    fn declined_add_still_recovers_at_two_or_fewer() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-045".into()];
        g.players[0].security = vec![
            SecCard::down("T-VAN45".into()),
            SecCard::down("T-VAN45".into()),
        ];
        g.players[0].deck = vec!["T-FILL45".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // Decline the add: no removal (box2 never fires), but 2 ≤ 2 → recovery.
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 3, "2 + the ＜Recovery +1＞");
        assert!(c.players[0].hand.is_empty(), "nothing was added");
    }

    // With 4 security cards the add leaves 3 → NO recovery; box2 still chains (declined here).
    #[test]
    fn add_from_four_does_not_recover() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-045".into(), "T-SW445".into()];
        g.players[0].security = vec![SecCard::down("T-VAN45".into()); 4];
        g.players[0].deck = vec!["T-FILL45".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut gates = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 4 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gates += 1;
                    // Take the add (gate 1), decline box2's chained play (gate 2).
                    e.answer_choice(Answer::Bool(gates == 1))
                }
                DecisionKind::ChooseCards { .. } => {
                    gates += 1;
                    e.answer_choice(Answer::Bool(false))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(gates, 2, "the add gate, then box2's chained play gate");
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "4 − 1 (add) = 3 > 2 → no ＜Recovery＞"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-VAN45"));
    }
    #[test]
    fn only_playable_sw_cards_are_offered_and_the_selected_card_pays_minus_two() {
        let reg = Registry::new(crate::cards::all_cards());
        for playable in [false, true] {
            let mut g = game();
            g.players[0].hand = vec!["EX12-045".into(), "EX12-071".into()];
            if playable {
                g.players[0].hand.push("EX12-039".into());
            }
            g.players[0].security = vec![SecCard::down("ST1-02".into()); 4];
            g.players[0].deck = vec!["ST1-02".into(); 4];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            let mut state = e.answer_choice(Answer::Bool(true));
            if playable {
                assert_eq!(state, StepResult::AwaitDecision);

                let DecisionKind::ChooseCards { options, .. } =
                    e.decision().unwrap().kind.selection_kind()
                else {
                    panic!("card pick");
                };
                assert_eq!(options, &["EX12-039"]);
                state = e.answer_choice(Answer::Indices(vec![0]));
            }
            assert_eq!(state, StepResult::Idle);
            assert!(
                e.committed().players[0]
                    .hand
                    .iter()
                    .any(|c| c == "EX12-071")
            );
            assert!(
                !e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == "EX12-071")
            );
            assert_eq!(e.committed().memory, if playable { 2 } else { 3 });
            assert_eq!(
                e.committed().players[0].battle.len(),
                if playable { 2 } else { 1 }
            );
        }
    }
}
