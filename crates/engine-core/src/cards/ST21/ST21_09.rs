//! ST21-09 Lillymon（リリモン） — Green Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Fairy]/[ADVENTURE], Data, rarity R.
//! Digivolve: (a) [Special Digivolution Condition] Lv.4 w/[ADVENTURE] trait: Cost 3
//!            (b) Green Lv.4: Cost 3
//! Effect: [On Play] [When Digivolving] Suspend all of your opponent's 5000 DP or lower Digimon.
//!         Then, for every 2 colors your Tamers have, return 1 of their suspended Digimon to the
//!         bottom of the deck.
//!         [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of
//!         them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn.
//!         Then, 1 of your Digimon may attack.
//! Inherited: ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this
//!            Digimon gains ＜Security A. +1＞ and the suspended Digimon's DP for the attack.)
//! Security: (none)
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_09::BOTTOM_PICK;

fn mass_suspend_then_scaled_bottom(ctx: &Ctx) -> RunResult {
    // Step 1 — "Suspend all of your opponent's 5000 DP or lower Digimon." A mass effect, no
    // pick; effective DP (§2-5). Already-suspended ones are excluded: §1-3-3 — they can't be
    // suspended by this effect (they re-enter the picture in step 2's pool regardless).
    let ops: Vec<Op> = Simultaneous::Suspend {
        targets: ctx.all_digimons(Filter::opponent_digimon().max_dp(5000).suspended(false)),
    }
    .into_ops();
    if ops.is_empty() {
        // Nothing to suspend: the return is judged on the board as it stands.
        return then_bottom_suspended(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_bottom_suspended(ctx)
    }))
}

