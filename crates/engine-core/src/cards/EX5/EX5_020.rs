//! EX5-020 Crescemon（クレシェモン） — Digimon / Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Wizard]/[Night Claw].
//! Digivolve: Blue·Red Lv.4: Cost 3 (§4-24 dump row `["blue","red"]` = TWO single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Night Claw]/[Light Fang] trait: Cost 3
//!   ("/" OR → two trait lines).
//! [Effect]
//!   When this card would be played or digivolved into, if you have a Digimon with 3 or more
//!     digivolution cards and the [Night Claw], [Light Fang] or [Galaxy] trait, reduce the play or
//!     digivolution cost by 2.
//!   [On Play][When Digivolving] Until the end of your opponent's turn, 1 of their Digimon can't
//!     suspend.
//! [Inherited]
//!   [Opponent's Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_020::SUSPEND_LOCK_PICK;

/// "you have a Digimon with 3 or more digivolution cards AND the [Night Claw], [Light Fang] or
/// [Galaxy] trait" — a SINGLE of the controller's battle-area Digimon meeting BOTH.
fn has_qualifying_digimon(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        // "3 or more digivolution cards" = cards under the active top.
        i.digivolution_len() >= 3
            && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                crate::card_query::catalog::ex5_020::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::ex5_020::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::ex5_020::TRAIT_EXACT_3.matches(&d)
            })
    })
}

/// `When::WouldBePlayed` (this card, from hand): the flat −2 play-cost reduction.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    if !has_qualifying_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(2)))
}

/// `When::WouldDigivolve` (into this card): the flat −2 digivolution-cost reduction.
fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !has_qualifying_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

/// `[On Play]`/`[When Digivolving]`: 1 of the opponent's Digimon can't suspend until the end of
/// their turn (mandatory pick when a target exists).
fn restrict_one_opp_suspend(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_LOCK_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Restrict {
        iid: target,
        restriction: Restriction::Suspend,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-020",
    name: "クレシェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Blue·Red Lv.4 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Night Claw]/[Light Fang] trait: Cost 3 (OR → 2 lines).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::NIGHT_CLAW],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Until the end of your opponent's turn, 1 of their Digimon can't suspend.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体はレストできない。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝無法休息。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played or digivolved into, if you have a Digimon with 3 or more digivolution cards and the [Night Claw], [Light Fang] or [Galaxy] trait, reduce the play or digivolution cost by 2.",
                "このカードを登場させるときか、このカードに進化するとき、進化元を3枚以上持ち、特徴に「ナイトクロウ」/「ライトファング」/「銀河型」を持つ自分のデジモンがいるなら、支払う登場/進化コスト-2。",
                "使這張卡片登場時、或進化成這張卡片時，若場上存在我方持有進化元卡3張以上、擁有「夜之爪」/「光之牙」/「銀河型」特徵的數碼寶貝，耗費登場/進化消耗值-2。",
                "当将要登场此卡牌时，或将要进化成此卡牌时，若我方场上存在持有3张或更多进化源且拥有“夜之爪”/“光之牙”/“银河型”特征的数码宝贝，则需支付的登场/进化费用-2。",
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
        Effect::incoming_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        }),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| restrict_one_opp_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| restrict_one_opp_suspend(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // A Lv.4 [Night Claw] enabler (needs 3 digivolution cards under it to qualify).
    static NC_LV4: CardDef = CardDef {
        number: "T-NC4",
        name: "NightClawFour",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspend_locked(g: &Game, iid: crate::Iid) -> bool {
        crate::find_instance(g, iid).is_some_and(|(p, ix)| {
            g.players[p].battle[ix]
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Suspend))
        })
    }

    // Data-line shape: no dual-colour AND digivolve line; the two trait lines present.
    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ナイトクロウ"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ライトファング"] && r.cost == 3)
        );
    }

    // [On Play] with a qualifying enabler (≥3 DVC + [Night Claw]): play cost 7 − 2 = 5, and the
    // opponent Digimon gets the can't-suspend lock.
    #[test]
    fn on_play_reduces_cost_and_locks_suspend() {
        let reg = Registry::new(vec![&CARD, &NC_LV4, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "T-NC4"])); // 3 DVC + trait
        g.players[0].hand = vec!["EX5-020".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            0,
            "play cost 7 reduced by 2 → paid 5"
        );
        assert!(suspend_locked(c, 10), "the opponent Digimon can't suspend");
    }

    // No qualifying Digimon (only 2 DVC) → full cost 7, but the suspend-lock still lands.
    #[test]
    fn no_reduction_without_qualifier_still_locks() {
        let reg = Registry::new(vec![&CARD, &NC_LV4, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-NC4"])); // only 2 DVC → not qualifying
        g.players[0].hand = vec!["EX5-020".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            0,
            "no reduction → full cost 7 paid"
        );
        assert!(suspend_locked(c, 10), "the opponent Digimon can't suspend");
    }

    // A trait-less Blue Lv.4 body: it matches ONLY the printed Blue Lv.4 line, so the digivolve
    // asks no line-choice question of its own.
    static PLAIN_LV4: CardDef = CardDef {
        number: "T-PL4",
        name: "PlainFour",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[1] (WouldDigivolve −2) and effect[3] ([When Digivolving] suspend lock) in one run:
    // with a qualifying enabler in play the Lv.4 → Crescemon digivolution costs 3 − 2 = 1, and the
    // opponent's Digimon is locked out of suspending.
    #[test]
    fn when_digivolving_reduces_cost_and_locks_suspend() {
        let reg = Registry::new(vec![&CARD, &NC_LV4, &PLAIN_LV4, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "T-NC4"])); // 3 DVC + trait = qualifier
        g.players[0].battle.push(inst(2, &["T-PL4"])); // the digivolve source
        g.players[0].hand = vec!["EX5-020".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX5-020"),
            "digivolved into Crescemon"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 1,
            "digivolution cost 3 reduced by 2 → paid 1"
        );
        assert!(suspend_locked(c, 10), "the opponent Digimon can't suspend");
    }

    // Without the qualifier the same digivolution pays the printed 3 — the reducer is what moved
    // the number, not the digivolution itself.
    #[test]
    fn when_digivolving_without_qualifier_pays_full_cost() {
        let reg = Registry::new(vec![&CARD, &NC_LV4, &PLAIN_LV4, &FILL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-PL4"]));
        g.players[0].hand = vec!["EX5-020".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Iids(vec![10])],
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            5 - 3,
            "no qualifier → the printed cost 3"
        );
    }

    // Inherited [Opponent's Turn] +2000 DP (and OFF on your turn).
    #[test]
    fn inherited_opponent_turn_dp() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-020", "T-FILL"])); // Crescemon buried under a Lv.3 top
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 2000,
            "[Opponent's Turn] +2000"
        );
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no boost on your turn"
        );
    }
}
