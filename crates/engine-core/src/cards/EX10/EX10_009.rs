//! EX10-009 Creepymon（デーモン） — Digimon / Red·Purple / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Demon Lord] · [Seven Great Demon Lords].
//! Digivolve: Red·Purple Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [When Digivolving] [On Deletion] Delete all of your opponent's lowest DP Digimon. If this effect
//!     didn't delete, trash their deck's top 5 cards.
//!   [When Attacking] If your opponent has 10 or more cards in their trash, you may play 1 red or
//!     purple 5000 DP or lower Digimon card from your trash to your empty breeding area without paying
//!     the cost.
//!   [End of Your Turn] This Digimon may attack.
//!   (Rule) Trait: Has [Fallen Angel] Type.
//! [Inherited] (none) / [Security] (none)
//! Q&A:
//!   Q5016 — the opponent having NO Digimon still meets the "if this effect didn't delete" condition
//!     (nothing was deleted). → trash top 5.
//!   Q5017 — the opponent's only Digimon prevents its own deletion → "didn't delete" IS met → trash 5.
//!   Q5018 — if EVEN 1 Digimon is deleted, "didn't delete" is NOT met (the else branch is skipped).
//!   Q5019 — a Digimon PLAYED to breeding by the [When Attacking] effect does NOT trigger [On Play]
//!     (the shared breeding-play executor already suppresses [On Play] / "when played").
//!
//! - digivolve: printed Red·Purple Lv.5 cost 4 = two single-colour §4-24 OR lines.
//!
//! References: §16-16.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_009::ATTACK_GATE;
use crate::decision::prompt::catalog::ex10_009::PLAY_GATE;
use crate::decision::prompt::catalog::ex10_009::PLAY_PICK;

/// "1 red or purple 5000 DP or lower Digimon card" — the trash-play predicate (printed DP, §15-12 the
/// card is in the trash so no field buffs apply; read the printed `dp`).
fn red_or_purple_le5000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.dp().matches(|dp| dp <= 5000)
        && (d.printed_colors().contains(&Color::Red) || d.printed_colors().contains(&Color::Purple))
}

/// `[When Digivolving]`/`[On Deletion]`: delete every opponent Digimon at the lowest effective DP; if
/// this effect deleted NOTHING (Q5016 no Digimon / Q5017 the lone lowest is immune — but not Q5018,
/// one real deletion among a tie), trash the opponent's deck top 5.
fn delete_all_lowest_or_mill(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let ids = ctx.all_digimons(Filter::opponent_digimon());
    // "Delete ALL of your opponent's lowest DP Digimon" (a mass delete of every tie — mandatory).
    let lowest = CardNumber::lowest(ids.iter().map(|i| ctx.dp(i)));
    let targets: Vec<Iid> = ids.into_iter().filter(|i| ctx.dp(i) == lowest).collect();
    delete_all_or_else(ctx, targets, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
            player: opp,
            n: 5,
        }]))
    })
}

