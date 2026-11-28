//! ST21-04 Zudomon（ズドモン） — Blue Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Sea Beast]/[ADVENTURE], Vaccine, rarity U.
//! Digivolve: (a) [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3
//!            (b) Blue Lv.4: Cost 3
//! Effect: [On Play] [When Digivolving] For every 2 colors your Tamers have, trash any 1 of your
//!         opponent's Digimon's digivolution cards. Then, return 1 of their Digimon with 1 or
//!         fewer digivolution cards to the hand.
//!         [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of
//!         them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn.
//!         Then, 1 of your Digimon may attack.
//! Inherited: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!            Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_04::BOUNCE_PICK;
use crate::decision::prompt::catalog::st21_04::TRASH_TARGET;

/// How many §4-3-2 digivolution cards `iid` has. `0` for an unknown iid.
fn under_count(game: Board<'_>, iid: Iid) -> usize {
    game.instance(&iid)
        .map_or(0, |inst| inst.digivolution_len())
}

fn scaled_under_trash_then_bounce(ctx: &Ctx) -> RunResult {
    // Snapshot before any op applies (pure model): distinct colours across ALL your battle
    // Tamers — UNfiltered "your Tamers" (no [ADVENTURE] condition here), 1 trash per 2.
    let n = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true) / 2;
    let mut ops = Vec::new();
    if n > 0 {
        // JA: ONE target Digimon, then pick which of ITS under-cards go (§1-3-2 do-what-you-can).
        // Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
        let cands: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .collect();
        if !cands.is_empty() {
            let chosen = ctx.pick_from_iids_prompt(cands, 1, 1, &TRASH_TARGET)?;
            if let Some(target) = chosen.first().cloned() {
                // "for every 2 colors … trash 1", capped by the engine at what the target has
                // (do-what-you-can); the pick covers the whole pile, face-down cards included.
                ops.push(Op::TrashChosenDigivolution {
                    iid: target,
                    count: Declared::Fixed(u8::try_from(n).unwrap_or(u8::MAX)),
                    digiburst: false,
                    selected: None,
                });
            }
        }
    }
    if ops.is_empty() {
        // Nothing trashed: the bounce is judged on the board as it stands.
        return then_bounce_one_or_fewer(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_bounce_one_or_fewer(ctx)
    }))
}

