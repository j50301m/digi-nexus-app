//! BT25-039 Sirenmon（セイレーンモン） — Digimon / Yellow·Green / Lv.5 / DP 6000 / play 6 / Ultimate / Data /
//!   [Shaman]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.4: Cost 4 | Green Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3.
//! [Effect]
//!   {Security} [End of Your Turn] You may play 1 [Ceresmon] from your hand with the cost reduced
//!     by 7. If this effect played, you may place this card as the played Digimon's bottom
//!     digivolution card.
//!   [All Turns] When any of your other [Shaman] or [Iliad] trait Digimon or Tamers would leave
//!     the battle area other than by your effects, by deleting this Digimon, they don't leave.
//!   [On Deletion] You may place this card face up as the bottom security card.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may
//!     change the attack target to 1 of your suspended Digimon.
//! [Security] (none)
//! (ja) {セキュリティ}【自分のターン終了時】自分の手札から、「ケレスモン」1枚を支払うコスト-7で登場
//!   できる。この効果で登場したなら、このカードを登場したデジモンの進化元の下に置ける。…
//!
//! References: Q6306, Q6307, Q6308, §15-8-3.

use crate::card_query::catalog::bt25_039 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_039::BOTTOM_SEC_GATE;
use crate::decision::prompt::catalog::bt25_039::PLACE_UNDER_GATE;
use crate::decision::prompt::catalog::bt25_039::PLAY_CERESMON_GATE;
use crate::decision::prompt::catalog::bt25_039::PLAY_CERESMON_PICK;
use crate::decision::prompt::catalog::bt25_039::REDIRECT_GATE;
use crate::decision::prompt::catalog::bt25_039::REDIRECT_PICK;
use crate::decision::prompt::catalog::bt25_039::SAVE_GATE;

