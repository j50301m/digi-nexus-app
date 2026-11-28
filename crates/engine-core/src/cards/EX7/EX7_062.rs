//! EX7-062 HeavyMetaldramon（ヘヴィーメタルドラモン） — Digimon / Purple·Red / Lv.6 / DP 13000 / play 13 / Mega / Virus /
//!   [Evil Dragon]/[LIBERATOR].
//! Digivolve (standard): Purple/Red Lv.5: Cost 5 (§4-24 dual-colour "/" = TWO single-colour OR lines).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[Dark Dragon]/[Evil Dragon] trait: Cost 4.
//! [Effect]
//!   [When Digivolving] Trash 2 cards in your hand. Then, delete 1 of your opponent's Digimon with as
//!     much or less DP as this Digimon.
//!   [End of Your Turn] [Once Per Turn] You may play 1 card with the [Evil], [Dark Dragon] or [Evil
//!     Dragon] trait and a play cost of 8 or less from your trash without paying the cost. For each
//!     card in your hand, remove 1 from this effect's play cost maximum.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_062::DELETE_PICK;
use crate::decision::prompt::catalog::ex7_062::EOT_PLAY_GATE;
use crate::decision::prompt::catalog::ex7_062::EOT_PLAY_PICK;
use crate::decision::prompt::catalog::ex7_062::TRASH_TWO_PICK;

fn eff_dp(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.game.dp(ctx.registry, &iid)
}

/// The independent second sentence of HeavyMetaldramon's effect.
fn delete_le_self_dp(ctx: &Ctx) -> RunResult {
    let cap = ctx
        .self_iid
        .clone()
        .clone()
        .map_or(CardNumber::ABSENT, |me| eff_dp(ctx, me));
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

/// `[When Digivolving]`: trash as many hand cards as possible, up to 2, then delete an opponent
/// Digimon with DP no higher than this Digimon's effective DP.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let want = ctx.game.own_hand().len().min(2) as u8;
    if want == 0 {
        return delete_le_self_dp(ctx);
    }
    let indices = ctx.pick_zone_cards_for_prompt(
        p,
        p,
        CardZone::Hand,
        CardFilter::any(),
        want,
        want,
        &TRASH_TWO_PICK,
    )?;
    if indices.is_empty() {
        return delete_le_self_dp(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand { player: p, indices }],
        |ctx, _| delete_le_self_dp(ctx),
    ))
}

