//! EX7-009 Lavorvomon（ラヴォーボモン） — Red Digimon, Lv.4, DP 4000, play cost 5, Champion, Virus, [Rock Dragon].
//! Digivolve: Red/Black Lv.3: Cost 2 (§4-24 dual-colour = TWO single-colour OR lines).
//! [Effect]
//!   [On Play] Return 1 card with the [Machine Dragon] or [Sky Dragon] trait or 1 [Hina Kurihara] from
//!     your trash to the hand.
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Hina Kurihara] from your hand
//!     without paying the cost.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex7_009 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_009::PLAY_HINA_GATE;
use crate::decision::prompt::catalog::ex7_009::RETURN_TRASH;

/// A trash-return candidate: a [Machine Dragon]/[Sky Dragon] trait card OR a [Hina Kurihara].
fn return_candidate(d: LiveCard<'_>) -> bool {
    // Bare-bracket [Hina Kurihara] = EXACT card-name match (§2-3-1-2).
    query::PRINTED_1.matches(&d)
        || (crate::card_query::catalog::ex7_009::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex7_009::TRAIT_EXACT_2.matches(&d))
}

/// "1 [Hina Kurihara]" — a bare-bracket name reference (alias-aware).
fn is_hina(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// `[On Play]`: return 1 matching card from the trash to the hand (mandatory; fizzles if none).
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(return_candidate))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((idx, _)) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_TRASH)?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// `[When Digivolving]`: if you have 1 or fewer Tamers, you may play 1 [Hina Kurihara] from hand free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_hina, &PLAY_HINA_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-009",
    name: "ラヴォーボモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    // §4-24 dual-colour Red/Black Lv.3 cost 2 = two single-colour OR lines.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ROCK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Return 1 card with the [Machine Dragon] or [Sky Dragon] trait or 1 [Hina Kurihara] from your trash to the hand.",
                "【登場時】自分のトラッシュから、特徴に「機竜型」/「天竜型」を持つカードか「栗原ヒナ」1枚を手札に戻す。",
                "【登場時】從我方廢卡區中，將1張擁有「機龍型」/「天龍型」特徵的卡片或「栗原陽菜」放回手牌。",
                "【登场时】从我方的废弃区中，将1张拥有“机龙型”/“天龙型”特征的卡牌或1张“栗原阳菜”放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Hina Kurihara] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「栗原ヒナ」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「栗原陽菜」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“栗原阳菜”。",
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
                run: |ctx| on_play(ctx),
            },
        ),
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

    static MACHDRA: CardDef = CardDef {
        number: "T-MACH",
        name: "Machドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::MACHINE_DRAGON],
        ..CardDef::EMPTY
    };
    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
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

    // A red Lv.3 host to digivolve Lavorvomon onto (its printed Red Lv.3 line, cost 2).
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: return the [Machine Dragon] card from the trash (the Hina is the alternative).
    #[test]
    fn on_play_returns_matching_trash_card() {
        let reg = Registry::new(vec![&CARD, &MACHDRA, &HINA, &JUNK]);
        let mut g = base_game();
        g.memory = 8; // above the play cost 5
        g.players[0].hand = vec!["EX7-009".into()];
        // Trash: [0]=junk (no match), [1]=machdramon (match), [2]=hina (match).
        g.players[0].trash = vec!["T-JUNK".into(), "T-MACH".into(), "T-HINA".into()];
        let mut e = Engine::new(g, &reg);
        // Candidates are [machdramon, hina] → option 0 = machdramon.
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-MACH".to_string()],
            "the [Machine Dragon] card came back to hand"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-JUNK".to_string(), "T-HINA".to_string()],
            "only that card left the trash"
        );
    }

    // [On Play] with no matching trash card → fizzles (no pause at all).
    #[test]
    fn on_play_fizzles_without_candidate() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].hand = vec!["EX7-009".into()];
        g.players[0].trash = vec!["T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing returned");
        assert_eq!(c.players[0].trash, vec!["T-JUNK".to_string()]);
    }

    // [When Digivolving] with ≤1 Tamer → the gate offers a free [Hina Kurihara] play from hand.
    #[test]
    fn when_digivolving_plays_hina_with_few_tamers() {
        let reg = Registry::new(vec![&CARD, &HINA, &JUNK, &RED3]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[0].hand = vec!["EX7-009".into(), "T-HINA".into()];
        g.players[0].deck = vec!["T-JUNK".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-HINA".to_string()]),
            "[Hina Kurihara] entered the field"
        );
        assert_eq!(
            c.memory,
            8 - 2,
            "only the digivolution cost 2 was paid — Hina came in free"
        );
    }

    // [When Digivolving] with 2 Tamers already in play → the clause is gated off (no offer).
    #[test]
    fn when_digivolving_blocked_by_two_tamers() {
        let reg = Registry::new(vec![&CARD, &HINA, &JUNK, &RED3]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[0].battle.push(inst(2, &["T-HINA"])); // a Tamer in play
        g.players[0].battle.push(inst(3, &["T-HINA"])); // a second Tamer → count 2
        g.players[0].hand = vec!["EX7-009".into(), "T-HINA".into()];
        g.players[0].deck = vec!["T-JUNK".into()];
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
        assert_eq!(
            c.players[0].hand,
            vec!["T-HINA".to_string(), "T-JUNK".to_string()],
            "Hina stayed in hand (plus the §8-1-3 draw)"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
