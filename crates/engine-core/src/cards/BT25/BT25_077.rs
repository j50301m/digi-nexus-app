//! BT25-077 Bacchusmon（バッカスモン） — Digimon / Black·Green / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Black·Green Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[TS] trait: Cost 3
//! [Effect]
//!   When this card would be played, if there are 12 or more levels' total worth of Digimon,
//!     reduce the cost by 5.
//!   [On Play] [When Digivolving] You may play 1 [TS] trait Digimon card with 6000 DP or less
//!     from your hand without paying the cost.
//!   [All Turns] [Once Per Turn] When any Digimon are played or digivolve, you may suspend 1
//!     Digimon. Then, if played or digivolved by an effect, delete 1 of your opponent's lowest
//!     DP Digimon.
//! [Inherited] (none) / [Security] (none)
//! Q&A: Q6375 — the [All Turns] effect also triggers on this card's own play or digivolution.
//! Q6376 — the effect can activate when every Digimon is suspended.
//! Q6377 — an activation consumes the once-per-turn allowance for all later causes.
//! Q6378 — an effect-driven play or digivolution makes the deletion mandatory.
//! Q6946 — declining suspension on a non-effect arrival does not consume the allowance;
//! an effect-driven arrival consumes it even when the suspension is declined.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_077::DELETE_LOWEST_PICK;
use crate::decision::prompt::catalog::bt25_077::PLAY_GATE;
use crate::decision::prompt::catalog::bt25_077::PLAY_PICK;
use crate::decision::prompt::catalog::bt25_077::SUSPEND_PICK;

/// `When::WouldBePlayed` self window: Σ field-Digimon levels (both sides) ≥ 12 → cost − 5.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT25-077" {
        return Ok(Outcome::Nothing);
    }
    let total: CardNumber<i32> = ctx
        .all_digimons(Filter::any_digimon())
        .into_iter()
        .map(|iid| ctx.level(&iid))
        .filter(CardNumber::exists)
        .sum();
    if !total.at_least(12) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// A [TS] trait Digimon card with printed DP ≤ 6000.
fn ts_le6000_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.dp().matches(|dp| dp <= 6000)
        && crate::card_query::catalog::bt25_077::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: you may play 1 ≤6000 DP [TS] Digimon card from hand free.
