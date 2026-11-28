//! EX10-071 Paradise Lost（パラダイスロスト） — Option / Purple·Yellow / play cost 2 / [Seven Great Demon Lords].
//! [Effect]
//!   While you have a Digimon with [Lucemon] in its name on the field, you can ignore this card's
//!     color requirements.
//!   {Trash} [End of Your Turn] If you have a Digimon with [Lucemon] in its name, by returning this
//!     card to the bottom of the deck, trash your top security card and 1 of your Digimon attacks
//!     without suspending.
//!   [Main] Until your opponent's turn ends, 1 of your Digimon with [Lucemon] in its name gains
//!     ＜Raid＞, ＜Piercing＞, ＜Blocker＞ and +3000 DP.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 [Lucemon] from your trash without paying the cost.
//! Q&A: Q5185, Q5186, Q5187.

use crate::card_query::catalog::ex10_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_071::ACTIVATE_GATE;
use crate::decision::prompt::catalog::ex10_071::ATTACKER_PICK;
use crate::decision::prompt::catalog::ex10_071::GRANT_TARGET;
use crate::decision::prompt::catalog::ex10_071::SECURITY_GATE;

/// A field Digimon whose NAME contains "Lucemon" (alias-aware, the BT2-111 name-family proxy).
fn is_lucemon_name(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && d.matches_name(&query::PRINTED_1)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    card.is_digimon() && is_lucemon_name(card)
}

/// "1 of your Digimon attacks without suspending": the own Digimon that could attack at end of turn
/// (the op re-validates full legality). Q5187: a SUSPENDED Digimon is still eligible (this attack
/// never suspends), so only a genuine "can't attack" bar excludes one.
fn eligible_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            let ss = crate::find_instance(ctx.game, iid)
                .and_then(|(pl, ix)| ctx.game.battle(pl).nth(ix))
                .is_some_and(|i| i.played_this_turn() && !ctx.has_keyword(iid, Property::Rush));
            !ss && !ctx.restricted(iid, Restriction::Attack)
        })
        .collect()
}

/// `{Trash}[End of Your Turn]`: if you have a [Lucemon]-name Digimon, by returning this card to the
/// deck bottom (cost), trash your top security + 1 of your Digimon attacks without suspending.
const TRASH_END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // [End of Your Turn] — only on the controller's own turn-end.
        if ctx.game.turn() != ctx.controller {
            return false;
        }

        // "If you have a Digimon with [Lucemon] in its name" — the activation gate.
        if !ctx
            .all_digimons(Filter::your_digimon())
            .into_iter()
            .any(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .is_some_and(|d| d.matches_name(&query::PRINTED_1))
            })
        {
            return false;
        }
        // Confirm THIS copy still sits in the controller's trash (Q5185 — it acts from the trash the same
        // turn it landed there); locate its own trash index for the return cost.
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };
        // The whole box is a "by returning this card" OPTIONAL activation → a single labeled yes/no gate.

        // Cost: return THIS card from trash → deck bottom.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ACTIVATE_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // "trash your top security card" — a no-op with 0 security (Q5186); NOT gated on having security.
            Ok(Outcome::then_sequence(
                vec![Op::TrashSecurityTop { player: p, n: 1 }],
                move |ctx, _| {
                    // "1 of your Digimon attacks without suspending" — mandatory when a legal attacker
                    // exists; the pool is read on the post-cost board (§15-8-3-7).
                    let attackers = eligible_attackers(ctx);
                    if !attackers.is_empty()
                        && let Some(attacker) = ctx
                            .pick_from_iids_prompt(attackers, 1, 1, &ATTACKER_PICK)?
                            .first()
                            .cloned()
                    {
                        return Ok(Outcome::Sequence(vec![Op::ForceAttack {
                            attacker,
                            end_of_turn: true,
                            suspend: false,
                            digimon_only: false,
                        }]));
                    }
                    Ok(Outcome::Nothing)
                },
            ))
        }),
    }),
};

/// `[Main]`: grant 1 chosen own [Lucemon]-name Digimon ＜Raid＞＜Piercing＞＜Blocker＞ + +3000 DP
/// until the opponent's turn ends.
fn main_grant(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon with [Lucemon] in its name" — the mandatory single target (skip if none).
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.matches_name(&query::PRINTED_1))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &GRANT_TARGET)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Raid,
            duration: Duration::UntilNextTurn,
        },
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Piercing,
            duration: Duration::UntilNextTurn,
        },
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: Duration::UntilNextTurn,
        },
        Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: Duration::UntilNextTurn,
        },
    ]))
}

