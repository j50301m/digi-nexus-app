//! BT25-028 Dianamon（ディアナモン） — Digimon / Blue·Purple / Lv.6 / DP 12000 / play 12 / Mega / Data /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Blue/Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 3
//! [Effect]
//!   When this card would be played, if your opponent has a level 6 or higher Digimon, reduce
//!     the cost by 5.
//!   [On Play] [When Digivolving] None of your opponent's Digimon with 1 or fewer digivolution
//!     cards can suspend until their turn ends. Then, delete 1 of your opponent's unsuspended
//!     Digimon.
//!   [All Turns] [Once Per Turn] When any Digimon are played or digivolve, you may trash any 4
//!     digivolution cards from your opponent's Digimon. Then, 2 of your Digimon may DNA digivolve
//!     into [GraceNovamon] in the hand.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon or Tamers can't suspend until
//!     their turn ends.
//! [Security] (none)
//! Q&A: Q6292 — the `[All Turns]` box DOES trigger off this card's own play / the digivolve into
//!   it.
//!   Q6293 — the DNA half can't be sandwiched before the `[On Play]`/`[When Digivolving]` box. Q6294/Q6295 — the suspend restriction follows current digivolution-card counts.

use crate::card_query::catalog::bt25_028 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_028::LOCK_PICK;

use crate::decision::prompt::catalog::bt25_028::DELETE_PICK;

use crate::decision::prompt::catalog::bt25_028::DNA_SET_PROMPT;