fn free_play_ts(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(ts_le6000_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j).cloned())
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: ctx.controller,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::AnyPlayedOrAnyDigivolved`: optional suspend, then the mandatory
/// by-effect delete rider (Q6375–Q6378).
fn any_played_or_digivolved(ctx: &Ctx) -> RunResult {
    // The A4 provenance flag on the JUST-fired event (play or digivolve, either player).
    let by_effect = match ctx.event.clone() {
        Event::CardsPlayed { .. } => ctx.event.effect_plays().next().is_some(),
        Event::Digivolved { by_effect, .. } => by_effect,
        _ => return Ok(Outcome::Nothing),
    };
    // "you may suspend 1 Digimon" — either side (ja デジモン1体, no owner), unsuspended only
    // (Q6376: no candidate ≠ no activation).
    let cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
    let suspend = if !cands.is_empty() {
        ctx.pick_from_iids_prompt(cands, 0, 1, &SUSPEND_PICK)?
            .first()
            .map(|s| Op::Suspend { iid: s.clone() })
    } else {
        None
    };
    if !by_effect {
        // Non-effect trigger: fully optional — declining everything = not activated (the OPT
        // key survives, the §15-14 optional-decline rule); Q6377 bites only on genuine activation.
        return Ok(suspend.map_or(Outcome::Nothing, |op| Outcome::Sequence(vec![op])));
    }
    // The by-effect activation is mandatory (Q6378) — even with nothing to do the box activates
    // and the one OPT key burns (`Ops(vec![])` bumps the §15-14-1 count).
    match suspend {
        Some(op) => Ok(Outcome::then_sequence(vec![op], |ctx, _applied| {
            delete_lowest_dp(ctx)
        })),
        None => delete_lowest_dp(ctx),
    }
}

/// Q6378: the rider is MANDATORY — "delete 1 of your opponent's lowest DP Digimon" (live
/// effective-DP minimum on the board the suspend left, §15-8-3-7; tie → pick).
fn delete_lowest_dp(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    let dp_of = |iid: Iid| ctx.game.dp(ctx.registry, &iid);
    let min_dp = CardNumber::lowest(pool.iter().map(|iid| dp_of(iid.clone())));
    if !min_dp.exists() {
        return Ok(Outcome::Sequence(Vec::new()));
    }
    let lowest: Vec<Iid> = pool
        .into_iter()
        .filter(|iid| dp_of(iid.clone()) == min_dp)
        .collect();
    Ok(Outcome::Sequence(
        ctx.pick_from_iids_prompt(lowest, 1, 1, &DELETE_LOWEST_PICK)?
            .first()
            .map(|target| {
                vec![Op::Delete {
                    iid: target.clone(),
                }]
            })
            .unwrap_or_default(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-077",
    name: "バッカスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Black·Green line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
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
                "[On Play] [When Digivolving] You may play 1 [TS] trait Digimon card with 6000 DP or less from your hand without paying the cost.",
                "【登場時】【進化時】自分の手札から、特徴「TS」を持つDP6000以下のデジモンカード1枚をコストを支払わず登場できる。",
                "【登場時】【進化時】從我方手牌中，1張擁有「TS」特徵DP值6000以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】可以从我方的手牌中，不支付费用登场1张拥有“TS”特征且DP不高于6000的数码宝贝卡牌。",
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
                "[All Turns] [Once Per Turn] When any Digimon are played or digivolve, you may suspend 1 Digimon. Then, if played or digivolved by an effect, delete 1 of your opponent's lowest DP Digimon.",
                "【お互いのターン】[ターン1回]デジモンが登場/進化したとき、デジモン1体をレストできる。その後、効果で登場/進化していたなら、最もDPの低い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］數碼寶貝登場/進化時，可使1隻數碼寶貝休息。之後，若以此效果登場/進化，消滅對方1隻DP值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当数码宝贝登场/进化时，可以将1只数码宝贝转换为休息状态。此后，若是通过效果登场/进化，则消灭对方1只DP最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there are 12 or more levels' total worth of Digimon, reduce the cost by 5.",
                "このカードが登場するとき、デジモンのLv.合計が12以上なら、支払うコスト-5。",
                "這張卡片登場時，若數碼寶貝的Lv.合計12以上，耗費的消耗值-5。",
                "当此卡牌将要登场时，若数码宝贝的Lv.数值合计为12或更高，则需支付的费用-5。",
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
                run: |ctx| free_play_ts(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_play_ts(ctx),
            },
        ),
        Effect::new(
            When::AnyPlayedOrAnyDigivolved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| any_played_or_digivolved(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≤6000 DP [TS] hand card (the free-play candidate).
    static TS6K: CardDef = CardDef {
        number: "T-TS6K",
        name: "Tssixkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A [TS] card OVER the DP line — never offered.
    static TS7K: CardDef = CardDef {
        number: "T-TS7K",
        name: "Tssevenkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static L6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static STRONG: CardDef = CardDef {
        number: "T-STRG",
        name: "Strongmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A P0 [Main] Tamer that effect-plays P0's own trash card 0 for free (a by-effect play).
    static REVIVER: CardDef = CardDef {
        number: "T-REV",
        name: "リバイブモン",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: ctx.controller,
                            zone: Zone::Trash,
                            index: 0,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 14;
        g.next_iid = 40;
        g
    }

    // WouldBePlayed: 6 + 6 = 12 total levels (both sides count) → 12 − 5 = 7 paid. The on-play
    // free-play then offers ONLY the ≤6000 DP [TS] card — and since that free play is an
    // EFFECT play, the [All Turns] box's by-effect rider (Q6375/Q6378) mandatorily deletes the
    // opponent's lowest-DP Digimon.
    #[test]
    fn reduced_play_with_12_levels_and_free_ts_play() {
        let reg = Registry::new(vec![&CARD, &TS6K, &TS7K, &L6, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-L6"], false));
        g.players[1].battle.push(inst(10, &["T-L6"], false));
        g.players[0].hand = vec!["BT25-077".into(), "T-TS7K".into(), "T-TS6K".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_rider = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    // Accept the free play, decline the [All Turns] suspends.
                    let yes = label.as_ref() == Some(&PLAY_GATE);
                    e.answer_choice(Answer::Bool(yes))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-TS6K".to_string()],
                        "only the ≤6000 DP [TS] Digimon is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The effect-play of T-TS6K fired the by-effect rider: the mandatory
                    // lowest-DP delete (the opponent's lone L6).
                    assert_eq!(label.as_ref(), Some(DELETE_LOWEST_PICK.text()));
                    assert_eq!(options, vec![10]);
                    saw_rider = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 14 - 7, "12 total levels → cost reduced by 5");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TS6K")),
            "the [TS] card was played for free"
        );
        assert!(
            saw_rider,
            "the effect play fired the mandatory by-effect rider"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's lowest-DP Digimon was deleted by the rider"
        );
    }

    // [When Digivolving] (effect index 2): digivolving into Bacchusmon also free-plays a ≤6000
    // DP [TS] hand card.
    #[test]
    fn when_digivolving_offers_free_ts_play() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &TS6K, &TS7K]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT25-077".into(), "T-TS7K".into(), "T-TS6K".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0]),
                Answer::Iids(vec![]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.used_counts().len(),
            1,
            "the derived mandatory rider used the shared OPT"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TS6K")),
            "the [TS] card was played for free"
        );
    }

    // Below 12 total levels → the full 12 is paid.
    #[test]
    fn no_reduction_below_12_levels() {
        let reg = Registry::new(vec![&CARD, &L6, &FILL]);
        let mut g = base();
        g.players[1].battle.push(inst(10, &["T-L6"], false)); // 6 < 12
        g.players[0].hand = vec!["BT25-077".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { min: 0, .. }
            ));
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(c.memory, 14 - 12, "no reduction");
    }

    // [All Turns][OPT] on a NORMAL play: the suspend is offered (Q6375 — the arriving Digimon
    // included among candidates); activating burns the ONE key (Q6377) — a second play the same
    // turn is silent.
    #[test]
    fn normal_play_offers_suspend_and_burns_the_one_opt_key() {
        let reg = Registry::new(vec![&CARD, &WEAK, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-077"], false));
        g.players[0].hand = vec!["T-WEAK".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no delete on a non-effect play"
        );
        // Second play the same turn: Q6377 — the key is spent, no offer.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("[Once Per Turn] spent — no second offer");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
    }

    // Declining a non-effect activation does NOT burn the key: a later BY-EFFECT play the same
    // turn still activates and its rider delete is MANDATORY (Q6378) — the opponent's lowest
    // effective-DP Digimon dies with no yes/no about it.
    #[test]
    fn by_effect_play_forces_the_lowest_dp_delete() {
        let reg = Registry::new(vec![&CARD, &WEAK, &STRONG, &REVIVER, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-077"], false));
        g.players[0].battle.push(inst(2, &["T-REV"], false));
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-WEAK"], false)); // DP 2000 — the lowest
        g.players[1].battle.push(inst(11, &["T-STRG"], false)); // DP 5000
        let mut e = Engine::new(g, &reg);
        // (a) a normal hand play, suspend DECLINED → not activated, the key survives.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        // (b) the Tamer effect-plays from the trash → by_effect = true: the suspend gate comes
        // (declined), then the MANDATORY lowest-DP delete pick (only iid 10 offered).
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_delete_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the suspend
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(label.as_ref(), Some(DELETE_LOWEST_PICK.text()));
                    assert_eq!(options, vec![10], "only the lowest-DP Digimon is offered");
                    saw_delete_pick = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_delete_pick,
            "Q6378: the by-effect rider delete is mandatory"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP one survived"
        );
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(5) && r.cost == 3)
        );
        assert!(ts_le6000_digimon(LiveCard::loose(&TS6K)));
        assert!(
            !ts_le6000_digimon(LiveCard::loose(&TS7K)),
            "7000 DP is over the line"
        );
        assert!(!ts_le6000_digimon(LiveCard::loose(&FILL)), "no [TS] trait");
    }

    // "delete 1 of your opponent's lowest DP Digimon" reads the DP after the suspend: a Digimon
    // that gains DP while suspended stops being the lowest once the first half suspends it.
    #[test]
    fn lowest_dp_is_read_after_the_suspend() {
        static SUSPENDED_BUFF: CardDef = CardDef {
            number: "T-SBUF",
            name: "Restbuffmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|pctx| {
                    if pctx
                        .game
                        .instance(pctx.self_iid.as_ref().unwrap())
                        .is_some_and(|i| i.suspended())
                    {
                        vec![Modifier::Dp(4000)]
                    } else {
                        Vec::new()
                    }
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &STRONG, &SUSPENDED_BUFF, &REVIVER, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-077"], false));
        g.players[0].battle.push(inst(2, &["T-REV"], false));
        g.players[0].trash = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-SBUF"], false)); // 3000 now, 7000 once suspended
        g.players[1].battle.push(inst(11, &["T-STRG"], false)); // 5000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut saw_delete_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let label = e.decision().and_then(|d| d.prompt.label.clone());
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend the 3000
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&SUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&DELETE_LOWEST_PICK) =>
                {
                    assert_eq!(
                        options,
                        vec![11],
                        "after the suspend the 5000 is the lowest"
                    );
                    saw_delete_pick = true;
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_delete_pick);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended)
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the real lowest was deleted"
        );
    }
}
