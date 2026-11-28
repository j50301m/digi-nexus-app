//! EX11-051 Necromon（ネクロモン） — Digimon / Purple / Lv.6 / DP 12000 / play cost 11 / Mega / Virus /
//!   [Ghost]/[LIBERATOR].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   ＜Piercing＞ ＜Execute＞
//!   [On Play] [When Digivolving] [On Deletion] Delete 1 of your opponent's Digimon with the lowest
//!     level. Then, you may play 1 level 4 or lower [Ghost] trait Digimon card from your trash without
//!     paying the cost.
//!   [On Deletion] 1 of your [Ghost] trait Digimon may digivolve into a [Ghost] trait Digimon card in
//!     the hand without paying the cost.
//! [Inherited Effect] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q5904, Q5905, §16-38, §16-7, §4-15.

use crate::card_query::catalog::ex11_051 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_051::LOWEST_PICK;

use crate::decision::prompt::catalog::ex11_051::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_051::SOURCE_PICK;
use crate::decision::prompt::catalog::ex11_051::TARGET_PICK;

/// The `delete_one_lowest_opponent` level metric: the target's EFFECTIVE level, existence
/// preserved. Ruling 57 invariant A (§2-9-2 "no Lv. / Lv.- IS no level" + **Q2807** + **Q3796**):
/// a LEVEL-LESS Digimon has no level, so it neither sets nor ties the level extreme, and with no
/// levelled Digimon on the board there is no lowest level at all. The previous `i32::MAX` sentinel
/// was right only while a levelled rival existed — with none, every candidate tied at the sentinel
/// and ALL of them read as "lowest".
fn level_metric(ctx: &Ctx, iid: Iid) -> CardNumber<i32> {
    ctx.level(&iid)
}

/// A field Digimon top card with the [Ghost] trait.
fn ghost(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex11_051::PRINTED_1.matches(&d)
}

