//! EX11-063 Winr（サイキヨ） — Tamer / Green·Black / play cost 5 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [On Play] Add your top face-down security card to the hand. Then, you may place 1 [Royal Base]
//!     trait Digimon card from your hand face up as the bottom security card.
//!   [End of Your Turn] By suspending this Tamer, 1 of your [Royal Base] trait Digimon gains
//!     ＜Collision＞ and ＜Piercing＞ for the turn, and attacks.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q5922, Q5923, Q5924, Q5925, Q5926, Q5927, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_063::ATTACK_GATE;
use crate::decision::prompt::catalog::ex11_063::ATTACK_PICK;
use crate::decision::prompt::catalog::ex11_063::PLACE_PICK;

/// "[Royal Base] trait" — exact trait match.
fn has_royal_base(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex11_063::TRAIT_EXACT_1.matches(&d)
}

/// "1 [Royal Base] trait Digimon card" — the security-placement candidate (a hand card).
fn rb_digimon_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && has_royal_base(&d)
}

/// "your [Royal Base] trait Digimon" — the [End of Your Turn] attacker recipient (a field Digimon).
fn rb_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && has_royal_base(d)
}

/// The topmost FACE-DOWN security card's index (`security` is stored bottom→top, tail = top).
fn top_facedown_security_index(ctx: &Ctx, player: Pid) -> Option<usize> {
    ctx.game.top_face_down_security(player)
}

/// effect[0] `[Start of Your Turn]`: if you have 2 or less memory, set it to 3.
fn start_of_turn_set_three(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// The "Then" half: place a [Royal Base] hand Digimon face up as the bottom security card, off the
/// hand the add produced (§15-1-6).
fn place_rb_from_hand(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(rb_digimon_card))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // "you may place 1 …" — labeled yes/no gate, skipped when no candidate.
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(index, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: p,
            index,
            bottom: true,
            face_up: true,
        },
    ]))
}

/// effect[1] `[On Play]`: add the top face-down security card to hand, then optionally place a [Royal
/// Base] hand Digimon face up as the bottom security card.
fn on_play_add_security_then_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "Add your top face-down security card to the hand." — unconditional; no face-down = no add,
    // and the "Then" place runs straight off the current hand (Q5922).
    let Some(idx) = top_facedown_security_index(ctx, p) else {
        return place_rb_from_hand(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![idx],
        }],
        |ctx, _applied| place_rb_from_hand(ctx),
    ))
}

/// "1 of your [Royal Base] Digimon" — the grant/attack pool.
fn attack_candidates(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| rb_field_digimon(&d))
        })
        .collect()
}

