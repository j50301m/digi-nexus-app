//! EX5-012 Flaremon（フレアモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Beastkin]·[Light Fang].
//! Digivolve: colors red·blue; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕特徴に「ライトファング」/「ナイトクロウ」を持つLv.4:コスト3
//! このカードを登場させるときか、このカードに進化するとき、進化元を3枚以上持ち、特徴に「ライトファング」/「ナイトクロウ」/「銀河型」を持つ自分のデジモンがいるなら、支払う登場/進化コスト-2。【登場時】【進化時】DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】このデジモンをDP+2000。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_012::DELETE_PICK;

/// "you have a Digimon with 3 or more digivolution cards AND the [Light Fang], [Night Claw] or
/// [Galaxy] trait" — a SINGLE of the controller's battle-area Digimon meeting BOTH.
fn has_qualifying_digimon(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        // "3 or more digivolution cards" = cards under the active top.
        i.digivolution_len() >= 3
            && top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| {
                crate::card_query::catalog::ex5_012::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::ex5_012::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::ex5_012::TRAIT_EXACT_3.matches(&d)
            })
    })
}

/// `When::WouldBePlayed` (this card, from hand): the flat −2 play-cost reduction when a qualifying
/// Digimon is in play.
fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    if !has_qualifying_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(2)))
}

/// `When::WouldDigivolve` (into this card): the flat −2 digivolution-cost reduction when a
/// qualifying Digimon is in play.
fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    if !has_qualifying_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(2)))
}

/// `[On Play]`/`[When Digivolving]`: delete 1 of the opponent's Digimon with 5000 DP or less.
fn delete_small_opponent(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-012",
    name: "フレアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Red·Blue Lv.4 cost 3" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Light Fang]/[Night Claw] trait: Cost 3 (OR → 2 lines).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::LIGHT_FANG],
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
                "[On Play][When Digivolving] Delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【登場時】【進化時】DP5000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值5000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played or digivolved into, if you have a Digimon with 3 or more digivolution cards and the [Light Fang], [Night Claw] or [Galaxy] trait, reduce the play or digivolution cost by 2.",
                "このカードを登場させるときか、このカードに進化するとき、進化元を3枚以上持ち、特徴に「ライトファング」/「ナイトクロウ」/「銀河型」を持つ自分のデジモンがいるなら、支払う登場/進化コスト-2。",
                "使這張卡片登場時、或進化成這張卡片時，若場上存在我方持有進化元卡3張以上、擁有「光之牙」/「夜之爪」/「銀河型」特徵的數碼寶貝，耗費登場/進化消耗值-2。",
                "当将要登场此卡牌时，或将要进化成此卡牌时，若我方场上存在持有3张或更多进化源且拥有“光之牙”/“夜之爪”/“银河型”特征的数码宝贝，则需支付的登场/进化费用-2。",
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
                run: |ctx| delete_small_opponent(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_small_opponent(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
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
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 [Light Fang] Digimon with 3 digivolution cards under it = the qualifying enabler.
    static LF_LV4: CardDef = CardDef {
        number: "T-LF4",
        name: "LightFangFour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    // A Lv.4 top with no relevant trait — not an enabler even with 3 DVC.
    static PLAIN_LV4: CardDef = CardDef {
        number: "T-PL4",
        name: "PlainFour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_SMALL: CardDef = CardDef {
        number: "T-FSM",
        name: "FoeSmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(4) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ライトファング"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["ナイトクロウ"] && r.cost == 3)
        );
    }

    // WouldBePlayed: with a qualifying Lv.4 [Light Fang] (3 DVC) in play, playing Flaremon costs
    // 7 − 2 = 5. Also deletes the small opponent Digimon on play.
    #[test]
    fn would_be_played_reduces_by_2_when_qualifying() {
        let reg = Registry::new(vec![&CARD, &LF_LV4, &FILL, &FOE_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5; // p0 has 5 memory to spend
        g.next_iid = 40;
        // A Lv.4 [Light Fang] with 3 digivolution cards under it (stack len 4).
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "T-LF4"]));
        g.players[0].hand = vec!["EX5-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FSM"])); // [On Play] delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX5-012")),
            "Flaremon was played"
        );
        // 5 − (7 − 2) = 0.
        assert_eq!(
            crate::memory_from(c, 0),
            0,
            "play cost 7 reduced by 2 → paid 5"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Play] deleted the ≤5000 opponent"
        );
    }

    // No qualifying Digimon (only 2 DVC) → no reduction: Flaremon costs the full 7.
    #[test]
    fn no_reduction_without_qualifying_digimon() {
        let reg = Registry::new(vec![&CARD, &LF_LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 40;
        // Only 2 digivolution cards under the [Light Fang] top (stack len 3) → not qualifying.
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-LF4"]));
        g.players[0].hand = vec!["EX5-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            0,
            "no reduction → full cost 7 paid (7 − 7 = 0)"
        );
    }

    // A qualifying Digimon needs BOTH ≥3 DVC AND the trait: 3 DVC under a non-trait top ⇒ no reduction.
    #[test]
    fn trait_required_not_just_dvc_count() {
        let reg = Registry::new(vec![&CARD, &PLAIN_LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "T-PL4"])); // 3 DVC, no trait
        g.players[0].hand = vec!["EX5-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            0,
            "no [Light Fang]/[Night Claw]/[Galaxy] → full cost 7"
        );
    }

    // WouldDigivolve: digivolving a Lv.4 into Flaremon with a qualifying Digimon in play pays 3 − 2 = 1.
    #[test]
    fn would_digivolve_reduces_by_2() {
        let reg = Registry::new(vec![&CARD, &LF_LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        // The qualifying enabler: a [Light Fang] Lv.4 with 3 DVC.
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "T-LF4"]));
        // The Lv.4 red source we digivolve into Flaremon (uses the Red Lv.4 cost-3 line).
        g.players[0].battle.push(inst(2, &["T-LF4"]));
        g.players[0].hand = vec!["EX5-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Red") && labels[1].en.contains("Light Fang"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.stack_top().map(String::as_str) == Some("EX5-012")),
            "digivolved into Flaremon"
        );
        // 5 − (3 − 2) = 4 (the §8-1-3 draw bonus doesn't touch memory).
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "digivolution cost 3 reduced by 2 → paid 1"
        );
    }

    // [When Digivolving] (effect index 3): the ≤5000 delete off a real digivolution. The Lv.4 source
    // is trait-less, so it matches only the printed Red Lv.4 line (no line choice) and nothing on the
    // board qualifies for the −2, keeping the cost assertion on the printed 3.
    #[test]
    fn when_digivolving_deletes_small_opponent() {
        let reg = Registry::new(vec![&CARD, &PLAIN_LV4, &FILL, &FOE_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-PL4"]));
        g.players[0].hand = vec!["EX5-012".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FSM"])); // 5000 DP → in range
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
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] deleted the ≤5000 opponent"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 3,
            "the full Red Lv.4 cost 3 was paid (nothing qualified for the −2)"
        );
    }

    // Inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_your_turn_dp() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-012", "T-FILL"])); // Flaremon buried under a Lv.3 top
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000 + 2000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000 + 2000,
            "[Your Turn] +2000"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no boost on the opponent's turn"
        );
    }
}