/// "level 4 or lower [Ghost] trait Digimon card" (the trash-play candidate).
fn level4_or_lower_ghost(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex11_051::PRINTED_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`/`[On Deletion]`: delete 1 opponent lowest-level Digimon, then you
/// may play 1 level-≤4 [Ghost] Digimon from your trash for free.
fn delete_then_play_ghost(ctx: &Ctx) -> RunResult {
    match delete_one_lowest_opponent(ctx, level_metric, &LOWEST_PICK)? {
        Outcome::Sequence(ops) if !ops.is_empty() => Ok(Outcome::then_sequence(ops, |ctx, _| {
            play_one_card_from_zones_step(ctx, &[Zone::Trash], level4_or_lower_ghost)
        })),
        _ => play_one_card_from_zones_step(ctx, &[Zone::Trash], level4_or_lower_ghost),
    }
}

/// Ghost targets using the same requirement scope as the evolution op.
fn ghost_digivolve_targets(ctx: &Ctx, host: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex11_051::RESPECT.mode(),
        LineScope::StandardActionRoutes,
        None,
        &ghost,
    )
}

/// `[On Deletion]`: 1 of your [Ghost] Digimon may digivolve into a [Ghost] Digimon card in the hand
/// without paying the cost (EX6-041 free-hand-digivolve idiom, with a chosen source).
fn on_deletion_ghost_digivolve(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Sources: your [Ghost] Digimon that a hand [Ghost] card's printed line accepts.
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            ctx.game.live_top(ctx.registry, iid).is_some_and(|src| {
                src.is_digimon()
                    && src.matches_trait(&query::PRINTED_1)
                    && !ghost_digivolve_targets(ctx, iid.clone()).is_empty()
            })
        })
        .collect();
    // Single optional "may" → labeled yes/no gate (offered only when a full plan exists).
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                ghost_digivolve_targets(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((hand_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Hand,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::ex11_051::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-051",
    name: "ネクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Piercing, Property::Execute],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [On Deletion]",
                "【登場時】【進化時】【消滅時】",
                "【登場時】【進化時】【消滅時】",
                "【登场时】【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [On Deletion] Delete 1 of your opponent's Digimon with the lowest level. Then, you may play 1 level 4 or lower [Ghost] trait Digimon card from your trash without paying the cost.",
                "【登場時】【進化時】【消滅時】最もLv.の低い相手のデジモン1体を消滅させる。その後、自分のトラッシュから、特徴に「ゴースト型」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【進化時】【消滅時】消滅對方1隻Lv.最低的數碼寶貝。之後，從我方廢卡區中，1張擁有「幽靈型」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【进化时】【消灭时】消灭对方1只Lv.数值最低的数码宝贝。此后，可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your [Ghost] trait Digimon may digivolve into a [Ghost] trait Digimon card in the hand without paying the cost.",
                "【消滅時】特徴に「ゴースト型」を持つ自分のデジモン1体を手札の特徴に「ゴースト型」を持つデジモンカードにコストを支払わずに進化できる。",
                "【消滅時】我方1隻擁有「幽靈型」特徵的數碼寶貝不需耗費消耗值即可進化成手牌中擁有「幽靈型」特徵的數碼寶貝卡。",
                "【消灭时】可以不支付费用将我方1只拥有“幽灵型”特征的数码宝贝进化成手牌中拥有“幽灵型”特征的数码宝贝卡牌。",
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
                run: |ctx| delete_then_play_ghost(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_then_play_ghost(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_then_play_ghost(ctx),
            },
        ),
        // The SECOND [On Deletion] box (Q5904: fires simultaneously with the shared box above).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_ghost_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Opponent Digimon at different levels (for the lowest-level pick).
    static OPP_L3: CardDef = CardDef {
        number: "T-O3",
        name: "OppLo",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-O5",
        name: "OppHi",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A level-≤4 [Ghost] trash-play candidate.
    static GHOST4: CardDef = CardDef {
        number: "T-GH4",
        name: "Ghost4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A [Ghost] Lv.3 field source (for the [On Deletion] digivolve).
    static GHOST3_SRC: CardDef = CardDef {
        number: "T-GH3",
        name: "Ghost3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A [Ghost] Lv.4 hand card whose printed line accepts a purple Lv.3 source (cost 3).
    static GHOST4_HAND: CardDef = CardDef {
        number: "T-GH4H",
        name: "Ghost4hand",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };

    // A Purple Lv.5 digivolve source for Necromon's printed line.
    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A wall that beats Necromon's 12000, so it can be killed in a battle it declares. Level 7, so
    // it is never the "lowest level" opponent Digimon.
    static WALL: CardDef = CardDef {
        number: "T-WALL",
        name: "Wallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &OPP_L3,
            &OPP_L5,
            &GHOST4,
            &GHOST3_SRC,
            &GHOST4_HAND,
            &SRC5,
            &WALL,
        ])
    }

    // effect[0] [On Play]: the lowest-level opponent Digimon (Lv.3, not the Lv.5) dies, then the
    // level-≤4 [Ghost] card leaves the trash for the board.
    #[test]
    fn deletes_lowest_then_plays_ghost_from_trash() {
        let reg = reg();
        let mut g = base();
        g.players[0].hand = vec!["EX11-051".into()];
        g.players[0].trash = vec!["T-GH4".into()];
        g.players[1].deck = vec!["T-O5".into(); 3]; // cost 11 vs a capped 10 hands the turn over
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![11],
            "the unique lowest-level Digimon was deleted without a prompt"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH4")),
            "the [Ghost] Digimon came back out of the trash"
        );
        assert!(c.players[0].trash.is_empty());
    }

    // effect[1] [When Digivolving]: the same body off the other timing.
    #[test]
    fn when_digivolving_deletes_lowest_then_plays_ghost() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["EX11-051".into()];
        g.players[0].deck = vec!["T-O5".into(); 3]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-GH4".into()];
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O5"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .map(|i| i.iid)
                .collect::<Vec<_>>(),
            vec![11]
        );
        assert_eq!(c.memory, 10 - 3, "only the digivolve cost");
    }

    /// Kill p0's Necromon (iid 1) in a battle against a 15000 wall, with `hand` as p0's hand, and
    /// run `script` through the two simultaneous `[On Deletion]` boxes (Q5904).
    fn kill_necromon(hand: &[&str], script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base();
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX11-051"]));
        g.players[0].battle.push(inst(2, &["T-GH3"])); // the [Ghost] digivolve source
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-O5".into(); 3];
        g.players[0].trash = vec!["T-GH4".into()];
        g.players[1].battle.push(inst(10, &["T-O3"])); // the lowest-level delete target
        let mut wall = inst(12, &["T-WALL"]);
        wall.suspended = true;
        g.players[1].battle.push(wall);
        let mut e = Engine::new(g, &reg);
        // Round 3 (A10): the leading `Answer::Number` in both scripts accommodates
        // the §15-4-3 picker — assert the FIRST pause really IS the picker, so the script
        // is evidence of the Q5904 ordering window, not a blind offset.
        let mut first: Option<bool> = None;
        act_scripted_with(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(12),
            },
            script,
            |d| {
                if first.is_none() {
                    first = Some(matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }));
                }
            },
        );
        assert_eq!(
            first,
            Some(true),
            "the first pause is the §15-4-3 picker over the two [On Deletion] boxes"
        );
        e.committed().clone()
    }

    // Both [On Deletion] boxes fire together (Q5904), so §15-4-3 asks the order first; then the
    // shared body deletes + replays, and the second box free-digivolves a [Ghost] out of hand.
    #[test]
    fn on_deletion_runs_both_boxes() {
        let c = kill_necromon(
            &["T-GH4H"],
            &[
                Answer::Number(2), // §15-4-3: default queue order
                Answer::Iids(vec![2]),
                Answer::Indices(vec![0]), // replay the trash [Ghost]
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // the hand Ghost and source 2
            ],
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the shared box deleted the lowest-level opponent Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH4")),
            "the shared box replayed the trash [Ghost]"
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Ghost] source");
        assert_eq!(
            src.stack(),
            vec!["T-GH3".to_string(), "T-GH4H".to_string()],
            "the second box digivolved it into the hand [Ghost] card"
        );
        assert_eq!(
            c.memory, 3,
            "both the replay and the digivolve were free (the attack itself costs nothing)"
        );
    }

    // With no [Ghost] card in hand the second [On Deletion] box has no plan — but the §15-4-3
    // picker still offers BOTH boxes (round 2 made two boxes of one off-field card
    // distinguishable, honoring Q5904; lists an inert option marked, never dropped).
    // Take the default order; the plan-less second box then resolves silently.
    #[test]
    fn on_deletion_digivolve_skipped_without_hand_ghost() {
        let c = kill_necromon(
            &[],
            &[
                Answer::Number(2), // §15-4-3: default queue order
                Answer::Bool(true),
                Answer::Indices(vec![0]),
            ],
        );
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Ghost] source");
        assert_eq!(
            src.stack(),
            vec!["T-GH3".to_string()],
            "it never digivolved"
        );
    }
}