/// `[End of Your Turn][Once Per Turn]`: play 1 [Evil]/[Dark Dragon]/[Evil Dragon] card with play cost
/// ≤ max(0, 8 - hand.len()) from your trash for free.
fn end_of_turn_play(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn] — fires only at the end of YOUR turn
    }
    let p = ctx.controller;
    let hand_len = ctx.game.hand_len(ctx.controller);
    // "play cost of 8 or less … for each card in your hand, remove 1 from the max" → cap = max(0, 8 - hand).
    let cap = 8i32.saturating_sub(hand_len as i32).max(0);
    // Candidate cards in trash: an [Evil]/[Dark Dragon]/[Evil Dragon]-trait card with play cost ≤ cap.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.is_play_cost_at_most(cap)
                    && (crate::card_query::catalog::ex7_062::TRAIT_EXACT_1.matches(&d)
                        || crate::card_query::catalog::ex7_062::TRAIT_EXACT_2.matches(&d)
                        || crate::card_query::catalog::ex7_062::TRAIT_EXACT_3.matches(&d))
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&EOT_PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &EOT_PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(pos).cloned() else {
            return Ok(Outcome::Nothing);
        };
        // "play 1 card … from your trash" — `Op::PlayCardFromZone` routes by type: a Digimon/Tamer ENTERS
        // the field, an Option is USED (its `[Main]` runs, then trash). `free: true` waives the cost.
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-062",
    name: "ヘヴィーメタルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        // §4-24 dual-colour Purple/Red Lv.5 cost 5 = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Dark Dragon]/[Evil Dragon] trait: Cost 4 — "/" OR
        // → two trait lines (colour-agnostic).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["魔竜型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 4,
            traits: &["邪竜型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL_DRAGON, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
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
                "[When Digivolving] Trash 2 cards in your hand. Then, delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【進化時】自分の手札2枚を破棄する。その後、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【進化時】廢除我方手牌2張。之後，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【进化时】丢弃我方的2张手牌。此后，消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] You may play 1 card with the [Evil], [Dark Dragon] or [Evil Dragon] trait and a play cost of 8 or less from your trash without paying the cost. For each card in your hand, remove 1 from this effect's play cost maximum.",
                "【自分のターン終了時】[ターンに1回]自分のトラッシュから、特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つ登場コスト8以下のカード1枚をコストを支払わずに登場できる。自分の手札1枚ごとに、この効果の登場コスト上限-1。",
                "【我方回合結束時】［每回合1次］從我方廢卡區中，1張擁有「小悪魔型」/「魔龍型」/「邪龍型」特徵登場消耗值8以下的卡片不需耗費消耗值即可登場。我方手牌每有1張卡片，此效果的登場消耗值上限-1。",
                "【我方的回合结束时】[每回合1次]可以从我方的废弃区中，不支付费用登场1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征且登场费用不高于8的卡牌。我方每持有1张手牌，此效果的登场费用上限-1。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FODDER: CardDef = CardDef {
        number: "T-FOD",
        name: "Foddermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A ≤13000 DP opponent Digimon (the [When Digivolving] delete target).
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A >13000 DP opponent Digimon (never a target).
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    // An [Evil Dragon]-trait Digimon with play cost 5 (the EoT trash-play target when cap ≥ 5).
    static ED5: CardDef = CardDef {
        number: "T-ED5",
        name: "EvilDragon5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::EVIL_DRAGON],
        ..CardDef::EMPTY
    };
    // A Lv.5 for HeavyMetaldramon to sit over so its stack is realistic.
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // The engine file carried Red/Green — the `_P3` promo face's values, which the crawler had let
    // overwrite the card's own PurpleRed line. Swap Purple back to Green above to fail: a purple
    // Lv.5 loses a digivolution the card grants, and a green one gains one it does not.
    // (T-G5 carries no [Dark Dragon]/[Evil Dragon] trait, so the special-condition lines cannot
    // stand in for the colour line and make this assertion pass for the wrong reason.)
    #[test]
    fn the_standard_lines_are_the_printed_purple_and_red() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &GREEN5, &LV5]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-P5"])); // purple Lv.5
        g.players[0].battle.push(inst(2, &["T-LV5"])); // red Lv.5
        g.players[0].battle.push(inst(3, &["T-G5"])); // green Lv.5
        g.players[0].hand = vec!["EX7-062".into()];
        g.players[0].deck = vec!["T-P5".into()]; // §8-1-3 bonus draw source
        let legal = legal_actions(&g, &reg).expect("board query settles");
        for (target, what) in [(1, "purple Lv.5"), (2, "red Lv.5")] {
            assert!(
                legal.contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target,
                }),
                "a {what} rides the printed cost-5 line"
            );
        }
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 3,
            }),
            "a traitless green Lv.5 has no line to ride — green is the _P3 face's colour"
        );
    }

    // [When Digivolving] via a real Digivolve: trashes 2 hand cards, then deletes an opponent Digimon
    // with DP ≤ this Digimon's LIVE effective DP (13000): the 9000 one is deletable, the 15000 one is
    // not.
    //
    // The 15000 one surviving is NOT by itself evidence of the DP cap — a script that only ever names
    // iid 20 leaves iid 21 standing whether or not it was ever excludable, and dropping `max_dp`
    // outright used to keep this test green. So the OPTION LIST is what gets asserted: the question
    // the engine asked has to have offered exactly one Digimon.
    #[test]
    fn when_digivolving_trashes_then_deletes_le_dp() {
        let reg = Registry::new(vec![&CARD, &FODDER, &SMALL, &BIG, &LV5]);
        let mut g = base_game();
        g.memory = 10; // above the printed Red Lv.5 line's cost of 5
        g.players[0].battle.push(inst(1, &["T-LV5"]));
        g.players[0].hand = vec!["EX7-062".into(), "T-FOD".into(), "T-FOD".into()];
        g.players[0].deck = vec!["T-FOD".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(20, &["T-SM"])); // 9000 ≤ 13000 → deletable
        g.players[1].battle.push(inst(21, &["T-BG"])); // 15000 > 13000 → safe
        let mut e = Engine::new(g, &reg);
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        assert!(
            legal_actions(e.committed(), e.registry())
                .expect("board query settles")
                .contains(&action)
        );
        let mut r = e.act(action);
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().expect("trash pick").prompt.label.as_ref(),
            Some(TRASH_TWO_PICK.text())
        );
        r = e.answer_choice(Answer::Indices(vec![0, 1]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.game().players[0].hand.len(),
            1,
            "trash completed before delete pick"
        );
        assert_eq!(
            e.game().players[0].trash.len(),
            2,
            "both chosen cards are already trashed"
        );
        let offered = match e
            .decision()
            .expect("delete pick")
            .kind
            .selection_kind()
            .clone()
        {
            DecisionKind::ChooseDigimon { options, .. } => options,
            other => panic!("expected delete pick, got {other:?}"),
        };
        assert_eq!(
            offered,
            vec![20],
            "only the 9000 DP Digimon was ever a legal choice — the 15000 one is above the cap"
        );
        r = e.answer_choice(Answer::Iids(vec![20]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "2 of the 3 hand cards were trashed"
        );
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("EX7-062"),
            "digivolved"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤DP Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the >DP Digimon is safe"
        );
    }

    #[test]
    fn when_digivolving_with_empty_hand_still_deletes() {
        let reg = Registry::new(vec![&CARD, &SMALL, &LV5]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-LV5"]));
        g.players[0].hand = vec!["EX7-062".into()];
        g.players[1].battle.push(inst(20, &["T-SM"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![20])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 20),
            "the delete remains mandatory when no hand card can be trashed"
        );
    }

    // [End of Your Turn][OPT] via a real Pass: with an EMPTY hand the cap is 8, so the [Evil Dragon]
    // cost-5 trash card is played for free.
    #[test]
    fn end_of_turn_plays_evil_dragon_within_cap() {
        let reg = Registry::new(vec![&CARD, &ED5, &FODDER]);
        let mut g = base_game();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX7-062"]));
        g.players[0].hand = vec![]; // cap = 8 − 0 = 8 ≥ 5
        g.players[0].trash = vec!["T-ED5".into()];
        g.players[1].deck = vec!["T-FOD".into(); 5]; // headroom for the opponent's opening draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ED5")),
            "the [Evil Dragon] card entered the field from trash for free"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-ED5"),
            "left the trash"
        );
    }

    // REVERT-PROOF cap arithmetic via a real Pass: with 4 cards in hand the cap is 8 − 4 = 4 < 5, so
    // the cost-5 card is NOT a candidate → the clause does nothing (it stays in the trash).
    #[test]
    fn end_of_turn_cap_excludes_too_expensive_with_full_hand() {
        let reg = Registry::new(vec![&CARD, &ED5, &FODDER]);
        let mut g = base_game();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX7-062"]));
        g.players[0].hand = vec!["T-FOD".into(); 4]; // cap = 8 − 4 = 4 < 5
        g.players[0].trash = vec!["T-ED5".into()];
        g.players[1].deck = vec!["T-FOD".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[]);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ED5"),
            "the cost-5 card exceeds the reduced cap (4) → stays in the trash, untouched"
        );
    }
}
