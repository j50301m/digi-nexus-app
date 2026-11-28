//! EX10-010 BlackWarGreymon ACE（ブラックウォーグレイモンACE） — Digimon / Red·Black / Lv.6 / DP 12000 / play 7 / Mega / Virus /
//!   [Dragonkin].
//! Digivolve (standard): Red·Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the
//!     cost.)
//!   ＜Raid＞ ＜Reboot＞ ＜Blocker＞
//!   [On Play] [When Digivolving] Delete 1 of your opponent's play cost 7 or lower Digimon or Tamers.
//!   [All Turns] While your opponent has a Digimon with 13000 DP or more, your opponent's Digimon's
//!     effects don't affect this Digimon, and it gets +3000 DP.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other
//!   than those, lose 4 memory.)
//! [Inherited] (none — a Lv.6 Mega ACE prints no inherited box) / [Security] (none)
//! Q&A:
//!   Q5020-Q5025 — immunity stops an effect's influence; the card can still be chosen or given an
//!     effect, and a granted trigger does not trigger while immune.
//!   Q5026 — the effect stops as soon as no opposing Digimon has 13000 DP or more.
//!   Q5202 — two opposing copies already at 15000 DP sustain each other after the original
//!     13000-DP provider leaves.
//!   Q5013 — after EX10-007 grants the opposing copy +3000 DP, both copies reach 15000 DP and
//!     remain there after the external grant expires.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_010::DELETE_PICK;