/// "Then, for every 2 colors your Tamers have, return 1 of their suspended Digimon to the bottom of
/// the deck." — N = UNfiltered "your Tamers" colours / 2; the suspended pool is read on the board
/// AFTER step 1 (§15-8-3-7), so a Digimon this effect really suspended is in it and one whose
/// suspend was blocked (immunity, `Restriction::Suspend`) is not. Mandatory, auto-capped at the pool.
fn then_bottom_suspended(ctx: &Ctx) -> RunResult {
    let n = tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |_| true) / 2;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let pool = ctx.all_digimons(Filter::opponent_digimon().suspended(true));
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // n ≤ 3 (six colours / 2); MAX is an unreachable defensive fallback, never a cap.
    let want = u8::try_from(n).unwrap_or(u8::MAX);
    let ops: Vec<Op> = Simultaneous::ReturnToDeck {
        targets: ctx.pick_from_iids_prompt(pool, want, want, &BOTTOM_PICK)?,
        top: false,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST21-09",
    name: "リリモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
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
            colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::FAIRY, crate::TypeTrait::ADVENTURE],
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
                "[On Play] [When Digivolving] Suspend all of your opponent's 5000 DP or lower Digimon. Then, for every 2 colors your Tamers have, return 1 of their suspended Digimon to the bottom of the deck.",
                "【登場時】【進化時】DP5000以下の相手のデジモン全てをレストさせる。その後、自分のテイマーの色2色ごとに、レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】使對方DP值5000以下的數碼寶貝全數休息。之後，我方馴獸師每有2種顏色，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方所有DP不高于5000的数码宝贝转换为休息状态。此后，我方的驯兽师每有2种颜色，将对方1只休息状态的数码宝贝放回到其卡组最下方。",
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
                run: |ctx| mass_suspend_then_scaled_bottom(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mass_suspend_then_scaled_bottom(ctx),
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
                        &crate::card_query::catalog::st21_09::TRAIT_EXACT_1,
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
    static FOE3000: CardDef = CardDef {
        number: "T-F3",
        name: "Foemon 3000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE4000: CardDef = CardDef {
        number: "T-F4",
        name: "Foemon 4000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5000: CardDef = CardDef {
        number: "T-F5",
        name: "Foemon 5000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE6000: CardDef = CardDef {
        number: "T-F6",
        name: "Foemon 6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE7000: CardDef = CardDef {
        number: "T-F7",
        name: "Foemon 7000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE9000: CardDef = CardDef {
        number: "T-F9",
        name: "Foemon 9000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ADV3: CardDef = CardDef {
        number: "T-ADV3",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &TAMER_RG, &TAMER_YB, &FOE3000, &FOE4000, &FOE5000, &FOE6000, &FOE7000,
            &FOE9000, &FILLER, &ADV3,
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

    // box #1 [When Digivolving] (real drive): the same mass suspend off the restored Green Lv.4
    // cost-3 line. The source has no [ADVENTURE] trait, so only ONE line matches (no mode choice).
    #[test]
    fn when_digivolving_mass_suspends_the_le5000_set() {
        // A Green Lv.4 source WITHOUT [ADVENTURE].
        static GRN4: CardDef = CardDef {
            number: "T-GRN4",
            name: "Grn4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &TAMER_RG, &TAMER_YB, &FOE3000, &FOE4000, &FOE5000, &FOE6000, &FOE7000,
            &FOE9000, &FILLER, &ADV3, &GRN4,
        ]);
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-GRN4"])]; // the digivolve source
        g.players[0].hand = vec!["ST21-09".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle = vec![
            inst(5, &["T-F5"]), // 5000 → suspended
            inst(7, &["T-F6"]), // 6000 → stays
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)], // 0 Tamer colours ⇒ no return step, so nothing is asked
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("ST21-09"),
            "the digivolve landed"
        );
        let susp = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .is_some_and(|i| i.suspended)
        };
        assert!(susp(5), "[When Digivolving] suspended the 5000-DP Digimon");
        assert!(!susp(7), "the 6000-DP one is above the cap");
        assert_eq!(
            c.memory,
            10 - 3,
            "the restored Green Lv.4 cost-3 line was paid"
        );
    }

    // 0 Tamer colours: the mass suspend (no pick — the whole action resolves without a single
    // decision) hits EXACTLY the ≤5000 set; the 6000 one stays unsuspended, nothing returns.
    #[test]
    fn mass_suspend_hits_exactly_the_le5000_set() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST21-09".into()];
        g.players[1].battle = vec![
            inst(5, &["T-F5"]), // 5000 → suspended
            inst(6, &["T-F3"]), // 3000 → suspended
            inst(7, &["T-F6"]), // 6000 → stays
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        let susp = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .is_some_and(|i| i.suspended)
        };
        assert!(susp(5) && susp(6), "both ≤5000 Digimon suspended");
        assert!(!susp(7), "the 6000 DP Digimon is untouched");
        assert_eq!(
            c.players[1].battle.len(),
            3,
            "no return with 0 Tamer colours"
        );
    }

    // C-2 prediction trap + deck-bottom order: the step-2 pool includes the Digimon step 1 is
    // ABOUT to suspend (4000, unsuspended at run time) next to the already-suspended 7000;
    // the unsuspended 9000 is in neither half. Both picked Digimon go to the deck BOTTOM
    // (index 0), in pick order.
    #[test]
    fn step2_pool_includes_just_suspended_and_returns_to_deck_bottom() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(2, &["T-TRG"]), inst(3, &["T-TYB"])];
        g.players[0].hand = vec!["ST21-09".into()];
        g.players[1].battle = vec![
            inst(5, &["T-F4"]),      // ≤5000 unsuspended → suspended by step 1 → in the pool
            suspended(6, &["T-F7"]), // already suspended (any DP) → in the pool
            inst(7, &["T-F9"]),      // unsuspended, >5000 → in NEITHER half
        ];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut pool_seen: Option<Vec<crate::Iid>> = None;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } if label.as_ref() == Some(&BOTTOM_PICK) => {
                    assert_eq!((min, max), (2, 2), "1 return per 2 of the 4 colours");
                    pool_seen = Some(options);
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![5, 6]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        assert_eq!(
            pool_seen,
            Some(vec![5, 6]),
            "every opponent Digimon suspended on the post-step-1 board, in board order; the \
             unsuspended 9000 is excluded"
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![7],
            "both picked Digimon left the field; the 9000 stays"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 7)
                .is_some_and(|i| !i.suspended),
            "the 9000 was never suspended"
        );
        // Bottom = index 0; ops run in pick order (5 first, then 6), each inserting at 0.
        assert_eq!(
            c.players[1].deck,
            vec![
                "T-F7".to_string(),
                "T-F4".to_string(),
                "T-FILL".to_string(),
                "T-FILL".to_string(),
            ],
            "returned tops sit at the deck BOTTOM, most recent insert lowest"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same mass-suspend-then-return
    // body on the digivolve trigger (a plain Green Lv.4 base matches only the printed line).
    #[test]
    fn when_digivolving_mass_suspends_then_returns() {
        static G4: CardDef = CardDef {
            number: "T-G4",
            name: "Green4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &TAMER_RG, &TAMER_YB, &FOE3000, &FOE4000, &FOE5000, &FOE6000, &FOE7000,
            &FOE9000, &FILLER, &ADV3, &G4,
        ]);
        let mut g = base_game();
        g.players[0].battle = vec![
            inst(1, &["T-G4"]),
            inst(2, &["T-TRG"]),
            inst(3, &["T-TYB"]), // 4 Tamer colours → 2 returns
        ];
        g.players[0].hand = vec!["ST21-09".into()];
        g.players[0].deck = vec!["T-G4".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle = vec![
            inst(5, &["T-F4"]),      // ≤5000 unsuspended → suspended by step 1
            suspended(6, &["T-F7"]), // already suspended → in the pool
            inst(7, &["T-F9"]),      // unsuspended, >5000 → in NEITHER half
        ];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2), Answer::Iids(vec![5, 6])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![7],
            "both picked Digimon left the field; the 9000 stays"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 7)
                .is_some_and(|i| !i.suspended),
            "the 9000 was never suspended"
        );
        assert_eq!(c.memory, 10 - 3, "the printed Green Lv.4 line cost 3");
    }

    // N (= 2) exceeds the pool (1): do-what-you-can auto-caps — the single candidate is taken
    // without a prompt and the whole action resolves decision-free.
    #[test]
    fn n_caps_at_pool_size_without_a_prompt() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(2, &["T-TRG"]), inst(3, &["T-TYB"])];
        g.players[0].hand = vec!["ST21-09".into()];
        g.players[1].battle = vec![inst(5, &["T-F3"])];
        g.players[1].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChoosePendingEffect { options } =
            &e.decision().expect("effect order").kind
        else {
            panic!("expected effect order");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[1].battle.is_empty(), "the lone Digimon returned");
        assert_eq!(
            c.players[1].deck,
            vec!["T-F3".to_string(), "T-FILL".to_string()],
            "suspended by step 1, then bottomed by step 2"
        );
    }

    // The shared box (mechanism fully covered in ST20-04/common): one happy path — an
    // [ADVENTURE] play grants ＜Alliance＞ for the turn.
    #[test]
    fn shared_box_grants_alliance() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["ST21-09"])];
        g.players[0].hand = vec!["T-ADV3".into()];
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
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }
}