/// `[When Attacking]`: if the opponent has ≥10 trash cards, OPTIONALLY play 1 red/purple ≤5000-DP
/// Digimon from your trash into your EMPTY breeding area for free.
fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    // Gate: the opponent must have ≥10 cards in their trash.
    if ctx.game.trash_len(opp) < 10 {
        return Ok(Outcome::Nothing);
    }
    // The cost is payable only with an EMPTY breeding area (§ M7) AND an eligible trash card.
    if ctx.game.breeding(p).next().is_some() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(red_or_purple_le5000))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(trash_index) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
            .map(|(i, _)| *i)
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayTrashCardToBreeding {
            player: p,
            trash_index,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[End of Your Turn]`: OPTIONAL "this Digimon may attack".
fn end_of_your_turn(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Any,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-009",
    name: "デーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    rule_traits: &["堕天使型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] Delete all of your opponent's lowest DP Digimon. If this effect didn't delete, trash their deck's top 5 cards.",
                "【進化時】【消滅時】最もDPの低い相手のデジモン全てを消滅させる。この効果で消滅しなかったなら、相手のデッキの上から5枚破棄する。",
                "【進化時】【消滅時】消滅對方全數DP值最低的數碼寶貝。若以此效果沒有消滅，從對方卡組最上面廢除5張卡片。",
                "【进化时】【消灭时】消灭对方所有DP最低的数码宝贝。若通过此效果没有消灭，则丢弃对方卡组最上方的5张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If your opponent has 10 or more cards in their trash, you may play 1 red or purple 5000 DP or lower Digimon card from your trash to your empty breeding area without paying the cost.",
                "【アタック時】相手のトラッシュが10枚以上なら、自分のトラッシュから、DP5000以下の赤/紫のデジモンカード1枚を空いている自分の育成エリアにコストを支払わずに登場できる。",
                "【攻擊時】若對方廢卡區的卡片10張以上，從我方廢卡區中，1張DP值5000以下的紅色/紫色數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
                "【攻击时】若对方的废弃区中有10张或更多卡牌，则可以从我方的废弃区中，不支付费用将1张DP不高于5000的红色/紫色数码宝贝卡牌登场到我方空闲的养成区中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon may attack.",
                "【自分のターン終了時】このデジモンでアタックできる。",
                "【我方回合結束時】可以使用此數碼寶貝進行攻擊。",
                "【我方的回合结束时】可以用此数码宝贝进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_all_lowest_or_mill(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_all_lowest_or_mill(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static OPP_LO: CardDef = CardDef {
        number: "T-OPPLO",
        name: "Oppmon Low",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OPP_LO2: CardDef = CardDef {
        number: "T-OPPLO2",
        name: "Oppmon Low Two",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OPP_HI: CardDef = CardDef {
        number: "T-OPPHI",
        name: "Oppmon High",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    // A red ≤5000-DP Digimon for the [When Attacking] trash-play.
    static RED5000: CardDef = CardDef {
        number: "T-RED5",
        name: "Redfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A blue Digimon — NOT red/purple, so NOT eligible for the trash-play.
    static BLUE: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.rule_traits, &["堕天使型"]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"七大魔王")
        );
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() == 1),
            "dual-colour = OR lines"
        );
    }

    // box0: step 1 deletes ALL opponent Digimon tied at the lowest DP (two 3000-DP), the 9000 is
    // not targeted; the continuation reads the applied report — both deleted → NO deck mill; none
    // deleted (both prevented) → mill 5; one of the two deleted (Q5018) → NO mill.
    #[test]
    fn deletes_all_lowest_dp_then_reads_the_report() {
        let reg = Registry::new(vec![&CARD, &OPP_LO, &OPP_LO2, &OPP_HI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-009"]));
        g.players[1].battle = vec![
            inst(2, &["T-OPPLO"]),  // 3000
            inst(3, &["T-OPPLO2"]), // 3000 (tie)
            inst(4, &["T-OPPHI"]),  // 9000
        ];
        g.players[1].deck = vec!["T-FILL".into(); 10];
        let run = || {
            let ctx = Ctx::test_new(
                &g,
                &reg,
                Some(1),
                Some("EX10-009".into()),
                0,
                crate::LiveEvent::InvokedOnPlay { iid: 1 },
                When::WhenDigivolving,
                None,
                None,
                None,
                &[],
                0,
            );
            let crate::OutcomeData::ThenSequence { ops, then } =
                delete_all_lowest_or_mill(&ctx).expect("no pause")
            else {
                panic!("expected a two-step effect");
            };
            (ops, then, ctx)
        };
        let (ops, then, ctx) = run();
        assert!(
            ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&ctx.game.test_reference(2)))),
            "3000 #1 targeted"
        );
        assert!(
            ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&ctx.game.test_reference(3)))),
            "3000 #2 targeted"
        );
        assert!(
            !ops.iter().any(|o| matches!(o, crate::OpData::Simultaneous(crate::SimultaneousData::Delete { targets }) if targets.contains(&ctx.game.test_reference(4)))),
            "9000 not targeted"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashTopDeck { .. })),
            "step 1 is the mass delete alone"
        );
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-009".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenDigivolving,
            None,
            None,
            None,
            &[],
            0,
        );
        // Both deleted → nothing more.
        let both = crate::AppliedData::test_from_reports(vec![
            crate::OpReportData::Deleted(ctx.game.test_reference(2)),
            crate::OpReportData::Deleted(ctx.game.test_reference(3)),
        ]);
        assert!(matches!(
            then(&ctx, &both).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
        // Neither deleted (both prevented) → mill 5 (Q5017's logic).
        let (_, then, _) = run();
        let none = crate::AppliedData::test_from_reports(vec![
            crate::OpReportData::Failed,
            crate::OpReportData::Failed,
        ]);
        assert!(matches!(
            then(&ctx, &none).expect("no pause"),
            crate::OutcomeData::Sequence(ops) if matches!(ops.as_slice(), [crate::OpData::TrashTopDeck { player: 1, n: 5 }])
        ));
        // Q5018: one of the tie deleted, the other prevented → the condition is NOT met.
        let (_, then, _) = run();
        let mixed = crate::AppliedData::test_from_reports(vec![
            crate::OpReportData::Failed,
            crate::OpReportData::Deleted(ctx.game.test_reference(3)),
        ]);
        assert!(matches!(
            then(&ctx, &mixed).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // A 3000-DP opponent Digimon that can't be deleted by effects — the fixture.
    static IMMUNE_LO: CardDef = CardDef {
        number: "T-IMMLO",
        name: "Immunelowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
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

    fn digivolve_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the digivolve source
        g.players[0].hand = vec!["EX10-009".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].deck = vec!["T-FILL".into(); 10];
        g
    }

    // Q5017: the opponent's ONLY lowest-DP Digimon prevents its own deletion — the mass
    // delete targets it, nothing is deleted, and "this effect didn't delete" is read from the
    // applied report ⇒ trash their deck top 5.
    #[test]
    fn mills_five_when_the_sole_lowest_is_deletion_immune() {
        let reg = Registry::new(vec![&CARD, &SRC5, &IMMUNE_LO, &OPP_HI, &FILLER]);
        let mut g = digivolve_game();
        g.players[1].battle = vec![
            inst(2, &["T-IMMLO"]), // 3000 — the lone lowest, immune
            inst(4, &["T-OPPHI"]), // 9000
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the immune lowest survives"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 4),
            "the 9000 was never a target"
        );
        assert_eq!(
            c.players[1].deck.len(),
            5,
            "nothing was deleted ⇒ the deck top 5 was milled (Q5017)"
        );
    }

    // Q5018: two Digimon tied at the lowest DP, one deletion-immune and one plain — the
    // plain one IS deleted, so "this effect didn't delete" is NOT met ⇒ NO mill.
    #[test]
    fn no_mill_when_one_of_the_tied_lowest_is_deleted() {
        let reg = Registry::new(vec![&CARD, &SRC5, &IMMUNE_LO, &OPP_LO2, &OPP_HI, &FILLER]);
        let mut g = digivolve_game();
        g.players[1].battle = vec![
            inst(2, &["T-IMMLO"]),  // 3000 — immune
            inst(3, &["T-OPPLO2"]), // 3000 — plain (tie)
            inst(4, &["T-OPPHI"]),  // 9000
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the immune one survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the plain tied-lowest one was deleted"
        );
        assert_eq!(
            c.players[1].deck.len(),
            10,
            "even 1 deletion means the condition isn't met ⇒ no mill (Q5018)"
        );
    }

    // box0 Q5016: the opponent has no Digimon → "didn't delete" → trash their deck top 5.
    #[test]
    fn no_opp_digimon_mills_five() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-009"]));
        g.players[1].deck = vec!["T-FILL".into(); 10];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-009".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "EX10-009".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &[],
            0,
        );
        match delete_all_lowest_or_mill(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(o, crate::OpData::TrashTopDeck { player: 1, n: 5 })),
                "no opp Digimon → trash their deck top 5, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // box2 [When Attacking]: opp trash ≥10 + empty breeding + a red ≤5000 trash card → offer the free
    // breeding-play; the blue card is NOT eligible. Engine-driven.
    #[test]
    fn when_attacking_plays_red_le5000_from_trash_to_breeding() {
        let reg = Registry::new(vec![&CARD, &RED5000, &BLUE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-009"])); // the attacker (DP 12000)
        g.players[0].trash = vec!["T-BLUE".into(), "T-RED5".into()]; // only the red is eligible
        g.players[1].trash = vec!["T-FILL".into(); 10]; // opp has ≥10 trash
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-RED5".to_string()],
                        "only the red ≤5000 offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the [When Attacking] you-may gate was offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack() == vec!["T-RED5".to_string()]),
            "the red ≤5000 Digimon entered the empty breeding area for free"
        );
    }

    // box #0 [When Digivolving]: digivolve into Creepymon for real — deletes ALL opponent Digimon
    // tied at the lowest DP.
    #[test]
    fn when_digivolving_deletes_all_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_LO, &OPP_LO2, &OPP_HI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // the digivolve source
        g.players[0].hand = vec!["EX10-009".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        g.players[1].battle = vec![
            inst(2, &["T-OPPLO"]),  // 3000
            inst(3, &["T-OPPLO2"]), // 3000 (tie)
            inst(4, &["T-OPPHI"]),  // 9000
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "3000 #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "3000 #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 4),
            "9000 survived"
        );
    }

    // box #1 [On Deletion]: Creepymon itself is deleted (a §17-1-3-1 rule-check 0-DP deletion), with
    // the opponent having NO Digimon → mills the opponent's deck top 5 (Q5016).
    #[test]
    fn on_deletion_no_opp_digimon_mills_five() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        let mut creepy = inst(1, &["EX10-009"]);
        creepy.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-12000), // §17-1-3-1: 0 DP → rule-check deletion (a field leave)
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(creepy); // Creepymon, about to rule-check-delete
        g.players[1].deck = vec!["T-FILL".into(); 10]; // p1 has NO Digimon at all
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the [End of Your Turn] attack
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Creepymon left (0 DP)"
        );
        assert_eq!(
            c.players[1].deck.len(),
            5,
            "no opponent Digimon existed → the deck top 5 was milled on Creepymon's own deletion"
        );
    }

    // box #3 [End of Your Turn]: opting into the optional attack, via a real Pass.
    #[test]
    fn end_of_turn_may_attack() {
        let reg = Registry::new(vec![&CARD, &OPP_HI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // a Pass with memory ≤0 hands the turn over → [End of Your Turn] fires
        g.next_iid = 50;
        let mut creepy = inst(1, &["EX10-009"]);
        creepy.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(creepy);
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&ATTACK_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ATTACK_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                // The attack-target mode: pick "player" (the last option).
                DecisionKind::ChooseMode { labels, .. } => {
                    e.answer_choice(Answer::Number((labels.len() as i32).saturating_sub(1)))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the [End of Your Turn] may-attack gate was offered"
        );
        assert_eq!(r, StepResult::Idle, "the whole action resolved");
    }

    // box2 gate: with fewer than 10 opp trash cards, the [When Attacking] does nothing (revert-proof of
    // the trash-count gate — the red card is NOT played).
    #[test]
    fn when_attacking_gated_on_opp_trash_ten() {
        let reg = Registry::new(vec![&CARD, &RED5000, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX10-009"]));
        g.players[0].trash = vec!["T-RED5".into()];
        g.players[1].trash = vec!["T-FILL".into(); 9]; // ONLY 9 → gate fails
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-009".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                when_attacking(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "under 10 opp trash → no breeding play"
        );
    }
}