/// "Then, return 1 of their Digimon with 1 or fewer digivolution cards to the hand." —
/// unconditional (it runs even when N = 0) and mandatory (an empty pool skips it); the counts are
/// read on the board AFTER the trash (§15-8-3-7), so a target the trash really thinned qualifies
/// and one whose trash was blocked keeps its cards.
fn then_bounce_one_or_fewer(ctx: &Ctx) -> RunResult {
    let bounce_cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| under_count(ctx.game, iid.clone()) <= 1)
        .collect();
    if bounce_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(bounce_cands, 1, 1, &BOUNCE_PICK)?
            .first()
        {
            Some(target) => Outcome::Sequence(vec![Op::ReturnToHand {
                iid: target.clone(),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST21-04",
    name: "ズドモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::SEA_BEAST, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] For every 2 colors your Tamers have, trash any 1 of your opponent's Digimon's digivolution cards. Then, return 1 of their Digimon with 1 or fewer digivolution cards to the hand.",
                "【登場時】【進化時】相手のデジモン1体の進化元を自分のテイマーの色2色ごとに、選んで1枚破棄する。その後、進化元枚数が1枚以下の相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】我方馴獸師每有2種顏色，選擇並廢除1張對方1隻數碼寶貝的進化元卡。之後，將對方1隻進化元卡張數在1張以下的數碼寶貝放回手牌。",
                "【登场时】【进化时】选择对方的1只数码宝贝，我方的驯兽师每有2种颜色，丢弃其1张进化源。此后，将对方1只进化源张数不多于1张的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「アドベンチャー」を持つなら、ターン終了まで、自分のデジモン1体は≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「大冒險」特徵，在回合結束前，我方1隻數碼寶貝獲得《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“大冒险”特征，则直到回合结束为止，我方的1只数码宝贝获得《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| scaled_under_trash_then_bounce(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| scaled_under_trash_then_bounce(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    adventure_ally_alliance_then_attack(
                        ctx,
                        &crate::card_query::catalog::st21_04::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    persistent: &[INHERITED_ALLIANCE],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Two-colour Tamers WITHOUT the [ADVENTURE] trait — proves the count is the UNfiltered
    // "your Tamers" (4 distinct colours → N = 2), unlike ST20-09's [ADVENTURE]-scoped count.
    static TAMER_RG: CardDef = CardDef {
        number: "T-TRG",
        name: "Tamer RG",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TAMER_YB: CardDef = CardDef {
        number: "T-TYB",
        name: "Tamer YB",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Black],
        play_cost: CardNumber::new(2),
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
    // Distinct under-cards so the tests can verify WHICH picked positions were trashed.
    static UA: CardDef = CardDef {
        number: "T-UA",
        name: "Undermon A",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UB: CardDef = CardDef {
        number: "T-UB",
        name: "Undermon B",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UC: CardDef = CardDef {
        number: "T-UC",
        name: "Undermon C",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A cheap [ADVENTURE] Digimon to trigger the shared box by being played.
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &TAMER_RG, &TAMER_YB, &FOE, &UA, &UB, &UC, &ADV3,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // 4 Tamer colours → N = 2: ONE target Digimon (the only one with digivolution cards) loses
    // the 2 chosen under-cards; the unconditional "Then" then bounces a 0-under Digimon.
    #[test]
    fn four_colors_trash_two_unders_of_one_target_then_bounce() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(2, &["T-TRG"]), inst(3, &["T-TYB"])];
        g.players[0].hand = vec!["ST21-04".into()];
        g.players[1].battle = vec![
            inst(9, &["T-UA", "T-UB", "T-FOE"]), // 2 digivolution cards
            inst(8, &["T-FOE"]),                 // 0 digivolution cards
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut target_options: Option<Vec<crate::Iid>> = None;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&TRASH_TARGET) =>
                {
                    target_options = Some(options);
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                // The engine-built pick over the chosen Digimon's digivolution cards.
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!((min, max), (2, 2), "exactly N = 2 under-cards to pick");
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&BOUNCE_PICK) => {
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(
            target_options,
            Some(vec![9, 8]),
            "the bare Digimon is a trash target too (Q2007)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-FOE".to_string()]),
            "both chosen under-cards left; the top stays"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UA")
                && c.players[1].trash.iter().any(|x| x == "T-UB"),
            "the picked digivolution cards were trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the 0-under Digimon was returned to the hand"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-FOE"));
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same scaled-trash-then-bounce
    // body on the digivolve trigger (a plain Blue Lv.4 base matches only the printed line).
    #[test]
    fn when_digivolving_trashes_unders_then_bounces() {
        static B4: CardDef = CardDef {
            number: "T-B4",
            name: "Blue4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &TAMER_RG, &TAMER_YB, &FOE, &UA, &UB, &UC, &ADV3, &B4,
        ]);
        let mut g = base_game();
        g.players[0].battle = vec![
            inst(1, &["T-B4"]),
            inst(2, &["T-TRG"]),
            inst(3, &["T-TYB"]), // 4 Tamer colours → N = 2
        ];
        g.players[0].hand = vec!["ST21-04".into()];
        g.players[0].deck = vec!["T-B4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle = vec![
            inst(9, &["T-UA", "T-UB", "T-FOE"]), // 2 digivolution cards
            inst(8, &["T-FOE"]),                 // 0 digivolution cards → the bounce target
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&TRASH_TARGET) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&BOUNCE_PICK) => {
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle, "the activation resolved");
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 9)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-FOE".to_string()]),
            "both chosen under-cards left; the top stays"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the 0-under Digimon was returned to the hand"
        );
        assert_eq!(c.memory, 10 - 3, "the printed Blue Lv.4 line cost 3");
    }

    // C-2 prediction trap: the trash target sits at 3 under-cards; trashing 2 leaves 1 → it IS
    // a bounce candidate (predicted count), while a live-2-under Digimon is NOT.
    #[test]
    fn c2_trash_target_with_three_unders_becomes_bounce_candidate() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(2, &["T-TRG"]), inst(3, &["T-TYB"])];
        g.players[0].hand = vec!["ST21-04".into()];
        g.players[1].battle = vec![
            inst(9, &["T-UA", "T-UB", "T-UC", "T-FOE"]), // 3 unders → 1 after the trash
            inst(8, &["T-UA", "T-UB", "T-FOE"]),         // 2 unders, untouched → not ≤ 1
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut bounce_options: Option<Vec<crate::Iid>> = None;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&TRASH_TARGET) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChooseCards { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 2])) // T-UA + T-UC, keep T-UB
                }
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&BOUNCE_PICK) =>
                {
                    bounce_options = Some(options);
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(
            bounce_options,
            Some(vec![9]),
            "the trash target's PREDICTED count (3 − 2 = 1) qualifies; the live-2 Digimon doesn't"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 9),
            "the trashed-down target was bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-FOE"),
            "its top went to the hand"
        );
        // The picked unders (T-UA/T-UC) were trashed by the effect; the kept T-UB followed via
        // §4-7-8 when the bounce removed the instance.
        for u in ["T-UA", "T-UB", "T-UC"] {
            assert!(c.players[1].trash.iter().any(|x| x == u), "{u} in trash");
        }
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 8),
            "the other Digimon was untouched"
        );
    }

    // 0 Tamer colours: the trash clause is skipped entirely (no target / under-card prompt),
    // but the unconditional "Then" bounce of an already-≤1-under Digimon is still offered.
    #[test]
    fn zero_colors_skips_trash_but_bounce_still_runs() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST21-04".into()];
        g.players[1].battle = vec![
            inst(9, &["T-UA", "T-FOE"]),         // 1 under → bounce candidate
            inst(8, &["T-UA", "T-UB", "T-FOE"]), // 2 unders → not a candidate
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut trash_prompt_seen = false;
        let mut bounce_options: Option<Vec<crate::Iid>> = None;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&TRASH_TARGET)
                || matches!(d.kind, DecisionKind::ChooseCards { .. })
            {
                trash_prompt_seen = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&BOUNCE_PICK) =>
                {
                    bounce_options = Some(options);
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(!trash_prompt_seen, "0 colours → no trash step at all");
        assert_eq!(bounce_options, Some(vec![9]), "only the ≤1-under Digimon");
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 9));
        assert!(c.players[1].hand.iter().any(|x| x == "T-FOE"));
    }

    // The shared box (mechanism fully covered in ST20-04/common): one happy path — an
    // [ADVENTURE] play grants ＜Alliance＞, and the [Once Per Turn] blocks a second fire.
    #[test]
    fn shared_box_fires_once_per_turn() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["ST21-04"])];
        g.players[0].hand = vec!["T-ADV3".into(), "T-ADV3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"), // decline the optional attack
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Alliance),
            "the box granted ＜Alliance＞ off the [ADVENTURE] play"
        );
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "[Once Per Turn]: the second [ADVENTURE] play must not fire the box again"
        );
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }
}