/// `{Security}[End of Your Turn]`: play a hand [Ceresmon] at cost minus 7; if played, optionally
/// tuck THIS security card under it as its bottom digivolution card.
fn security_eot_play_ceresmon(ctx: &ActivationCtx) -> RunResult {
    let Some(card) = ctx.security_effect_card() else {
        return Ok(Outcome::Nothing);
    };
    let owner = ctx.controller;
    // "[Ceresmon]" (bare bracket) = the exact, alias-aware name (§2-3-1-2); a playable card type.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
                    && query::NAME_EXACT_1.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_CERESMON_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(hand_index) = ctx
            .for_play(
                owner,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_CERESMON_PICK),
            )?
            .first()
            .and_then(|&pos| cands.get(pos).map(|(i, _)| *i))
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::then_sequence(
            vec![Op::PlayCardFromZone {
                player: owner,
                zone: Zone::Hand,
                index: hand_index,
                payment: Payment::PrintedCost { discount: 7 },
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }],
            move |ctx, applied| {
                // The actual play may fail or its nested effect may move this Security card.
                let Some(host) = applied.played().first().cloned() else {
                    return Ok(Outcome::Nothing);
                };
                if ctx.security_effect_card().as_ref() != Some(&card)
                    || !ctx.pick_yesno_prompt(&PLACE_UNDER_GATE)?
                {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::PlaceThisSecurityCardUnder {
                    card: card.clone(),
                    host,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns]` board leave-prevent: another of your [Shaman]/[Iliad] Digimon or Tamers would
/// leave other than by your effects → by deleting this Digimon, it doesn't leave.
static LEAVE_PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                Some(m.iid.clone()) != ctx.self_iid.clone()
                    && m.by_player != Some(ctx.controller)
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon || d.is_tamer)
                            && (d.matches_trait(&query::TRAIT_EXACT_2)
                                || d.matches_trait(&query::TRAIT_EXACT_3))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static LEAVE_PREVENT_STAGES: EffectStage = LEAVE_PREVENT_TARGETS.stage();

/// `[On Deletion]`: optionally place this card (just trashed) FACE UP as the bottom security card.
fn on_deletion_to_bottom_security(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Use the original source; another same-number copy cannot replace it.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&BOTTOM_SEC_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: false,
        face_up: true,
    }]))
}

/// Inherited `[Opponent's Turn][OPT]`: when an opponent's Digimon attacks, optionally change the
/// attack target to 1 of your suspended Digimon.
fn redirect_to_suspended(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { target, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // §11-2-7-2 "change": the current target is never a redirect destination.
    let exclude = match target {
        AttackTarget::Digimon(cur) => Some(cur.clone()),
        AttackTarget::Player => None,
    };
    let cands = ctx.all_digimons(Filter::your_digimon().suspended(true).exclude(exclude));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REDIRECT_GATE, |ctx| {
        let Some(new_target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &REDIRECT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(new_target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-039",
    name: "セイレーンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to 1 of your suspended Digimon.",
                "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象をレスト状態の自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變更為我方1隻休息狀態的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只休息状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may place this card face up as the bottom security card.",
                "【消滅時】このカードをセキュリティの下に表向きで置ける。",
                "【消滅時】可將這張卡片正面朝上放置在安全區下面。",
                "【消灭时】可以将此卡牌正面朝上置于安防区的最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your other [Shaman] or [Iliad] trait Digimon or Tamers would leave the battle area other than by your effects, by deleting this Digimon, they don't leave.",
                "【お互いのターン】特徴「神人型」/「イリアス」を持つ他の自分のデジモン/テイマーが自分の効果以外でバトルエリアを離れるとき、このデジモンを消滅させることで、離れない。",
                "【雙方回合】我方其他擁有「神人型」/「伊利亞斯」特徵的數碼寶貝/馴獸師因我方效果以外的原因離開戰鬥區時，消滅此數碼寶貝，即不會離開。",
                "【双方的回合】当我方其它拥有“神人型”/“伊利亚斯”特征的数码宝贝/驯兽师因我方效果以外的方式将要离开战斗区时，可消灭此数码宝贝，并使其不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Security} [End of Your Turn]",
                "{セキュリティ}【自分のターン終了時】",
                "｛安全區｝【我方回合結束時】",
                "{安防}【我方的回合结束时】",
            )),
            text: PromptText::new(
                "{Security} [End of Your Turn] You may play 1 [Ceresmon] from your hand with the cost reduced by 7. If this effect played, you may place this card as the played Digimon's bottom digivolution card.",
                "{セキュリティ}【自分のターン終了時】自分の手札から、「ケレスモン」1枚を支払うコスト-7で登場できる。この効果で登場したなら、このカードを登場したデジモンの進化元の下に置ける。",
                "｛安全區｝【我方回合結束時】從我方手牌中，1張「刻瑞斯獸」耗費消耗值-7即可登場。若以此效果登場，可將這張卡片放置在登場的數碼寶貝進化元下面。",
                "{安防}【我方的回合结束时】可以从我方的手牌中，以需支付的费用-7登场1张“刻瑞斯兽”。若通过此效果登场，则可以将此卡牌置于登场数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_eot_play_ceresmon(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &LEAVE_PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_to_bottom_security(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| redirect_to_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A stand-in Ceresmon (the real BT25-059 plays for 12; the discount maths mirrors it).
    static CERES: CardDef = CardDef {
        number: "T-CERES",
        name: "ケレスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    static SHAMAN: CardDef = CardDef {
        number: "T-SHAMAN",
        name: "シャーマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SHAMAN],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATK5: CardDef = CardDef {
        number: "T-ATK5",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // [Main]: deletes the Digimon iid 10 by effect (run by either player's Tamer).
    static DELETER: CardDef = CardDef {
        number: "T-DELETER",
        name: "Deletetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended_inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        g
    }

    // Blocked step 1: the §15-1-3 turn flag stops the Ceresmon play, so "if this effect
    // played" is false — the tuck gate is never offered and Sirenmon stays in the security stack.
    // Counting the yes/no windows is the point: the old code read the condition off a forecast iid
    // and asked a second time whether to bury this card under a Digimon that was never there.
    #[test]
    fn a_blocked_play_asks_no_tuck_gate() {
        let reg = Registry::new(vec![&CARD, &CERES, &FILL]);
        let mut g = base_game();
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: this play can't happen
        g.players[0].security = vec![SecCard::up("BT25-039".into())];
        g.players[0].hand = vec!["T-CERES".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut yesno = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                yesno += 1;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            yesno, 1,
            "only the activation gate is asked — no tuck gate for a play that never happened"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-CERES"),
            "the play lock held: Ceresmon stayed in hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "with nothing played, Sirenmon stays in the security stack"
        );
    }

    // {Security}[End of Your Turn]: at the owner's own turn end the face-up Sirenmon plays a
    // hand Ceresmon at cost -7 and tucks ITSELF under it as the bottom digivolution card.
    #[test]
    fn security_eot_plays_ceresmon_and_tucks_itself_under() {
        let reg = Registry::new(vec![&CARD, &CERES, &FILL]);
        let mut g = base_game();
        g.players[0].security = vec![SecCard::up("BT25-039".into())];
        g.players[0].hand = vec!["T-CERES".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // p0's turn ends → the B4 sweep runs p0's box
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-CERES".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "the card left the security stack"
        );
        let ceres = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-CERES"))
            .expect("Ceresmon on the field");
        assert_eq!(
            ceres.stack(),
            vec!["BT25-039".to_string(), "T-CERES".to_string()],
            "Sirenmon became the played Digimon's BOTTOM digivolution card"
        );
    }

    // The second gate declined: Ceresmon is played, the security card stays put.
    #[test]
    fn security_eot_play_without_tucking() {
        let reg = Registry::new(vec![&CARD, &CERES, &FILL]);
        let mut g = base_game();
        g.players[0].security = vec![SecCard::up("BT25-039".into())];
        g.players[0].hand = vec!["T-CERES".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    e.answer_choice(Answer::Bool(false)) // decline the placement after playing
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "the security card stays");
        let ceres = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-CERES"))
            .expect("Ceresmon on the field");
        assert_eq!(ceres.stack().len(), 1, "nothing tucked under");
    }

    // No [Ceresmon] in hand → the box asks nothing at turn end.
    #[test]
    fn security_eot_without_ceresmon_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].security = vec![SecCard::up("BT25-039".into())];
        g.players[0].hand = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        assert_eq!(e.committed().players[0].security.len(), 1);
    }

    // [Main]: deletes the Digimon iids 10 AND 11 in ONE effect (the D4 simultaneous batch).
    static MASSDEL: CardDef = CardDef {
        number: "T-MASSDEL",
        name: "Massdeltamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::Delete {
                            targets: vec![ctx.game.test_reference(10), ctx.game.test_reference(11)],
                        }
                        .into_ops(),
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // D4 (Q6307): ONE opponent effect deletes BOTH [Shaman] Digimon at the same time — the one
    // self-delete payment protects them ALL (one save gate, no second ask). Revert-proof:
    // without the batch shield the second qualifier dies (Sirenmon already left as the cost).
    #[test]
    fn one_self_delete_saves_all_simultaneous_qualifiers() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &MASSDEL, &FILL]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(1, &["T-MASSDEL"]));
        g.players[0].battle.push(inst(5, &["BT25-039"]));
        g.players[0].battle.push(inst(10, &["T-SHAMAN"]));
        g.players[0].battle.push(inst(11, &["T-SHAMAN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SAVE_GATE.text().clone()),
            "the ONE save gate"
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        // The next ask is Sirenmon's own [On Deletion] — NEVER a second save gate (Q6307:
        // "affects all Digimon without having to choose them").
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(BOTTOM_SEC_GATE.text().clone()),
            "no second save gate for the second simultaneous leaver"
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "leaver #1 stayed"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 11),
            "leaver #2 covered by the SAME self-delete payment"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "exactly one Sirenmon paid"
        );
    }

    // [All Turns]: an OPPONENT effect deletes your [Shaman] Digimon → pay the self-delete, the
    // leaver stays; the paid Sirenmon's own [On Deletion] then offers the face-up bottom place.
    #[test]
    fn prevents_opponent_effect_leave_by_deleting_itself() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &DELETER, &FILL]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3; // P0-VIEW axis: player 1 acts
        g.players[1].battle.push(inst(1, &["T-DELETER"]));
        g.players[0].battle.push(inst(5, &["BT25-039"]));
        g.players[0].battle.push(inst(10, &["T-SHAMAN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(SAVE_GATE.text().clone())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        // Sirenmon's own [On Deletion] (after the causing effect resolved — Q6308): place face up.
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(BOTTOM_SEC_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "the [Shaman] Digimon did not leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "Sirenmon was deleted"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "BT25-039"),
            "left the trash"
        );
        let bottom = c.players[0].security.first().expect("security bottom");
        assert_eq!(
            bottom.card, "BT25-039",
            "placed as the BOTTOM security card"
        );
        assert!(bottom.faceup, "placed FACE UP");
    }

    // "other than by your effects": your OWN effect deleting your [Shaman] is never prevented.
    #[test]
    fn own_effect_leave_is_not_preventable() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &DELETER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DELETER"]));
        g.players[0].battle.push(inst(5, &["BT25-039"]));
        g.players[0].battle.push(inst(10, &["T-SHAMAN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "no prevent offer for a leave caused by your own effect"
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 10), "deleted");
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "Sirenmon untouched"
        );
    }

    // Scope edges: a non-trait leaver is not protected, and Sirenmon itself ("other") is not.
    #[test]
    fn non_trait_or_self_leaver_is_not_protected() {
        // A [Shaman]-less Digimon leaves by an opponent effect → no offer.
        let reg = Registry::new(vec![&CARD, &FILL, &DELETER]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(1, &["T-DELETER"]));
        g.players[0].battle.push(inst(5, &["BT25-039"]));
        g.players[0].battle.push(inst(10, &["T-FILL"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 10));

        // Sirenmon itself (iid 10) leaves → "other" excludes it; its [On Deletion] still asks.
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(1, &["T-DELETER"]));
        g.players[0].battle.push(inst(10, &["BT25-039"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(BOTTOM_SEC_GATE.text().clone()),
            "only the [On Deletion] gate — never the save gate for itself"
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 10));
        assert!(
            c.players[0].trash.iter().any(|t| t == "BT25-039"),
            "declined → stays trashed"
        );
    }

    // Inherited: an opponent's attack on the PLAYER is redirected to 1 of your suspended Digimon.
    #[test]
    fn inherited_redirects_opponent_attack_to_suspended_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP6, &ATK5, &FILL]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(20, &["T-ATK5"]));
        g.players[0].battle.push(inst(7, &["BT25-039", "T-TOP6"])); // Sirenmon buried
        g.players[0].battle.push(suspended_inst(6, &["T-FILL"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![6])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 6),
            "the redirected battle deleted the 3000 DP suspended Digimon"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "no security check — the attack no longer targets the player"
        );
    }

    // §15-7-2 (Q5599): Sirenmon pays by deleting ITSELF, and here it can't be deleted by
    // effects — so the cost goes unpaid and the [Shaman] Digimon it was saving leaves after all.
    #[test]
    fn an_undeletable_sirenmon_cannot_pay_and_the_shaman_leaves() {
        let reg = Registry::new(vec![&CARD, &SHAMAN, &DELETER, &FILL]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(1, &["T-DELETER"]));
        let mut payer = inst(5, &["BT25-039"]);
        payer.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(payer);
        g.players[0].battle.push(inst(10, &["T-SHAMAN"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 15, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "the immune Sirenmon survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: an unpaid cost buys no prevention — the [Shaman] Digimon was deleted"
        );
    }
}
