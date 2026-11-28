//! BT10-016 Jesmon (X Antibody)（ジエスモンX抗体） — Red Digimon, Lv.6, DP 11000, play cost 12, Mega,
//! [Holy Warrior]/[Royal Knight]/[X-Antibody], Data.
//! Digivolve: Red Lv.5: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [Jesmon]
//!         ＜Piercing＞
//!         [When Digivolving] You may play 1 Digimon card with [Sistermon] in its name from your hand
//!           or trash without paying its play cost. Then, if [Jesmon] is in this Digimon's
//!           digivolution cards or you have a Digimon with [Sistermon] in its name in play, until the
//!           end of your opponent's turn, all of your Digimon may also attack unsuspended Digimon and
//!           get +2000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1944, Q1945, §2-3-1.

use crate::card_query::catalog::bt10_016 as query;
use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let first = pick_free_play_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |argument_0| {
        sistermon_digimon(
            &argument_0,
            &crate::card_query::catalog::bt10_016::NAME_CONTAINS_2,
        )
    })?;
    if let Some(op) = first {
        return Ok(Outcome::then_sequence(vec![op], move |ctx, _| {
            grant_after_play(ctx, me)
        }));
    }
    grant_after_play(ctx, me)
}

fn grant_after_play(ctx: &Ctx, me: Iid) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let jesmon_under = ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_JESMON.matches(&d))
    });
    let sistermon_in_play = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_2))
        });
    if jesmon_under || sistermon_in_play {
        // M12: board-wide aura — +2000 DP AND "may attack unsuspended Digimon" until opp turn end.
        ops.push(Op::AddTimedAura {
            suspended: None,
            recipient: None,
            controller: p,
            dp: 2000,
            keyword: None,
            requires_keyword: None,
            attack_unsuspended_scope: Some(AttackUnsuspendedScope::Any),
            restriction: None,
            max_digivolution_cards: None,
            min_level: None,
            max_level: None,
            required_trait: None,
            effect: None,
            side: AuraSide::Own,
            duration: until_their_turn_end(ctx),
            immunity: None,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-016",
    name: "ジエスモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Jesmon] (bare name, cost 0).
        DigivolveReq {
            name_exact: Some("ジエスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    properties: &[Property::Piercing],
    effect_texts: &[EffectText {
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
            "[When Digivolving] You may play 1 Digimon card with [Sistermon] in its name from your hand or trash without paying its play cost. Then, if [Jesmon] is in this Digimon's digivolution cards or you have a Digimon with [Sistermon] in its name in play, until the end of your opponent's turn, all of your Digimon may also attack unsuspended Digimon and get +2000 DP.",
            "【進化時】自分の手札かトラッシュから、名称に「シスタモン」を含むデジモンカード1枚をコストを支払わずに登場できる。その後、このデジモンの進化元に「ジエスモン」があるか、名称に「シスタモン」を含む自分のデジモンがいるとき、次の相手のターン終了まで、自分のデジモン全てはアクティブ状態のデジモンにもアタックでき、DP+2000。",
            "【進化時】從我方的手牌或廢卡區中，1張名稱包含「修女獸」的數碼寶貝卡不需耗費消耗值即可登場。之後，此數碼寶貝的進化元中有「傑斯獸」、或場上存在我方名稱包含「修女獸」的數碼寶貝時，在下一個對方回合結束前，我方全體數碼寶貝也可攻擊活動狀態的數碼寶貝，DP值+2000。",
            "【进化时】可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“修女兽”的数码宝贝卡牌。此后，当此数码宝贝的进化源中存在“杰斯兽”或我方场上存在名称中包含“修女兽”的数码宝贝时，直到下个对方的回合结束为止，我方的所有数码宝贝也可以攻击对方处于活跃状态的数码宝贝，且DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static JESMON: CardDef = CardDef {
        number: "T-JES",
        name: "ジエスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static SISTERMON: CardDef = CardDef {
        number: "T-SIS",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::HOLY_WARRIOR],
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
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

    // Digivolving from [Jesmon] (special line, cost 0): play a [Sistermon] from hand free, and since
    // [Jesmon] is now in the digivolution cards, grant the board-wide +2000 / attack-unsuspended aura.
    #[test]
    fn digivolve_plays_sistermon_and_grants_aura() {
        let reg = Registry::new(vec![&CARD, &JESMON, &SISTERMON, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        // A [Jesmon] on the field to digivolve into Jesmon (X Antibody) (becomes its dv card).
        g.players[0].battle.push(inst(1, &["T-JES"]));
        // Another friendly Digimon to receive the board-wide +2000.
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        g.players[0].hand = vec!["BT10-016".into(), "T-SIS".into()];
        g.players[0].deck = vec!["T-ALLY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // both digivolve lines match (printed + name_exact) → cheapest line (cost 0).
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play the Sistermon
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Jesmon (X Antibody) is the new top of iid 1.
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT10-016")
        );
        // The Sistermon entered the field.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|x| x.as_str()) == Some("T-SIS")),
            "Sistermon played"
        );
        // Board-wide aura: the ally (iid 2) gets +2000, and Jesmon X itself gets +2000 (Q1944 once).
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000 + 2000,
            "ally +2000 from the aura"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000 + 2000,
            "Jesmon X +2000 (once, not +4000)"
        );
    }

    // Without [Jesmon] under and no [Sistermon] in play (and none played), no aura is granted.
    #[test]
    fn no_condition_no_aura() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        // Source is a plain Lv.5 (not [Jesmon]); no Sistermon anywhere.
        static SRC: CardDef = CardDef {
            number: "T-SRC",
            name: "Sourcemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC, &ALLY]);
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].battle.push(inst(2, &["T-ALLY"]));
        g.players[0].hand = vec!["BT10-016".into()];
        g.players[0].deck = vec!["T-ALLY".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // decline any "you may"
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000,
            "no aura → ally unchanged"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            11000,
            "no aura → Jesmon X unchanged"
        );
    }
    #[test]
    fn plain_source_sistermon_success_decline_and_blocked_play() {
        static SOURCE: CardDef = CardDef {
            number: "T-PLAIN-SOURCE",
            name: "Plain source",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &SISTERMON]);
        for (accept, blocked) in [(true, false), (false, false), (true, true)] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 6;
            game.next_iid = 20;
            game.players[0].battle.push(inst(1, &[SOURCE.number]));
            game.players[0].hand = vec![
                CARD.number.into(),
                SISTERMON.number.into(),
                SISTERMON.number.into(),
            ];
            if blocked {
                game.cant_play_digimon_by_effect = Some(0);
            }
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert!(
                crate::legal_actions(&game, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &reg);
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            assert!(matches!(
                engine.decision().unwrap().kind,
                DecisionKind::ChooseCards { min: 0, max: 1, .. }
            ));
            let result =
                engine.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
            assert_eq!(result, StepResult::Idle);
            let played = accept && !blocked;
            assert_eq!(
                engine.committed().players[0].battle.len(),
                1 + usize::from(played)
            );
            assert_eq!(
                crate::effective_dp(engine.committed(), &reg, 1),
                11000 + if played { 2000 } else { 0 }
            );
            if played {
                let sister = engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid != 1)
                    .unwrap();
                assert_eq!(
                    crate::effective_dp(engine.committed(), &reg, sister.iid),
                    7000,
                    "the just-played recipient is included"
                );
                let later = Action::PlayFromHand { player: 0, idx: 0 };
                assert!(
                    crate::legal_actions(engine.committed(), &reg)
                        .expect("board query settles")
                        .contains(&later)
                );
                assert_eq!(engine.act(later), StepResult::Idle);
                assert_eq!(engine.committed().players[0].battle.len(), 3);
                for ally in &engine.committed().players[0].battle {
                    if ally.iid != 1 {
                        assert_eq!(
                            crate::effective_dp(engine.committed(), &reg, ally.iid),
                            7000,
                            "the timed aura also covers a later normal play"
                        );
                    }
                }
            }
        }
    }
}
