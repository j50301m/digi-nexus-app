//! BT16-076 Soloogarmon（ソルガルモン） — digimon / purple·red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Dark Animal]·[X Antibody]·[SoC].
//! Digivolve: colors purple·red; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕特徴に「SoC」を持つLv.4:コスト3
//! 【進化時】自分の手札を2枚破棄することで、DP6000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、自分のトラッシュから、特徴に「SoC」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。【お互いのターン】特徴に「SoC」を持つ他の自分のデジモンが消滅したとき、進化元に特徴に「SoC」を持つテイマーカードがあるこのデジモンをトラッシュの「フェンリルガモン」にコストを支払わずに進化できる。
//! Inherited: 【アタック終了時】[ターンに1回]メモリーが相手側の1以上なら、このデジモンをアクティブにする。
//! Security: (none)

use crate::card_query::catalog::bt16_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_076::COST_GATE;
use crate::decision::prompt::catalog::bt16_076::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_076::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt16_076::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt16_076::TRASH_PICK;

/// "level 4 or lower [SoC] Digimon" — the trash play-target predicate.
fn soc_digimon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt16_076::PRINTED_1.matches(&d)
}

/// Whether an [SoC]-trait Tamer card sits among instance `iid`'s digivolution cards.
fn soc_tamer_in_stack(ctx: &Ctx, iid: Iid) -> bool {
    // The whole stack: the digivolution cards by their print, and the TOP as the board reads it
    // now.
    ctx.game.instance(&iid).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            d.printed_card_type() == CardType::Tamer
                && crate::card_query::catalog::bt16_076::PRINTED_1.matches(&d)
        })
    }) || top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_tamer() && crate::card_query::catalog::bt16_076::PRINTED_1.matches(&d)
    })
}

/// Step 2 of the `[When Digivolving]` box — "you may play 1 level 4 or lower [SoC] trait Digimon
/// card from your trash without paying the cost": a labeled yes/no, then a mandatory pick over the
/// trash AS IT IS NOW (after the 2-card cost went in). Runs inside a `Then` continuation, so the
/// gate is a plain `pick_yesno_prompt` (never `activation_gate`).
fn play_soc_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(soc_digimon_le4))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(index, _)) = ctx
        .for_play(
            p,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &GATED_PLAY_PICK_PROMPT),
        )?
        .first()
        .and_then(|&j| cands.get(j))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

static WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().len() < 2 {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(2),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // "delete 1 of your opponent's 6000 DP or lower Digimon" — mandatory when a target
            // exists, chosen on the board the cost left.
            let targets = ctx.all_digimons(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            );
            let target = if targets.is_empty() {
                None
            } else {
                ctx.pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
                    .first()
                    .cloned()
            };
            let Some(t) = target else {
                // No target ⇒ "this effect didn't delete": offer the trash play straight away.
                return play_soc_from_trash(ctx);
            };
            // "If this effect didn't delete" is judged by the ACTUAL deletion, read from the step's
            // report on the post-op board (immunity / prevention / a redirect all read as
            // "didn't delete").
            Ok(Outcome::then_sequence(
                vec![Op::Delete { iid: t.clone() }],
                move |ctx, applied| {
                    if applied.deleted(t) {
                        Ok(Outcome::Nothing)
                    } else {
                        play_soc_from_trash(ctx)
                    }
                },
            ))
        }),
    }),
};