/// `[Security]`: you may play 1 [Lucemon] from your trash without paying the cost. The bare
/// bracket names the card itself (§2-3-1-2) — the boxes above are the containment reads.
fn security_play_lucemon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        |d| query::PRINTED_2.matches(&d),
        &SECURITY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX10-071",
    name: "パラダイスロスト",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Yellow],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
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
                "[Security] You may play 1 [Lucemon] from your trash without paying the cost.",
                "【セキュリティ】自分のトラッシュから、「ルーチェモン」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方廢卡區中，1張「光明獸」不需耗費消耗值即可登場。",
                "【安防】可以从我方的废弃区中，不支付费用登场1张“光明兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Trash} [End of Your Turn]",
                "{トラッシュ}【自分のターン終了時】",
                "｛廢卡區｝【我方回合結束時】",
                "{废弃区}【我方的回合结束时】",
            )),
            text: PromptText::new(
                "{Trash} [End of Your Turn] If you have a Digimon with [Lucemon] in its name, by returning this card to the bottom of the deck, trash your top security card and 1 of your Digimon attacks without suspending.",
                "{トラッシュ}【自分のターン終了時】名称に「ルーチェモン」を含む自分のデジモンがいるなら、このカードをデッキの下に戻すことで、自分のセキュリティを上から1枚破棄し、自分のデジモン1体でレストせずにアタックする。",
                "｛廢卡區｝【我方回合結束時】若場上存在我方名稱包含「光明獸」的數碼寶貝，將這張卡片放回卡組下面，並從我方安全區最上面廢除1張卡片、我方1隻數碼寶貝不置為休息狀態進行攻擊。",
                "{废弃区}【我方的回合结束时】若我方场上存在名称中包含“光明兽”的数码宝贝，则可将此卡牌放回到卡组的最下方，并丢弃我方安防区最上方的1张卡牌，且不将我方的1只数码宝贝转换为休息状态而进行攻击。",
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
                "[Main] Until your opponent's turn ends, 1 of your Digimon with [Lucemon] in its name gains ＜Raid＞, ＜Piercing＞, ＜Blocker＞ and +3000 DP.",
                "【メイン】相手のターン終了まで、名称に「ルーチェモン」を含む自分のデジモン1体は≪突進≫と≪貫通≫と≪ブロッカー≫を得て、DP+3000。",
                "【主要】在對方回合結束前，我方1隻名稱包含「光明獸」的數碼寶貝獲得《突進》和《貫通》和《格擋》、DP值+3000。",
                "【主要】直到对方的回合结束为止，我方1只名称中包含“光明兽”的数码宝贝获得《突进》《贯通》和《阻挡者》效果，且DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_END_OF_TURN_STAGES,
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_lucemon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Lucemon]-name Digimon (the waiver source, the attack subject, the grant target).
    static LUCEMON: CardDef = CardDef {
        number: "T-LUCE",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A non-[Lucemon] Digimon (out of scope for the [Main] grant target).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Lucemon] card in trash the [Security] box could play — the bare bracket names the
    // card itself, so a [Lucemon: Chaos Mode] would NOT do.
    static LUCE_TRASH: CardDef = CardDef {
        number: "T-LUCETR",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A DP-bearing opponent Digimon (an attack target so an attack can be declared).
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &LUCEMON, &PLAIN, &LUCE_TRASH, &FILLER, &FOE])
    }

    // color_waiver (via the engine's use path): a purple·yellow Option is usable with only a purple
    // [Lucemon] on the field (no yellow field card), because the [Lucemon]-name waiver is on. With
    // only a non-[Lucemon] Digimon the waiver is OFF → the use is a no-op (the EX9-070 idiom).
    #[test]
    fn waiver_lets_use_with_only_a_lucemon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LUCE"])); // purple [Lucemon] → waiver on
        g.players[0].hand = vec!["EX10-071".into()];
        let mut e = Engine::new(g, &reg);
        // The [Main] targets the [Lucemon]; drive the grant to completion (proves the use went through).
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().memory,
            3,
            "the purple·yellow Option was used (waiver on) — cost 2 paid"
        );
    }

    // Waiver OFF: with only a non-[Lucemon] blue Digimon and no yellow/purple field card, the use is
    // a no-op.
    #[test]
    fn no_waiver_without_lucemon_cannot_use() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // blue, non-[Lucemon] → waiver off
        g.players[0].hand = vec!["EX10-071".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the use was a no-op (no waiver, no matching colour)"
        );
        assert_eq!(c.memory, 5, "nothing paid");
    }

    // [Main]: the chosen [Lucemon] Digimon gains ＜Raid＞＜Piercing＞＜Blocker＞ + +3000 DP until the
    // opponent's turn ends. REVERT-PROOF: a non-[Lucemon] Digimon is not a candidate.
    #[test]
    fn main_grants_keywords_and_dp_to_lucemon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LUCE"])); // the [Lucemon] grant target
        g.players[0].battle.push(inst(2, &["T-PLAIN"])); // out of scope
        g.players[0].hand = vec!["EX10-071".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "use cost 2 paid");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "＜Raid＞ granted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "＜Piercing＞ granted"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "＜Blocker＞ granted"
        );
        assert_eq!(crate::effective_dp(c, &reg, 1), 4000 + 3000, "+3000 DP");
        // The non-[Lucemon] Digimon got nothing.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            5000,
            "non-[Lucemon] untouched"
        );
    }

    // {Trash}[End of Your Turn]: with a [Lucemon] on the field, activating it returns this card to
    // the deck bottom, trashes the top security, and 1 of your Digimon attacks without suspending.
    // Q5187: the attacker may be already suspended.
    #[test]
    fn trash_eot_returns_trashes_security_and_attacks_while_suspended() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        // The [Lucemon] attacker starts SUSPENDED (Q5187 — it still attacks without suspending).
        let mut luce = inst(1, &["T-LUCE"]);
        luce.suspended = true;
        g.players[0].battle.push(luce);
        g.players[0].trash = vec!["T-FILL".into(), "EX10-071".into()]; // this card in trash
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut foe = inst(9, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut foe2 = inst(10, &["T-FOE"]);
        foe2.suspended = true;
        g.players[1].battle.push(foe2); // suspended opponents are legal attack targets
        let mut e = Engine::new(g, &reg);
        // Advance to end of turn → the {Trash}[End of Your Turn] trash reactor fires.
        let mut r = e.act(Action::AdvancePhase); // from Main → end of turn
        let mut guard = 0;
        let mut saw_attack_target = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseMode { labels, .. } => {
                    saw_attack_target = true;
                    assert!(
                        e.game().players[0].security.is_empty(),
                        "security trash committed before the mandatory attack"
                    );
                    assert!(
                        !labels.iter().any(|label| label.en == "decline"),
                        "the forced attack has no decline mode"
                    );
                    e.answer_choice(Answer::Number(1))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_attack_target,
            "the mandatory no-suspend attack reached its real target choice"
        );
        let c = e.committed();
        assert!(
            c.players[0].deck.first().map(|card| card.as_str()) == Some("EX10-071"),
            "the Option returned to the deck bottom (deck front = bottom)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX10-071"),
            "no longer in the trash"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the top security card was trashed"
        );
    }

    // Q5186: the {Trash} effect activates even with 0 security cards — the security-trash just does
    // nothing; the Digimon still attacks. Revert-proof: the effect is NOT gated on having security.
    #[test]
    fn trash_eot_works_with_zero_security() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-LUCE"]));
        g.players[0].trash = vec!["EX10-071".into()];
        g.players[0].security = vec![]; // 0 security
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut foe = inst(9, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut foe2 = inst(10, &["T-FOE"]);
        foe2.suspended = true;
        g.players[1].battle.push(foe2); // suspended opponents are legal attack targets
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // from Main → end of turn
        let mut guard = 0;
        let mut saw_attack_target = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseMode { labels, .. } => {
                    saw_attack_target = true;
                    assert!(e.game().players[0].security.is_empty());
                    assert!(!labels.iter().any(|label| label.en == "decline"));
                    e.answer_choice(Answer::Number(1))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_attack_target,
            "zero security still reaches the mandatory attack target choice"
        );
        let c = e.committed();
        assert!(
            c.players[0].deck.first().map(|card| card.as_str()) == Some("EX10-071"),
            "activated with 0 security — the card still returned to the deck bottom"
        );
    }

    // {Trash}[End of Your Turn] does NOT fire without a [Lucemon]-name Digimon on the field.
    #[test]
    fn trash_eot_gated_on_lucemon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLAIN"])); // NOT a [Lucemon]
        g.players[0].trash = vec!["EX10-071".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::AdvancePhase); // from Main → end of turn
        // No [Lucemon] → the trash reactor never asks; the turn just ends.
        assert_ne!(
            r,
            StepResult::AwaitDecision,
            "no {{Trash}} activation without a [Lucemon]"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX10-071"),
            "the Option stayed in the trash"
        );
    }

    // [Security]: a check offers a gated free play of a [Lucemon]-name card from the trash.
    #[test]
    fn security_plays_lucemon_from_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FOE"])); // a DP-bearing attacker
        g.players[1].security = vec!["EX10-071".into()]; // face down; the check reveals it
        g.players[1].trash = vec!["T-LUCETR".into()]; // a [Lucemon]-name card to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SECURITY_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SECURITY_GATE)
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the [Security] play gate was offered");
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LUCETR".to_string()]),
            "the [Lucemon] entered p1's battle area for free from the trash"
        );
    }
}
