//! BT13-112 Omnimon（オメガモン） — Digimon / White / Lv.7 / DP 14000 / play 14 / Mega / Vaccine
//! Traits: [Holy Warrior][Royal Knight]
//! Digivolve: Red or Blue Lv.6: Cost 4.
//! [Effect]
//!   [On Play][When Digivolving] You may delete 1 of your opponent's Digimon, or play 1 of each Digimon
//!     with the [Royal Knight] trait and different names from the digivolution cards of your Digimon in
//!     the breeding area without paying the costs. When a Digimon is played by this effect, trash your
//!     Digimon in the breeding area, and all your Digimon gain ＜Rush＞ for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2366 the play branch plays 1 of EACH distinct-named [Royal Knight] among the target dv-cards
//!   (leave duplicates of an already-played name); the activating Omnimon is NOT itself a dv-card, so a
//!   same-named [Omnimon] UNDER a breeding Digimon IS playable. Q2367 choose the whole play branch — attempt every
//!   playable distinct-named RK or none (a pure-model enumeration in `run`, no per-card pick). Q2368
//!   "trash your Digimon in the breeding area" also trashes the remaining dv-cards under it. Q2369 an
//!   ＜Overflow＞ ACE among the trashed breeding dv-cards is processed by the normal whole-stack leave.
//!
//! References: §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_112::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_112::MODE_DELETE;
use crate::decision::prompt::catalog::bt13_112::MODE_NONE;
use crate::decision::prompt::catalog::bt13_112::MODE_PLAY;
use crate::decision::prompt::catalog::bt13_112::MODE_PROMPT;
use crate::decision::prompt::catalog::bt13_112::SAME_NAME_PICK;

/// A breeding Digimon's [Royal Knight]-trait under-card: (host iid, stack index, card id, name
/// identity key). The key, not the printed string: 完全同一名称 makes two cards printing one
/// collision name different names, so they are two names to play, not one.
fn breeding_rk_under_cards(ctx: &Ctx) -> Vec<(Iid, usize, CardId, crate::NameIdentity<'static>)> {
    let p = ctx.controller;
    let mut out = Vec::new();
    {
        for inst in ctx.game.breeding(p) {
            for (pos, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
                if d.is_digimon_card()
                    && crate::card_query::catalog::bt13_112::TRAIT_EXACT_1.matches(&d)
                {
                    out.push((inst.iid(), pos, source_id.to_string(), d.name_identity()));
                }
            }
        }
    }
    out
}