use crate::decision::prompt::catalog::bt25_028::TRASH4_PICK;
/// "When this card would be played, if your opponent has a level 6 or higher Digimon, reduce
/// the cost by 5."
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT25-028" {
        return Ok(Outcome::Nothing);
    }
    if ctx
        .all_digimons(Filter::opponent_digimon().min_level(6))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]`/`[When Digivolving]`: a window-long CONTINUOUS suspend-lock on opponent Digimon
/// with ≤1 digivolution cards (Q6294/Q6295 — one opponent-side timed aura, not a fixed set),
/// then delete 1 opponent unsuspended Digimon.
fn mass_lock_then_delete(ctx: &Ctx) -> RunResult {
    // Q6294: a Digimon entering AFTER this resolves is locked too, so the aura goes up even on
    // an empty opponent board; Q6295: the ≤1-dvc gate is re-read live, so a Digimon stacking to
    // ≥2 digivolution cards mid-window is freed.
    let ops: Vec<Op> = vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: Some(Restriction::Suspend),
        max_digivolution_cards: Some(1),
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
        immunity: None,
    }];
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().suspended(false),
                false,
                &DELETE_PICK,
            )? {
                Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
                None => Outcome::Nothing,
            },
        )
    }))
}

/// `[All Turns][Once Per Turn]` (`When::AnyPlayedOrAnyDigivolved`): optional trash of any 4
/// opponent digivolution cards (combined pool), then an optional 2-source DNA digivolve into the
/// hand [GraceNovamon].
fn trash_four_then_dna(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "you may trash any 4 digivolution cards from your opponent's Digimon" — one pool across
    // ALL opponent Digimon (BT22-077 idiom): entries are (host, stack index, card).
    let mut pool: Vec<(Iid, usize, CardId)> = Vec::new();
    for iid in ctx.all_digimons(Filter::opponent_digimon()) {
        if let Some(inst) = ctx.game.instance(&iid) {
            for (pos, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
                pool.push((iid.clone(), pos, source_id.to_string()));
            }
        }
    }
    if !pool.is_empty() {
        // §1-3-2 do-what-you-can: fewer than 4 in the pool → trash what exists.
        let picks = ctx.choose_under_locations_or_none_prompt(
            &pool
                .iter()
                .map(|&(ref host, position, _)| (host.clone(), position))
                .collect::<Vec<_>>(),
            4,
            &TRASH4_PICK,
        )?;

        ops.extend(
            Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
                cards: picks,
                count: None,
            })
            .into_ops(),
        );
    }
    if ops.is_empty() {
        dna_after_trash(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| dna_after_trash(ctx)))
    }
}

fn dna_after_trash(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let yours = ctx.all_digimons(Filter::your_digimon());
    let dna_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && query::NAME_EXACT_1.matches(&d)
                    && !d.dna().is_empty()
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if yours.len() >= 2 && !dna_cands.is_empty() {
        // The engine re-validates the pair against the card's DnaReq (no-op on a mismatch) —
        // this only pre-filters to a DNA-capable named card + 2 Digimon.
        if let Some((hand_idx, sources)) = ctx.pick_dna_field_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: dna_cands,
            },
            DnaSourceSlots::optional_pool(yours),
            None,
            &DNA_SET_PROMPT,
        )? {
            ops.push(Op::DnaDigivolve {
                hand_idx,
                sources,
                then: None,
            });
        }
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// Inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon or Tamer can't suspend until
/// their turn ends (mandatory).
fn inherited_suspend_lock(ctx: &Ctx) -> RunResult {
    let opp = ctx.controller ^ 1;
    // "Digimon or Tamers" — the card-type OR the AND-only `Filter` can't express (suspended ones
    // included: the lock still bites after their unsuspend phase).
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let dur = until_their_turn_end(ctx);
    match ctx.pick_from_iids_prompt(cands, 1, 1, &LOCK_PICK)?.first() {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Suspend,
            duration: dur,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT25-028",
    name: "ディアナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Blue/Purple line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【アタック時】[ターン1回]相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【攻擊時】［每回合1次］在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【攻击时】[每回合1次]直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] None of your opponent's Digimon with 1 or fewer digivolution cards can suspend until their turn ends. Then, delete 1 of your opponent's unsuspended Digimon.",
                "【登場時】【進化時】相手のターン終了まで、進化元枚数が1枚以下の相手のデジモン全てはレストできない。その後、アクティブ状態の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】在對方回合結束前，對方全數進化元卡1張以下的數碼寶貝無法休息。之後，消滅對方1隻活動狀態的數碼寶貝。",
                "【登场时】【进化时】直到对方的回合结束为止，对方所有进化源张数不多于1张的数码宝贝无法转换为休息状态。此后，消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon are played or digivolve, you may trash any 4 digivolution cards from your opponent's Digimon. Then, 2 of your Digimon may DNA digivolve into [GraceNovamon] in the hand.",
                "【お互いのターン】[ターン1回]デジモンが登場/進化したとき、相手のデジモンの進化元を選んで4枚破棄できる。その後、自分のデジモン2体で手札の「グレイスノヴァモン」にジョグレス進化できる。",
                "【雙方回合】［每回合1次］數碼寶貝登場/進化時，選擇並廢除4張對方數碼寶貝的進化元卡。之後，可將我方2隻數碼寶貝合體進化成手牌中的「優雅新星獸」。",
                "【双方的回合】[每回合1次]当数码宝贝登场/进化时，可以选择对方数码宝贝的4张进化源丢弃。此后，可以将我方2只数码宝贝合步进化成手牌中的“优雅新星兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if your opponent has a level 6 or higher Digimon, reduce the cost by 5.",
                "このカードが登場するとき、Lv.6以上の相手のデジモンがいるなら、支払うコスト-5。",
                "這張卡片登場時，若場上存在對方Lv.6以上的數碼寶貝，耗費的消耗值-5。",
                "当此卡牌将要登场时，若对方场上存在Lv.6或更高等级的数码宝贝，则需支付的费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mass_lock_then_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mass_lock_then_delete(ctx),
            },
        ),
        Effect::new(
            When::AnyPlayedOrAnyDigivolved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| trash_four_then_dna(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_suspend_lock(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static RED6: CardDef = CardDef {
        number: "T-RED6",
        name: "RedSixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // The DNA target: blue Lv.6 + red Lv.6 → GraceNovamon.
    static GRACENOVAMON: CardDef = CardDef {
        number: "T-GRACE",
        name: "グレイスノヴァモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            cost: 1,
        }],
        ..CardDef::EMPTY
    };
    static OPPTAMER: CardDef = CardDef {
        number: "T-OTAMER",
        name: "Oppmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The lock is a board-level timed aura (Q6294/Q6295), so assert through the ONE live
    // `restriction_active` read (the BT24-022/029/040 aura-test idiom), not per-instance buffs.
    fn has_suspend_lock(g: &Game, reg: &Registry, iid: crate::Iid) -> bool {
        crate::state::restriction_active(g, reg, iid, Restriction::Suspend)
    }

    // WouldBePlayed: an opponent Lv.6 on board → the play costs 12 − 5 = 7. (The on-play delete
    // then removes that Lv.6.)
    #[test]
    fn would_be_played_reduces_by_5_with_opp_lv6() {
        let reg = Registry::new(vec![&CARD, &LV6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT25-028".into()];
        g.players[1].battle.push(inst(10, &["T-L6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 7, "12 reduced by 5 → 7 paid");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended Lv.6 was deleted by the [On Play]"
        );
    }

    // No opponent Lv.6+ → full 12 paid; the mass lock lands on the ≤1-dvc Digimon only, and the
    // delete offers only UNSUSPENDED Digimon.
    #[test]
    fn on_play_locks_low_stacks_and_deletes_unsuspended_only() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT25-028".into()];
        // iid 10: bare (0 dvc, SUSPENDED — not a delete candidate, still lockable).
        g.players[1].battle.push(inst(10, &["T-FILL"], true));
        // iid 11: 2 dvc (NOT locked), unsuspended — the only delete candidate.
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL", "T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![11],
                        "only the unsuspended Digimon is deletable"
                    );
                    assert!(has_suspend_lock(e.game(), &reg, 10));
                    assert!(!has_suspend_lock(e.game(), &reg, 11));
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 12, "no Lv.6+ opponent → no reduction");
        assert!(
            has_suspend_lock(c, &reg, 10),
            "the 0-dvc Digimon was locked"
        );
        // Q6294: the lock is a CONTINUOUS window condition — an opponent Digimon entering the
        // battle area AFTER resolution (with ≤1 dvc) is locked too.
        let mut c2 = c.clone();
        let late = inst(30, &["T-FILL"], false);
        c2.players[1].battle.push(late);
        assert!(
            has_suspend_lock(&c2, &reg, 30),
            "Q6294: a later entrant with <=1 dvc is locked by the live aura"
        );
        // Q6295: a locked Digimon that gains >=2 digivolution cards mid-window is freed.
        if let Some(i) = c2.players[1].battle.iter_mut().find(|i| i.iid == 30) {
            *i.stack_mut() = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        }
        assert!(
            !has_suspend_lock(&c2, &reg, 30),
            "Q6295: stacking to >=2 dvc frees the Digimon"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 2-dvc unsuspended Digimon was deleted (and never locked)"
        );
    }

    // [When Digivolving] (effect index 2): digivolving into Dianamon also locks low-stack
    // opponents and deletes an unsuspended one.
    #[test]
    fn when_digivolving_locks_and_deletes_unsuspended() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT25-028".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"], true));
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL", "T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![11],
                        "only the unsuspended Digimon is deletable"
                    );
                    assert!(has_suspend_lock(e.game(), &reg, 10));
                    assert!(!has_suspend_lock(e.game(), &reg, 11));
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            has_suspend_lock(c, &reg, 10),
            "the 0-dvc Digimon was locked"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 2-dvc unsuspended Digimon was deleted (and never locked)"
        );
    }

    // [All Turns][OPT]: your own filler play fires the box; trash 4 across TWO opponent stacks;
    // a second play the same turn is swallowed by the one OPT key.
    #[test]
    fn any_played_box_trashes_four_across_hosts_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-028"], false));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        // Opponent pools: 3 dvc + 2 dvc = 5 under-cards.
        g.players[1]
            .battle
            .push(inst(10, &["T-FILL", "T-FILL", "T-FILL", "T-FILL"], false));
        g.players[1]
            .battle
            .push(inst(11, &["T-FILL", "T-FILL", "T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The pool: iid10's 3 under-cards (positions 0..3), iid11's 2 (positions 3..5).
                // Take 3 from iid 10 + 1 from iid 11.
                DecisionKind::ChooseCards { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1, 2, 3]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].trash.len(),
            4,
            "exactly 4 digivolution cards trashed"
        );
        let s10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("10");
        let s11 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("11");
        assert_eq!(s10.stack().len(), 1, "iid 10 lost its 3 under-cards");
        assert_eq!(s11.stack().len(), 2, "iid 11 lost 1 under-card");
        // Second play the same turn: the OPT key is spent — no gate.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("[Once Per Turn] spent — no second offer");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.players[1].trash.len(), 4, "no further trash");
    }

    // The "Then" DNA half: no opponent digivolution cards (the trash half is silent), a hand
    // [GraceNovamon] + a blue Lv.6 (Dianamon) and a red Lv.6 → the pair DNA digivolves.
    #[test]
    fn any_played_box_dna_digivolves_into_gracenovamon() {
        for trash_choice in [None, Some(false), Some(true)] {
            let reg = Registry::new(vec![&CARD, &GRACENOVAMON, &RED6, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 10;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT25-028"], false));
            g.players[0].battle.push(inst(2, &["T-RED6"], false));
            g.players[0].hand = vec!["T-FILL".into(), "T-GRACE".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            if trash_choice.is_some() {
                g.players[1].battle.push(inst(
                    10,
                    &["T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL"],
                    false,
                ));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 15 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::ChooseCards { .. } => {
                        e.answer_choice(Answer::Indices(if trash_choice == Some(true) {
                            vec![0, 1, 2, 3]
                        } else {
                            vec![]
                        }))
                    }
                    // The one DNA window: the hand GraceNovamon + Dianamon + the red Lv.6.
                    DecisionKind::ChooseGrouped {
                        options, groups, ..
                    } => {
                        assert_eq!(
                            e.game().players[1].trash.len(),
                            if trash_choice == Some(true) { 4 } else { 0 }
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(dna_grouped_answer(
                            &options,
                            &groups,
                            "T-GRACE",
                            &["BT25-028", "T-RED6"],
                        ))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Indices(vec![0])),
                };
            }
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-GRACE")),
                "GraceNovamon is in play"
            );
            // Board = the merged GraceNovamon stack + the just-played FILLER trigger card.
            assert_eq!(
                c.players[0].battle.len(),
                2,
                "the two sources merged into one stack (§8-2), the played trigger stays"
            );
            let grace = c.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some("T-GRACE"))
                .expect("grace");
            assert_eq!(
                grace.stack().len(),
                3,
                "both DNA sources sit under the new top (§8-2)"
            );
        }
    }

    // Inherited [When Attacking][OPT] while buried: the opponent's TAMER can be locked.
    #[test]
    fn inherited_locks_an_opponent_tamer_on_attack() {
        let reg = Registry::new(vec![&CARD, &OPPTAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["BT25-028", "T-FILL"], false));
        g.players[1].battle.push(inst(10, &["T-OTAMER"], false));
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        g.players[1].deck = vec!["T-FILL".into(); 2];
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
                other => panic!("unexpected decision {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            has_suspend_lock(c, &reg, 10),
            "the opponent Tamer got the can't-suspend lock"
        );
    }
}