/// `{Hand}[Counter] ＜Blast Digivolve＞`: a source Digimon may digivolve into this card for free.
fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX10-010");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon OR Tamer with play cost ≤7.
fn delete_le7(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // "Digimon or Tamer" is a card-type OR the AND-only board `Filter` can't express — explicit scan.
    // "play cost 7 or lower" reads the effective play cost via a live `effective_play_cost` per iid.
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        // Q843: a card with NO play cost is outside the play-cost order, so it
        // never satisfies a "play cost N or less" bound.
        .filter(|i| {
            ctx.game
                .effective_play_cost(ctx.registry, &i.iid())
                .matches(|c| c <= 7)
        })
        .map(|i| i.iid())
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[All Turns]` aura: while the opponent has a Digimon with 13000 DP or more — CURRENT DP
/// (§2-5, Q5202's mirrored-ACE sustain) — SELF gains `Immunity::OpponentDigimonEffects` + +3000 DP.
fn while_opp_has_13000(pctx: &PersistentCtx) -> bool {
    pctx.game
        .battle(1usize.saturating_sub(pctx.controller))
        .any(|i| {
            top_card_def(pctx.game, pctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() && d.dp().matches(|dp| dp >= 13000))
        })
}

pub static CARD: CardDef = CardDef {
    number: "EX10-010",
    name: "ブラックウォーグレイモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Red·Black Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    also_named: &["ブラックウォーグレイモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Raid,
        Property::Reboot,
        Property::Blocker,
        Property::Overflow(4),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "{手牌}【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "{手牌}【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's play cost 7 or lower Digimon or Tamers.",
                "【登場時】【進化時】登場コスト7以下の相手のデジモン/テイマー1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻登場消耗值7以下的數碼寶貝/馴獸師。",
                "【登场时】【进化时】消灭对方1只登场费用不高于7的数码宝贝/驯兽师。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le7(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le7(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_opp_has_13000,
            grants: &[
                Modifier::Immune(Immunity::OpponentDigimonEffects),
                Modifier::Dp(3000),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 source to blast/digivolve into BlackWarGreymon.
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost 7 (≤7 → a legal delete target).
    static OPP7: CardDef = CardDef {
        number: "T-OPP7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with play cost 8 (>7 → NOT a legal target).
    static OPP8: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // An opponent Tamer with play cost 4 (≤7 → a legal target).
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OPPT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with printed DP 13000 (the aura trigger).
    static OPP13K: CardDef = CardDef {
        number: "T-OPP13K",
        name: "Opp13kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with printed DP 12000 (below the aura threshold).
    static OPP12K: CardDef = CardDef {
        number: "T-OPP12K",
        name: "Opp12kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &SRC5, &OPP7, &OPP8, &OPP_TAMER, &OPP13K, &OPP12K, &SEC_TAMER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0].deck = vec!["T-SRC5".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.also_named, &["ブラックウォーグレイモン"]);
        assert!(CARD.properties.contains(&Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(4)));
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() == 1),
            "dual-colour = OR lines"
        );
    }

    // [On Play]: delete 1 opponent ≤7-cost Digimon OR TAMER — here the Tamer, which proves the
    // card-type OR; the 8-cost Digimon is above the cap and never a candidate.
    #[test]
    fn on_play_deletes_le7_digimon_or_tamer() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        g.players[0].hand = vec!["EX10-010".into()];
        g.players[1].battle.push(inst(10, &["T-OPP7"]));
        g.players[1].battle.push(inst(11, &["T-OPP8"]));
        g.players[1].battle.push(inst(12, &["T-OPPT"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![12])],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 12),
            "the play-cost-4 Tamer was deleted"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the play-cost-8 Digimon is above the cap"
        );
        assert_eq!(c.memory, 9 - 7);
    }

    // Every opponent card is above the cap → no candidate, so nothing is asked and nothing dies.
    #[test]
    fn on_play_no_target_above_the_cap() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].hand = vec!["EX10-010".into()];
        g.players[1].battle.push(inst(11, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
    }

    // The same body on the [When Digivolving] side (the red Lv.5 line, cost 4).
    #[test]
    fn when_digivolving_deletes_le7() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["EX10-010".into()];
        g.players[1].battle.push(inst(10, &["T-OPP7"]));
        g.players[1].battle.push(inst(11, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(c.players[1].battle.iter().all(|i| i.iid != 10));
        assert_eq!(c.memory, 9 - 4, "the red Lv.5 line");
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: while the opponent attacks, this card comes out of the hand
    // onto one of your Digimon for free — and the digivolution fires its [When Digivolving] delete.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the OPPONENT's turn — the counter window belongs to p0
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the blast source
        g.players[0].hand = vec!["EX10-010".into()];
        g.players[0].security = vec![SecCard::down("T-STM".into()); 2];
        g.players[1].battle.push(inst(10, &["T-OPP7"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),  // take the blast in the counter window
                Answer::Iids(vec![10]), // the [When Digivolving] delete — the attacker itself
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX10-010"),
            "blast-digivolved onto the source"
        );
        assert!(
            c.players[1].battle.is_empty(),
            "the attacker was deleted mid-attack"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // [All Turns] aura: SELF gains immunity + +3000 while the opponent has a 13000-DP Digimon; a
    // 12000-DP opponent does NOT trip it. REVERT-PROOF: no aura without a ≥13000-DP opponent.
    #[test]
    fn aura_live_only_while_opp_has_13000() {
        let reg = Registry::new(vec![&CARD, &OPP13K, &OPP12K]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-010"]));
        g.players[1].battle.push(inst(2, &["T-OPP12K"])); // 12000 — below threshold
        let mods_before = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods_before.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "no immunity with only a 12000-DP opponent"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000, "no +3000 yet");
        // Add a 13000-DP opponent → the aura turns on.
        g.players[1].battle.push(inst(3, &["T-OPP13K"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "opponent effects don't affect this while they have a 13000-DP Digimon"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 15000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 15000, "+3000 → 15000");
    }

    // Regression: "a Digimon with 13000 DP or more" reads the opponent's CURRENT DP
    // (§2-5, the Q5202 mirrored-ACE sustain). A printed-12000 foe under a +1000 buff has 13000 NOW
    // ⇒ the aura is on. (The old printed read saw 12000 and kept it off.)
    #[test]
    fn aura_live_when_opp_reaches_13000_only_by_a_buff() {
        let reg = Registry::new(vec![&CARD, &OPP12K]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-010"]));
        let mut foe = inst(2, &["T-OPP12K"]); // printed 12000
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Dp(1000),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(foe);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "the foe has 12000 + 1000 = 13000 NOW ⇒ the aura is on"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 15000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 15000, "+3000 → 15000");
    }

    #[test]
    fn q5202_mutual_support_survives_the_original_provider_leaving() {
        static LEAVE: CardDef = CardDef {
            number: "T-ACE-PROVIDER-LEAVE",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let iid = if ctx.game.instance(&ctx.game.test_reference(3)).is_some() {
                            3
                        } else {
                            1
                        };
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ReturnToHand {
                                iid: ctx.game.test_reference(iid),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&LEAVE);
        let registry = Registry::new(cards);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.ensure_next_iid(100);
        game.players[0].battle = vec![
            inst(1, &[CARD.number]),
            inst(3, &["BT5-112"]),
            inst(4, &[LEAVE.number]),
        ];
        game.players[1].battle = vec![inst(2, &[CARD.number])];
        let mut unseeded = game.clone();
        unseeded.players[0]
            .battle
            .retain(|instance| instance.iid != 3);
        let unseeded = Engine::new(unseeded, &registry);
        let mut engine = Engine::new(game, &registry);
        let values = |game: &Game| {
            crate::query_board(game, 0, |board| {
                (board.dp(&registry, 1), board.dp(&registry, 2))
            })
        };
        let supported = Ok((CardNumber::new(15000), CardNumber::new(15000)));
        assert_eq!(
            values(unseeded.committed()),
            Ok((CardNumber::new(12000), CardNumber::new(12000)))
        );
        assert_eq!(values(engine.committed()), supported);
        let initial = engine.snapshot();
        assert!(matches!(
            engine.act(Action::ActivateMain { iid: 4 }),
            StepResult::Idle
        ));
        assert!(
            engine.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == "BT5-112")
        );
        assert_eq!(values(engine.committed()), supported);
        let saved = serde_json::to_value(engine.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_value(saved.clone()).unwrap(), &registry);
        assert_eq!(values(restored.committed()), supported);
        assert_eq!(serde_json::to_value(restored.snapshot()).unwrap(), saved);
        let mut replay = Engine::restore(initial, &registry);
        assert!(matches!(
            replay.act(Action::ActivateMain { iid: 4 }),
            StepResult::Idle
        ));
        assert_eq!(serde_json::to_value(replay.snapshot()).unwrap(), saved);
        assert!(matches!(
            engine.act(Action::ActivateMain { iid: 4 }),
            StepResult::Idle
        ));
        assert_eq!(
            crate::query_board(engine.committed(), 0, |board| board.dp(&registry, 2)),
            Ok(CardNumber::new(12000)),
            "the remaining ACE loses its effect when no opposing Digimon qualifies"
        );
    }

    #[test]
    fn q5013_mutual_support_survives_the_external_dp_grant_expiring() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.ensure_next_iid(100);
        game.players[0].battle = vec![inst(1, &[CARD.number])];
        game.players[1].battle = vec![inst(2, &[CARD.number])];
        game.players[0].hand.push("EX10-007".into());
        for player in &mut game.players {
            player.deck = vec!["ST1-03".into(); 4];
        }
        let mut engine = Engine::new(game, &registry);
        assert!(matches!(
            engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        ));
        engine = Engine::restore(
            serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap(),
            &registry,
        );
        assert!(matches!(
            engine.resume(Answer::Iids(vec![2])),
            StepResult::Idle
        ));
        let values = |game: &Game| {
            crate::query_board(game, 0, |board| {
                (board.dp(&registry, 1), board.dp(&registry, 2))
            })
        };
        let supported = Ok((CardNumber::new(15000), CardNumber::new(15000)));
        assert_eq!(values(engine.committed()), supported);
        assert_eq!(engine.committed().players[1].battle[0].buffs().len(), 1);
        for turn in [1, 0] {
            assert!(matches!(engine.act(Action::Pass), StepResult::Idle));
            assert_eq!(engine.committed().turn, turn);
            engine = Engine::restore(
                serde_json::from_value(serde_json::to_value(engine.snapshot()).unwrap()).unwrap(),
                &registry,
            );
            assert_eq!(values(engine.committed()), supported);
        }
        assert!(engine.committed().players[1].battle[0].buffs().is_empty());
    }

    // [All Turns] is on BOTH turns — live on the opponent's turn too.
    #[test]
    fn aura_all_turns() {
        let reg = Registry::new(vec![&CARD, &OPP13K]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-010"]));
        g.players[1].battle.push(inst(2, &["T-OPP13K"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 15000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            15000,
            "[All Turns] — +3000 on the opponent's turn"
        );
    }
}
