//! EX9-071 Protein（プロテイン） — Blue Option, play cost 2, [DM].
//! [Effect]
//!   While you have a [DM] trait Digimon or Tamer on the field, you can ignore this card's color
//!   requirements.
//!   [Main] ＜Draw 1＞. Then, place this card in the battle area.
//!   [Main] ＜Delay＞
//!   ・By trashing 1 of your [DM] trait Digimon's bottom 2 face-down digivolution cards, it
//!     unsuspends.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Gain 1 memory. Then, place this card in the battle area.
//! Q&A: Q4833, Q4834.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_071::DELAY_GATE;

use crate::decision::prompt::catalog::ex9_071::UNSUSPEND_HOST;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::ex9_071::TRAIT_EXACT_1.matches(card)
}

/// effect[0] `[Main]` (`ActiveAt::Hand`): ＜Draw 1＞, then place this Option in the battle area.
fn draw_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// effect[2] `[Security]`: gain 1 memory, then place this Option in the battle area.
fn security_gain_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// effect[1] `[Main] ＜Delay＞`: trash this Option, then trash a chosen [DM] Digimon's bottom
/// face-down digivolution card as a cost, then that Digimon unsuspends.
/// The [DM] hosts that can pay: Q4833 — the condition trashes exactly the printed cards, so a
/// host with fewer than 2 face-down digivolution cards can never pay it.
fn payable_hosts(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::ex9_071::TRAIT_EXACT_1),
    )
    .into_iter()
    .filter(|iid| facedown_digivolution_count(ctx.game, iid) >= 2)
    .collect()
}

/// §15-8-4-4-1: an activation-type box may only be declared while its cost can be performed.
fn can_pay_the_two_card_cost(ctx: &Ctx) -> bool {
    !payable_hosts(ctx).is_empty()
}