/// effect[2] `[End of Your Turn]`: by suspending this Tamer, 1 of your [Royal Base] Digimon gains
/// ＜Collision＞ + ＜Piercing＞ for the turn and attacks.
const END_OF_TURN_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [End of YOUR Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer" (optional; fail-closed when suspended / restricted).
        // §15-7-5: whether a [Royal Base] Digimon is there to attack is read after the cost is paid.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let cands = attack_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &ATTACK_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Collision,
                    duration: Duration::ThisTurn,
                },
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Piercing,
                    duration: Duration::ThisTurn,
                },
                // Q5927: "and attacks" is MANDATORY (must attack if possible).
                Op::ForceAttack {
                    attacker: target,
                    end_of_turn: true,
                    suspend: true,
                    digimon_only: false,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-063",
    name: "サイキヨ",
    card_type: CardType::Tamer,
    colors: &[Color::Green, Color::Black],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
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
                "【我方回合開始時】記憶體在2以下時，會變成3。",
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
                "[On Play] Add your top face-down security card to the hand. Then, you may place 1 [Royal Base] trait Digimon card from your hand face up as the bottom security card.",
                "【登場時】自分の裏向きのセキュリティを上から1枚手札に加える。その後、自分の手札から、特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置ける。",
                "【登場時】從我方安全區最上面將1張背面朝上的卡片加入手牌。之後，從我方手牌中，可將1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面。",
                "【登场时】将我方安防区最上方1张正面朝下的卡牌加入手牌。此后，可以从我方的手牌中，将1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, 1 of your [Royal Base] trait Digimon gains ＜Collision＞ and ＜Piercing＞ for the turn, and attacks.",
                "【自分のターン終了時】このテイマーをレストさせることで、ターン終了まで、特徴に「ローヤルベース」を持つ自分のデジモン1体は≪衝突≫と≪貫通≫を得て、そのデジモンでアタックする。",
                "【我方回合結束時】使此馴獸師休息，在回合結束前，我方1隻擁有「皇家基地」特徵的數碼寶貝獲得《衝突》和《貫通》、並使用該數碼寶貝進行攻擊。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，直到回合结束为止，我方1只拥有“皇家基地”特征的数码宝贝获得《冲突》和《贯通》效果，并用该数码宝贝进行攻击。",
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
                run: |ctx| start_of_turn_set_three(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_add_security_then_place(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_ATTACK_STAGES,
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

    static RB_DIGI: CardDef = CardDef {
        number: "T-RB",
        name: "RoyalBasemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0] [Start of Your Turn]: 2 memory ≤ 2 → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-063"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // effect[1] [On Play]: add the top face-down security to hand, then place a [Royal Base] hand
    // Digimon face up as the bottom security card.
    #[test]
    fn on_play_adds_security_then_places_rb_faceup_bottom() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // enough to hard-play Winr (cost 5)
        g.next_iid = 40;
        g.players[0].hand = vec!["EX11-063".into(), "T-RB".into()];
        g.players[0].security = vec![SecCard::down("T-SEC".into())];
        g.players[0].deck = vec!["T-SEC".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-SEC"),
            "the top face-down security was added to hand"
        );
        let bottom = c.players[0].security.first().expect("a security card");
        assert_eq!(
            bottom.card, "T-RB",
            "the [Royal Base] hand card is now the BOTTOM security card"
        );
        assert!(bottom.faceup, "placed FACE UP (Q5923)");
    }

    // effect[2] [End of Your Turn]: suspend Winr → a [Royal Base] Digimon gains ＜Collision＞ +
    // ＜Piercing＞ and attacks.
    #[test]
    fn end_of_turn_grants_keywords_and_attacks() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-063"], false)); // Winr (unsuspended)
        g.players[0].battle.push(inst(2, &["T-RB"], false)); // a [Royal Base] attacker
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // reach end of turn
        let mut guard = 0;
        let mut granted = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => {
                    granted = true;
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            granted,
            "the [Royal Base] Digimon was chosen for the keywords + attack"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Winr suspended as the cost"
        );
    }

    // §15-7-5 (裁決 99): the [Royal Base] Digimon to buff and send in is the BENEFIT, so having none
    // does not close the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_no_royal_base_digimon() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-063"], false)); // Winr (unsuspended)
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false)); // NOT [Royal Base]
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&ATTACK_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ATTACK_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Winr suspended — the cost really was paid"
        );
        assert!(
            c.players[1].security.len() == 1,
            "nobody attacked: the plain Digimon was never a candidate"
        );
    }

    // [Security]: a checked Winr is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["EX11-063".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-063")),
            "the Tamer played from security for free"
        );
    }

    // §15-1-6 / §3-1-2-2-1 (A−): the place list is read off the hand the add PRODUCED. A
    // qualifying card sitting face down in security is not a candidate before it moves.
    #[test]
    fn the_place_list_never_reads_the_face_down_security_card() {
        let reg = Registry::new(vec![&CARD, &RB_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec![];
        g.players[0].security = vec![SecCard::down("T-RB".into())];
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-063".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            on_play_add_security_then_place(&ctx).expect("no pause")
        else {
            panic!("expected the two-step add-then-place shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::MoveToHand {
                player: 0,
                zone: CardZone::Security,
                ..
            }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "on the pre-move board the hand is empty — the face-down security card is no candidate"
        );
    }
}