fn on_other_soc_deleted(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts
                .as_ref()
                .is_some_and(|f| f.is_digimon && f.matches_trait(&query::PRINTED_1))
    }) {
        return Ok(Outcome::Nothing);
    }
    if !soc_tamer_in_stack(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    // "may digivolve into [Fenriloogamon] in the trash without paying the cost" — the engine's own
    // enumeration under this card's restriction (Q2662: the requirements are not ignored).
    let p = ctx.controller;
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt16_076::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.is_digimon_card() && d.matches_name(&query::NAME_EXACT_1),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_index) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: me,
            trash_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt16_076::RESPECT.mode(), // Q2662
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[End of Attack][OPT]`: if the opponent has ≥1 memory, unsuspend THIS Digimon.
fn inherited_eoa_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.memory_for(1 - ctx.controller) < 1 {
        return Ok(Outcome::Nothing); // "If your opponent has 1 or more memory"
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-076",
    name: "ソルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[SoC] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["SoC"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] If your opponent has 1 or more memory, unsuspend this Digimon.",
                "【アタック終了時】[ターンに1回]メモリーが相手側の1以上なら、このデジモンをアクティブにする。",
                "【攻擊結束時】［每回合1次］若記憶體在對方的1以上，將此數碼寶貝置為活動狀態。",
                "【攻击结束时】[每回合1次]若内存值为对方的1或更多，则将此数码宝贝转换为活跃状态。",
            ),
        },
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
                "[When Digivolving] By trashing 2 cards in your hand, delete 1 of your opponent's 6000 DP or lower Digimon. If this effect didn't delete, you may play 1 level 4 or lower [SoC] trait Digimon card from your trash without paying the cost.",
                "【進化時】自分の手札を2枚破棄することで、DP6000以下の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、自分のトラッシュから、特徴に「SoC」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】廢除我方手牌2張，並消滅對方1隻DP值6000以下的數碼寶貝。若以此效果沒有消滅數碼寶貝，從我方廢卡區中，1張擁有「SoC」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可丢弃我方的2张手牌，并消灭对方1只DP不高于6000的数码宝贝。若通过此效果没有消灭，则可以从我方的废弃区中，不支付费用登场1张拥有“SoC”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                "[All Turns] When one of your other [SoC] trait Digimon is deleted, this Digimon with an [SoC] trait Tamer card in its digivolution cards may digivolve into [Fenriloogamon] in the trash without paying the cost.",
                "【お互いのターン】特徴に「SoC」を持つ他の自分のデジモンが消滅したとき、進化元に特徴に「SoC」を持つテイマーカードがあるこのデジモンをトラッシュの「フェンリルガモン」にコストを支払わずに進化できる。",
                "【雙方回合】我方其他擁有「SoC」特徵的數碼寶貝消滅時，進化元中有擁有「SoC」特徵馴獸師卡的此數碼寶貝不需耗費消耗值即可進化成廢卡區的「芬里爾魔狼獸」。",
                "【双方的回合】当我方其它拥有“SoC”特征的数码宝贝被消灭时，可以不支付费用将进化源中存在拥有“SoC”特征的驯兽师卡牌的此数码宝贝进化成废弃区中的“芬里尔魔狼兽”。",
            ),
        },
    ],
    effects: &[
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
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_other_soc_deleted(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_eoa_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static FOE6K: CardDef = CardDef {
        number: "T-F6K",
        name: "Foe6kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_BIG: CardDef = CardDef {
        number: "T-FB",
        name: "FoeBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: trash 2 hand → delete a ≤6000 opponent Digimon.
    #[test]
    fn trash_two_deletes_le6000() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE6K, &FOE_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        // Soloogarmon source = a Lv.4 [SoC]; digivolve onto it.
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].hand = vec!["BT16-076".into(), "T-FIL".into(), "T-FIL".into()];
        g.players[0].deck = vec!["T-FIL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F6K"], false)); // 6000 — deletable
        g.players[1].battle.push(inst(11, &["T-FB"], false)); // 12000 — not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // BT16-076 has two distinct-cost digivolve lines (Purple Lv.4 = 4, Lv.4 [SoC] = 3) that
                // BOTH accept the T-S4 source → the digivolve raises a line-choice ChooseMode first.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 opp untouched"
        );
    }

    // [When Digivolving]: no ≤6000 opp target → play a ≤Lv4 [SoC] from trash for free instead.
    #[test]
    fn plays_soc_from_trash_when_no_target() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].hand = vec!["BT16-076".into(), "T-FIL".into(), "T-FIL".into()];
        g.players[0].deck = vec!["T-FIL".into()];
        g.players[0].trash = vec!["T-S4".into()]; // a ≤Lv4 [SoC] in trash
        g.players[1].battle.push(inst(11, &["T-FB"], false)); // only a 12000 opp → no ≤6000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } if options.len() >= 2 => {
                    e.answer_choice(Answer::Indices(vec![0, 1])) // trash 2 hand cards
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the trash [SoC]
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
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-S4"))
                .count()
                >= 1,
            "a ≤Lv4 [SoC] was played from trash"
        );
    }

    // (Q1814's family): the only ≤6000 target can't be deleted by effects — the cost is
    // paid, the pick is still mandatory, the deletion is prevented, and "this effect didn't delete"
    // is read from the applied report ⇒ the "you may play a ≤Lv4 [SoC] from your trash" gate opens
    // and the trash Digimon is played.
    #[test]
    fn fallback_plays_soc_from_trash_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &IMMUNE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].hand = vec!["BT16-076".into(), "T-FIL".into(), "T-FIL".into()];
        g.players[0].deck = vec!["T-FIL".into()];
        g.players[0].trash = vec!["T-S4".into()]; // the ≤Lv4 [SoC] to play
        g.players[1].battle.push(inst(10, &["T-IMM"], false)); // 6000 ⇒ eligible, but immune
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_delete_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } if options.len() >= 2 => {
                    e.answer_choice(Answer::Indices(vec![0, 1])) // trash 2 hand cards (the cost)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play T-S4
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "the immune ≤6000 target is still offered"
                    );
                    saw_delete_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_delete_pick,
            "the delete pick is mandatory (Q1813's family)"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-S4"))
                .count(),
            1,
            "the target was chosen but not deleted ⇒ the ≤Lv4 [SoC] was played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-S4"),
            "the played card left the trash"
        );
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "the 2-card hand cost was still paid"
        );
    }

    // §15-7-5: two cards in hand pay the cost, so the gate is offered even though NEITHER half can
    // do anything — no ≤6000 opponent, and nothing playable reaches the trash.
    #[test]
    fn the_trash_gate_is_offered_when_neither_half_has_a_candidate() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FOE_BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        // Only non-[SoC] fillers in hand, so the cost puts nothing playable into the trash.
        g.players[0].hand = vec!["BT16-076".into(), "T-FIL".into(), "T-FIL".into()];
        g.players[0].deck = vec!["T-FIL".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(11, &["T-FB"], false)); // 12000 only → no ≤6000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&COST_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&COST_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is offered — 2 hand cards can pay");
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FIL").count(),
            2,
            "the 2-card cost really was paid"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 opponent was never a target"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // A real Blitz declaration reaches the inherited End of Attack effect.
    #[test]
    fn inherited_eoa_unsuspends_after_a_real_blitz_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt5_017::CARD,
            &crate::cards::card_bt5_019::CARD,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-076", "BT5-017"], false));
        g.players[0].hand = vec!["BT5-019".into()];
        g.players[0].deck = vec!["T-FIL".into(); 2];
        g.players[1].deck = vec!["T-FIL".into(); 2];
        g.players[1].security = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        e.answer_choice(Answer::Number(2));
        let d = e.decision().expect("Blitz target choice");
        let DecisionKind::ChooseMode { labels, .. } = &d.kind else {
            panic!("{d:?}")
        };
        let player = labels.iter().position(|l| l.en == "player").unwrap();
        e.answer_choice(Answer::Number(player as i32));
        assert!(e.decision().is_none());
        let c = e.committed();
        assert_eq!(c.players[1].security.len(), 0);
        assert_eq!(c.turn, 1);
        assert!(!c.players[0].battle[0].suspended);
    }

    // box2 [End of Attack][OPT] via a NON-＜Blitz＞ attacker: a legal declaration needs memory
    // still on the attacker's side (§16-16), so "opponent has ≥1 memory" can only be true at
    // [End of Attack] if memory crosses DURING the attack's own resolution — here the revealed
    // security card itself pushes it over via `Op::SetMemory` (the BT3-093-family idiom).
    // Complements the ＜Blitz＞ constructions above, which enter the window already crossed.
    #[test]
    fn inherited_eoa_unsuspend_actually_fires() {
        static SEC_MEMORY_GRANT: CardDef = CardDef {
            number: "T-SECMEM",
            name: "SecMemMon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Security,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Security,
                    uses_per_turn: 0,
                    condition: None,
                    // "[Security] Set your memory to 3" — pushes it to the defender's (p1's) side.
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::SetMemory {
                                player: ctx.controller,
                                value: 3,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE_BIG, &SEC_MEMORY_GRANT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0; // not yet crossed — the declaration below is legal
        g.next_iid = 30;
        let mut me = inst(1, &["BT16-076", "T-FB"], false);
        me.entered_turn = 0;
        g.players[0].battle.push(me);
        // 1000 DP << the attacker's 12000, so the security check itself needs no extra decisions.
        g.players[1].security = vec!["T-SECMEM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].security.is_empty(),
            "the attack actually connected and cleared the lone security"
        );
        assert_eq!(
            crate::memory_from(c, 1),
            3,
            "the security card's own effect pushed memory to the defender"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "[End of Attack][OPT] unsuspended the attacker (opponent had ≥1 memory)"
        );
    }

    #[test]
    fn digivolve_lines_and_traits() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(CARD.digivolve[2].traits.contains(&"SoC"));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"SoC")
        );
        assert!(crate::test_base_traits(&CARD).any(|t| t == "X抗体"));
    }

    // box1 [All Turns][OnAnyDeletion]: when another [SoC] Digimon is deleted, Soloogarmon (with an
    // [SoC] Tamer in its digivolution cards) may digivolve into a trash [Fenriloogamon] for free.
    #[test]
    fn on_other_soc_deleted_digivolves_into_fenriloogamon() {
        static SOC_TAMER: CardDef = CardDef {
            number: "T-SOCT",
            name: "SoCTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::SOC],
            ..CardDef::EMPTY
        };
        static FENRILOOGAMON: CardDef = CardDef {
            number: "T-FENRI",
            name: "フェンリルガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple, Color::Red],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        // An opponent Option that deletes a chosen Digimon (drives the OnAnyDeletion trigger).
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(t),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        static RED_SRC: CardDef = CardDef {
            number: "T-RSRC",
            name: "Redsrcmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &SOC_TAMER,
            &FENRILOOGAMON,
            &DELETER,
            &RED_SRC,
            &SRC4,
        ]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's Deleter deletes p0's other [SoC] Digimon
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        // Soloogarmon with an [SoC] Tamer buried in its digivolution cards.
        g.players[0]
            .battle
            .push(inst(1, &["T-SOCT", "BT16-076"], false));
        // Another [SoC] Digimon of p0's, the delete target.
        g.players[0].battle.push(inst(2, &["T-S4"], false));
        g.players[0].trash = vec!["T-FENRI".into()];
        g.players[1].hand = vec!["T-DEL".into()];
        g.players[1].battle.push(inst(20, &["T-RSRC"], false)); // §4-22 a red source for the Option
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // Deleter targets the [SoC] Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other [SoC] Digimon was deleted"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-FENRI"),
            "Soloogarmon digivolved into Fenriloogamon from the trash"
        );
    }

    // Q2662 on a board that HAS a usable [Fenriloogamon]: the one whose only printed line wants a
    // GREEN Lv.5 is refused a slot in the pick list, and stays in the trash.
    #[test]
    fn a_fenriloogamon_the_printed_line_rejects_is_not_offered() {
        static SOC_TAMER: CardDef = CardDef {
            number: "T-SOCT",
            name: "SoCTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::SOC],
            ..CardDef::EMPTY
        };
        static FENRI_OK: CardDef = CardDef {
            number: "T-FENRI",
            name: "フェンリルガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple, Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple, Color::Red],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static FENRI_GREEN: CardDef = CardDef {
            number: "T-FENRIG",
            name: "フェンリルガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digivolve: &[DigivolveReq {
                colors: &[Color::Green],
                level: Some(5),
                cost: 4,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(t),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        static RED_SRC: CardDef = CardDef {
            number: "T-RSRC",
            name: "Redsrcmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &SOC_TAMER,
            &FENRI_GREEN,
            &FENRI_OK,
            &DELETER,
            &RED_SRC,
            &SRC4,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-SOCT", "BT16-076"], false));
        g.players[0].battle.push(inst(2, &["T-S4"], false));
        g.players[0].trash = vec!["T-FENRIG".into(), "T-FENRI".into()];
        g.players[1].hand = vec!["T-DEL".into()];
        g.players[1].battle.push(inst(20, &["T-RSRC"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.iter().map(String::as_str).collect::<Vec<_>>(),
                        ["T-FENRI"],
                        "the green-line [Fenriloogamon] is not a candidate"
                    );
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
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-FENRI"),
            "the host reached the line-accepting [Fenriloogamon]"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FENRIG"),
            "the refused [Fenriloogamon] stayed in the trash"
        );
    }
}