/// Q2366/Q2367: play one copy of every distinct name; the player chooses between versions.
fn distinct_named_rk_plays(ctx: &Ctx) -> Result<Vec<SelectedUnderCard>, NeedDecision> {
    let hosts: Vec<_> = ctx
        .game
        .breeding(ctx.controller)
        .map(|inst| inst.iid())
        .collect();
    ctx.for_play(
        ctx.controller,
        CardZone::Under,
        ctx.choose_distinct_named_under_cards_prompt(
            &hosts,
            |d| {
                d.is_digimon_card()
                    && crate::card_query::catalog::bt13_112::TRAIT_EXACT_1.matches(&d)
            },
            &SAME_NAME_PICK,
        ),
    )
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let opp_targets = ctx.all_digimons(Filter::opponent_digimon());
    // Whether the play branch is available is a pure read — the "which copy" question only comes
    // after the branch is chosen.
    let can_delete = !opp_targets.is_empty();
    let can_play = !breeding_rk_under_cards(ctx).is_empty();
    if !can_delete && !can_play {
        return Ok(Outcome::Nothing);
    }
    // Build the mode list dynamically: delete (if available), play (if available), then "do neither".
    // Track the index of each branch rather than string-matching.
    let mut mode_pts: Vec<&PromptRef> = Vec::new();
    let mut delete_idx: Option<usize> = None;
    let mut play_idx: Option<usize> = None;
    if can_delete {
        delete_idx = Some(mode_pts.len());
        mode_pts.push(&MODE_DELETE);
    }
    if can_play {
        play_idx = Some(mode_pts.len());
        mode_pts.push(&MODE_PLAY);
    }
    let none_idx = mode_pts.len();
    mode_pts.push(&MODE_NONE);
    let choice = ctx.pick_mode_prompt(&mode_pts, &MODE_PROMPT)?;
    if Some(choice) == delete_idx {
        let Some(t) = ctx
            .pick_from_iids_prompt(opp_targets, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
    } else if Some(choice) == play_idx {
        // Q2367: every distinct name is attempted before the breeding host is trashed.
        let plays = distinct_named_rk_plays(ctx)?;
        if plays.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let mut hosts: Vec<Iid> = plays.iter().map(|card| card.host()).collect();
        hosts = hosts.into_iter().fold(Vec::new(), |mut unique, iid| {
            if !unique.contains(&iid) {
                unique.push(iid);
            }
            unique
        });
        let ops = Simultaneous::PlayWithoutPaying {
            sources: plays
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
        Ok(Outcome::then_sequence(ops, move |ctx, applied| {
            if applied.played().is_empty() {
                return Ok(Outcome::Nothing);
            }
            let trash: Vec<Op> = hosts
                .iter()
                .map(|iid| Op::TrashBreedingDigimon { iid: iid.clone() })
                .collect();
            if trash.is_empty() {
                grant_rush(ctx)
            } else {
                Ok(Outcome::then_sequence(trash, |ctx, _| grant_rush(ctx)))
            }
        }))
    } else {
        // "neither" — none_idx or out-of-range
        let _ = none_idx; // suppress unused warning
        Ok(Outcome::Nothing)
    }
}

fn grant_rush(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::Rush),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-112",
    name: "オメガモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    // Q939: the cost-area colour list permits either single source.
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] You may delete 1 of your opponent's Digimon, or play 1 of each Digimon with the [Royal Knight] trait and different names from the digivolution cards of your Digimon in the breeding area without paying the costs. When a Digimon is played by this effect, trash your Digimon in the breeding area, and all your Digimon gain ＜Rush＞ for the turn.",
            "【登場時】【進化時】相手のデジモン1体を消滅させるか、育成エリアの自分のデジモンの進化元から、特徴に「ロイヤルナイツ」を持ち、名称の異なるデジモンカード1枚ずつをコストを支払わずに登場できる。この効果でデジモンを登場させたとき、育成エリアの自分のデジモンを破棄し、このターンの間、自分のデジモン全ては≪速攻≫を得る。",
            "【登場時】【進化時】消滅對方1隻數碼寶貝、或從我方育成區數碼寶貝的進化元中，擁有「皇家騎士」特徵、名稱不同的數碼寶貝卡各1張不需耗費消耗值即可登場。以此效果使數碼寶貝登場時，廢除我方育成區的數碼寶貝，在這個回合，我方數碼寶貝全體獲得《速攻》。",
            "【登场时】【进化时】消灭对方的1只数码宝贝，或可以从我方养成区中的数码宝贝进化源中，不支付费用登场拥有“皇家骑士”特征且名称不同的数码宝贝卡牌各1张。当通过此效果登场数码宝贝时，丢弃我方养成区中的数码宝贝，且本回合中，我方的所有数码宝贝获得《速攻》效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KING: CardDef = CardDef {
        number: "T-KING",
        name: "イグドラシル_7D6",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        form: Form::InTraining,
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ALPHAMON: CardDef = CardDef {
        number: "T-ALPHA",
        name: "アルファモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        // This pending OnPlay runs after Omnimon's entire frame, returning memory to zero
        // so the original final-state assertions observe the same turn's Rush grant.
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 4,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static GALLANTMON: CardDef = CardDef {
        number: "T-GAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] delete branch: delete an opponent Digimon.
    #[test]
    fn on_play_delete_branch() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-FOE"])); // field colour filler — irrelevant
        g.players[0].hand = vec!["BT13-112".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // "delete"
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "delete branch deleted the opponent Digimon"
        );
    }

    // [On Play] play branch: play 1-of-each distinct-named RK from breeding under-cards (all-or-nothing),
    // then trash the breeding Digimon, then all your Digimon gain ＜Rush＞.
    #[test]
    fn on_play_plays_distinct_rk_then_trashes_breeding_and_grants_rush() {
        let reg = Registry::new(vec![&CARD, &KING, &ALPHAMON, &GALLANTMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-112".into()];
        // breeding King Drasil with under-cards: Alphamon, Gallantmon, Alphamon (dup name).
        g.players[0]
            .breeding
            .push(inst(5, &["T-ALPHA", "T-GAL", "T-ALPHA", "T-KING"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                // labels: only "play" + "none" (no opponent Digimon) → "play" is index 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Distinct names Alphamon + Gallantmon played (one Alphamon dup left behind, then trashed with
        // the breeding Digimon).
        let played_names: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(played_names.contains(&"T-ALPHA"), "Alphamon played");
        assert!(played_names.contains(&"T-GAL"), "Gallantmon played");
        // The Omnimon (still in play as the activating card) + the two RK gain ＜Rush＞.
        for i in &c.players[0].battle {
            assert!(
                crate::has_keyword(c, &reg, i.iid, Property::Rush),
                "all your Digimon gain ＜Rush＞"
            );
        }
        // GG5 (Q2368): "trash your Digimon in the breeding area" — the breeding King (and its remaining
        // duplicate-name Alphamon dv-card) is trashed via `Op::TrashBreedingDigimon`.
        assert!(
            c.players[0].breeding.is_empty(),
            "GG5: the breeding Digimon was trashed after a card was played"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-KING"),
            "the breeding King reached the trash"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-ALPHA")
                .count()
                >= 1,
            "the left-behind duplicate Alphamon dv-card was trashed too (Q2368)"
        );
    }

    /// Q2366 says a duplicate NAME stays behind but not WHICH copy — §1-3-6 / §15-11-1 leave that
    /// to the controller. Two [Alphamon] with DIFFERENT card numbers (different effects) are a real
    /// choice; two copies of the same card number are not, and must not raise a pointless question.
    #[test]
    fn two_differently_numbered_cards_of_one_name_are_the_controllers_choice() {
        // A second [Alphamon] card — same NAME, different NUMBER.
        static ALPHAMON_B: CardDef = CardDef {
            number: "T-ALPHA2",
            name: "アルファモン",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            traits: &[crate::TypeTrait::ROYAL_KNIGHT],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &KING,
            &ALPHAMON,
            &ALPHAMON_B,
            &GALLANTMON,
            &FOE,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-112".into()];
        g.players[0]
            .breeding
            .push(inst(5, &["T-ALPHA", "T-GAL", "T-ALPHA2", "T-KING"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut offered: Vec<CardId> = Vec::new();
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = options.clone();
                    let i = options
                        .iter()
                        .position(|c| c == "T-ALPHA2")
                        .unwrap_or_default();
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            offered,
            vec!["T-ALPHA".to_string(), "T-ALPHA2".to_string()],
            "both [Alphamon] cards were offered for the one name"
        );
        let c = e.committed();
        let played: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            played.contains(&"T-ALPHA2"),
            "the [Alphamon] the controller chose was played"
        );
        assert!(
            !played.contains(&"T-ALPHA"),
            "the other [Alphamon] stayed behind (one per name)"
        );
        assert!(played.contains(&"T-GAL"), "Gallantmon played");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-ALPHA"),
            "the copy left behind was trashed with the breeding Digimon (Q2368)"
        );
    }

    // [When Digivolving] fires the shared delete/play handler
    // (the delete branch, here).
    #[test]
    fn when_digivolving_delete_branch() {
        static RED6: CardDef = CardDef {
            number: "T-R6",
            name: "Red6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static BLUE6: CardDef = CardDef {
            number: "T-B6",
            name: "Blue6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &RED6, &BLUE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 4; // digivolution cost 4
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-R6"])); // red Lv.6 source
        g.players[0].battle.push(inst(2, &["T-B6"])); // blue Lv.6 source
        g.players[0].hand = vec!["BT13-112".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // "delete"
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "delete branch deleted the opponent Digimon"
        );
    }

    // Each printed colour permits a normal single-source digivolution.
    #[test]
    fn normal_digivolve_from_a_mono_colour_lv6_source_now_qualifies() {
        static RED6: CardDef = CardDef {
            number: "T-R6",
            name: "Red6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        static BLUE6: CardDef = CardDef {
            number: "T-B6",
            name: "Blue6mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED6, &BLUE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 4;
        g.players[0].battle.push(inst(1, &["T-R6"]));
        g.players[0].battle.push(inst(2, &["T-B6"]));
        g.players[0].hand = vec!["BT13-112".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|action| matches!(action, Action::DnaDigivolve { .. }))
        );
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "a mono-red Lv.6 source qualifies via the normal digivolve line"
        );
        assert!(
            sim.can_digivolve(0, 0, 2),
            "a mono-blue Lv.6 source qualifies via the normal digivolve line"
        );
    }

    #[test]
    fn actual_play_controls_cleanup_and_rush_covers_later_entrants() {
        static LOCK: CardDef = CardDef {
            number: "T-LOCK",
            card_type: CardType::Tamer,
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::NoEffectDigimonPlays,
                condition: RuleEffect::UNCONDITIONAL,
            }],
            ..CardDef::EMPTY
        };
        static PARTIAL: CardDef = CardDef {
            number: "T-PARTIAL",
            card_type: CardType::Tamer,
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::NoEffectDigimonPlays,
                condition: Some(|ctx| ctx.game.battle(1 - ctx.controller).count() >= 2),
            }],
            ..CardDef::EMPTY
        };
        for mode in 0..3 {
            let blocked = mode == 1;
            let reg = Registry::new(vec![
                &CARD,
                &KING,
                &ALPHAMON,
                &GALLANTMON,
                &FOE,
                &LOCK,
                &PARTIAL,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 7;
            g.memory = 10;
            g.next_iid = 100;
            g.players[0].hand = vec!["BT13-112".into()];
            g.players[0]
                .breeding
                .push(inst(5, &["T-ALPHA", "T-GAL", "T-KING"]));
            g.players[0].battle.push(inst(1, &["T-GAL"]));
            if mode == 2 {
                g.players[1].battle.push(inst(6, &["T-PARTIAL"]));
            }
            if blocked {
                g.players[1].battle.push(inst(6, &["T-LOCK"]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            for _ in 0..20 {
                if r == StepResult::Idle {
                    break;
                }
                r = match e
                    .decision()
                    .expect("question")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(false))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(e.game().players[0].breeding.is_empty(), !blocked);
            assert_eq!(
                crate::has_keyword(e.game(), &reg, 1, Property::Rush),
                !blocked
            );
            assert_eq!(
                e.game().players[0].battle.len(),
                match mode {
                    1 => 1,
                    _ => 3,
                }
            );
            let mut after = e.game().clone();
            after.players[0].battle.push(inst(200, &["T-FOE"]));
            assert_eq!(
                crate::has_keyword(&after, &reg, 200, Property::Rush),
                !blocked
            );
        }
    }

    // §2-3-1-4 / Q3824: an ACE card's name IS the name without the ACE, so 「オメガモン」
    // (BT1-084) and 「オメガモンACE」 (BT17-078) are ONE name — one of them is played, not both,
    // and the controller picks which. Keying the set on the printed name plays two.
    #[test]
    fn an_ace_copy_and_its_base_are_one_name_to_play() {
        let reg = Registry::new(vec![
            &CARD,
            &KING,
            &crate::cards::card_bt1_084::CARD,
            &crate::cards::card_bt17_078::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT13-112".into()];
        g.players[0]
            .breeding
            .push(inst(5, &["BT1-084", "BT17-078", "T-KING"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut offered: Vec<CardId> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // No opponent Digimon, so the modes are [play, neither].
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { options, .. } => {
                    if offered.is_empty() {
                        offered = options.clone();
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            offered,
            vec!["BT1-084".to_string(), "BT17-078".to_string()],
            "both copies of the one name were offered, got {offered:?}"
        );
        let c = e.committed();
        let played: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert_eq!(
            played
                .iter()
                .filter(|x| **x == "BT1-084" || **x == "BT17-078")
                .count(),
            1,
            "one 「オメガモン」 entered the battle area, got {played:?}"
        );
    }
}