static DELAY_TRASH_FACEDOWN_THEN_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| can_pay_the_two_card_cost(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Required,
            payment: CostPlan::One(CostPart::TrashBottomFacedown {
                host: CostPlacementHost::Field {
                    candidates: payable_hosts,
                    prompt: &UNSUSPEND_HOST,
                    auto_single: false,
                },
                count: 2,
            }),
            benefit: &EffectStage::Process(|_ctx, input| {
                let Some(host) = input.paid().and_then(|p| p.field_target(0)) else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: host }]))
            }),
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-071",
    name: "プロテイン",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::DM],
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Gain 1 memory. Then, place this card in the battle area.",
                "【セキュリティ】メモリー+1。その後、このカードをバトルエリアに置く。",
                "【安全區】記憶體+1。之後，將這張卡片放置在戰鬥區。",
                "【安防】内存值+1。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Draw 1＞. Then, place this card in the battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・By trashing 1 of your [DM] trait Digimon's bottom 2 face-down digivolution cards, it unsuspends.",
                "【メイン】≪ディレイ≫・特徴に「DM」を持つ自分のデジモン1体の裏向きの進化元を下から2枚破棄することで、そのデジモンをアクティブにする。",
                "【主要】《延遲》・從下面廢除我方1隻擁有「DM」特徵的數碼寶貝的背面朝上進化元卡2張，並將該數碼寶貝置為活動狀態。",
                "【主要】《延迟》\n·可丢弃我方1只拥有“DM”特征的数码宝贝最下方的2张正面朝下的进化源，并将该数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| draw_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_pay_the_two_card_cost)),
                stages: &DELAY_TRASH_FACEDOWN_THEN_UNSUSPEND_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_gain_then_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DM4: CardDef = CardDef {
        number: "T-DM4",
        name: "Dm4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static DM_TAMER_RED: CardDef = CardDef {
        number: "T-DMTR",
        name: "DmTamerRed",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DM4, &DM_TAMER_RED, &UNDER, &FILLER])
    }

    // [Security] (effect index 2): the checked Option resolves its security body.
    #[test]
    fn security_body_resolves() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, &["T-DM4"]));
        g.players[1].deck = vec!["T-DM4".into(); 3];
        g.players[0].security = vec![SecCard::down("EX9-071".into())];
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
        assert_eq!(c.memory, -4, "the [Security] body gained 1 memory");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-071")),
            "Protein was placed in the battle area by its [Security] body"
        );
    }

    // [Main]: ＜Draw 1＞ + place in battle; the waiver is on via a red [DM] Tamer (the blue Option is
    // usable with only a red [DM] Tamer present). The ＜Delay＞ is §16-17-locked this turn.
    #[test]
    fn main_draws_and_places_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-DMTR"])); // a red [DM] Tamer → waiver on
        g.players[0].hand = vec!["EX9-071".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 3, "use cost 2 paid");
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞");
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-071"))
            .expect("the Option in the battle area");
        assert_eq!(opt.entered_turn, 1);
        assert!(
            !legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: opt.iid })
        );
    }

    // ＜Delay＞: trash the Option, trash the [DM] host's bottom face-down digivolution card, unsuspend
    // that host. REVERT-PROOF on the unsuspend and the face-down removal.
    #[test]
    fn delay_trashes_facedown_and_unsuspends_the_host() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-071"]).with_effect_placement()); // placed a prior turn (lock clear)
        let mut host = inst(2, &["T-DM4"]);
        host.suspended = true;
        host.set_facedown_digivolution(vec!["T-UND".into(), "T-UND".into()]); // 2 face-down cards
        g.players[0].battle.push(host);
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host survives");
        assert!(!host.suspended, "the host unsuspended");
        assert_eq!(
            host.facedown_digivolution().len(),
            0,
            "ja 「下から2枚破棄することで」 — BOTH bottom face-down cards are the cost"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-UND"),
            "the trashed face-down went to trash"
        );
    }

    // §15-7-2: both trashes and the ＜Delay＞ trash ride the gate; the unsuspend is what they buy.
    #[test]
    fn both_facedown_trashes_ride_the_gate_and_only_the_unsuspend_is_bought() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-071"]).with_effect_placement());
        let mut host = inst(2, &["T-DM4"]);
        host.suspended = true;
        host.set_facedown_digivolution(vec!["T-UND".into(), "T-UND".into()]);
        g.players[0].battle.push(host);
        // the §15-7-4 gate, then the host pick
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![2]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-071".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        // §16-17-1: the ＜Delay＞'s own trash is the outer cost; the printed two-card trash is a
        // second cost opened once the Option really left.
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, then, .. }) =
            CARD.effects[1].test_run(&ctx).expect("no pause")
        else {
            panic!("the ＜Delay＞ box pays before it unsuspends");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::TrashOptionInBattle { iid: 1 }]
            ),
            "the ＜Delay＞ trash stands alone as the outer cost: {cost:?}"
        );
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, then, .. }) =
            then(
                &ctx,
                &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
            )
            .expect("no pause")
        else {
            panic!("the printed trash is its own cost");
        };
        assert_eq!(
            cost.iter()
                .filter(|o| matches!(o, crate::OpData::TrashBottomFacedownDigivolution { iid: 2 }))
                .count(),
            2,
            "both printed cards are inside the inner gate: {cost:?}"
        );
        assert!(
            !cost
                .iter()
                .any(|o| matches!(o, crate::OpData::Unsuspend { .. })),
            "the unsuspend is the benefit, never a cost: {cost:?}"
        );
        assert!(matches!(
            then(&ctx, &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took, crate::OpReportData::Took])).expect("no pause"),
            crate::OutcomeData::Sequence(ops) if matches!(ops.as_slice(), [crate::OpData::Unsuspend { iid: 2 }])
        ));
    }

    // §15-8-4-4-1: a host with only ONE face-down digivolution card cannot pay the two-card cost,
    // so the board never offers the activation — and one more card makes it offerable again.
    #[test]
    fn delay_not_declarable_with_only_one_facedown_card() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-071"]).with_effect_placement());
        let mut host = inst(2, &["T-DM4"]);
        host.suspended = true;
        host.set_facedown_digivolution(vec!["T-UND".into()]);
        g.players[0].battle.push(host);
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "one card cannot pay a two-card cost"
        );
        let host = g.players[0]
            .battle
            .iter_mut()
            .find(|i| i.iid == 2)
            .expect("host");
        host.push_facedown_bottom("T-UND".into());
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "two cards can"
        );
    }

    // Q4833: a [DM] host with NO face-down digivolution card → the "by trashing" cost is unpayable →
    // the ＜Delay＞ isn't offered (no host candidate).
    #[test]
    fn delay_not_declarable_without_a_facedown_card() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-071"]).with_effect_placement());
        let mut host = inst(2, &["T-DM4"]);
        host.suspended = true; // suspended but NO face-down digivolution cards
        g.players[0].battle.push(host);
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "nothing to trash → the activation is not offered (§15-8-4-4-1)"
        );
    }

    // §15-7-4: declining the gate leaves the Option, the face-down cards and the host untouched.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX9-071"]).with_effect_placement());
        let mut host = inst(2, &["T-DM4"]);
        host.suspended = true;
        host.set_facedown_digivolution(vec!["T-UND".into(), "T-UND".into()]);
        g.players[0].battle.push(host);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host present");
        assert!(host.suspended, "the host stayed suspended");
        assert_eq!(
            host.facedown_digivolution().len(),
            2,
            "no face-down digivolution card was trashed"
        );
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
