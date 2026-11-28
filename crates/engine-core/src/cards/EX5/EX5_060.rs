//! EX5-060 Dragomon（ダゴモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Aquabeast].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Your opponent plays 1 level 4 or lower Digimon card from their trash
//!     suspended without paying the cost. [On Play] effects on Digimon played by this effect don't
//!     activate.
//!   [All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, you may play 1 purple
//!     Digimon card with a level less than or equal to it from your trash without paying the cost.
//! [Inherited]
//!   ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon, it performs any
//!     security checks it normally would.)
//! [Security] (none)
//!
//! Q&A references: Q3657, Q3658, Q3659.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_060::OPP_PLAY_PICK;
use crate::decision::prompt::catalog::ex5_060::SELF_PLAY_GATE;
use crate::decision::prompt::catalog::ex5_060::SELF_PLAY_PICK;

/// `[On Play]`/`[When Digivolving]`: the opponent plays 1 Lv≤4 Digimon from their trash suspended,
/// free, without firing its [On Play] (mandatory, Q3657).
fn opp_plays_from_trash(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // Eligible = the opponent's Lv≤4 Digimon in their trash. None → nothing to force.
    let has_eligible = ctx.game.trash(opp).iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        })
    });
    if !has_eligible {
        return Ok(Outcome::Nothing);
    }
    // The OPPONENT chooses which (their own private zone, no info leak). Forced 1-of pick.
    let Some(&trash_index) = ctx
        .for_play(
            opp,
            CardZone::Trash,
            ctx.pick_zone_cards_for_prompt(
                opp,
                opp,
                CardZone::Trash,
                CardFilter::any().card_type(CardType::Digimon).max_level(4),
                1,
                1,
                &OPP_PLAY_PICK,
            ),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: opp,
        zone: Zone::Trash,
        index: trash_index,
        payment: Payment::WithoutPaying,
        trigger_on_play: false, // "[On Play] effects on Digimon played by this effect don't activate"
        then_grant: None,
        enters_suspended: true, // "suspended"
    }]))
}

/// effect[2] `[All Turns][OPT]` `When::WhenPlayedByEffect` (OPPONENT side): you may play 1 purple
/// Digimon (level ≤ the level at the play event) from your trash for free.
fn self_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    // Q3658/Q3659: the level is the one at entry.
    let cap = CardNumber::highest(
        ctx.event
            .effect_plays()
            .filter(|play| play.player != ctx.controller)
            .filter_map(|play| play.facts.as_ref())
            .map(|facts| facts.level()),
    );
    if !cap.exists() {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Payability: at least 1 purple Digimon in your trash with level ≤ cap.
    let has_target = ctx.game.trash(p).iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_colors().contains(&Color::Purple)
                && d.printed_level().matches(|l| l <= cap)
        })
    });
    if !has_target {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SELF_PLAY_GATE, |ctx| {
        let Some(&trash_index) = ctx
            .for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_zone_cards_prompt(
                    p,
                    CardZone::Trash,
                    CardFilter::any()
                        .card_type(CardType::Digimon)
                        .color(Color::Purple)
                        .max_level(cap),
                    1,
                    1,
                    &SELF_PLAY_PICK,
                ),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Trash,
            index: trash_index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true, // no suppression on this half
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-060",
    name: "ダゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUABEAST],
    effect_texts: &[
        EffectText {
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
                "[On Play][When Digivolving] Your opponent plays 1 level 4 or lower Digimon card from their trash suspended without paying the cost. [On Play] effects on Digimon played by this effect don't activate.",
                "【登場時】【進化時】相手は相手のトラッシュから、Lv.4以下のデジモンカード1枚をコストを支払わずにレスト状態で登場させる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
                "【登場時】【進化時】對方從對方廢卡區中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可以休息狀態登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
                "【登场时】【进化时】对方从其废弃区中，不支付费用以休息状态登场1张等级不高于Lv.4的数码宝贝卡牌。通过此效果登场的数码宝贝不发动其【登场时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect plays an opponent's Digimon, you may play 1 purple Digimon card with a level less than or equal to it from your trash without paying the cost.",
                "【お互いのターン】［ターンに1回］効果で相手のデジモンが登場したとき、自分のトラッシュから、登場したデジモンのLv.以下の紫のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］對方數碼寶貝因效果登場時，從我方廢卡區中，1張Lv.低於等於登場數碼寶貝紫色的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因效果而登场时，可以从我方的废弃区中，不支付费用登场1张Lv.不高于登场数码宝贝Lv.的紫色数码宝贝卡牌。",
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
                run: |ctx| opp_plays_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| opp_plays_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| self_play_from_trash(ctx),
            },
        ),
    ],
    // inherited ＜Piercing＞.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_SMALL: CardDef = CardDef {
        number: "T-OSM",
        name: "OppSmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Own purple trash Digimon for effect[2].
    static PUR3: CardDef = CardDef {
        number: "T-P3",
        name: "Purplethree",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PUR5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefive",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_piercing_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX5-060", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the carrier gained ＜Piercing＞ from the buried Dragomon"
        );
    }

    // A Purple Lv.4 body — the printed digivolve line's source.
    static PUR4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same forced opponent trash-play off a real Purple
    // Lv.4 digivolution.
    #[test]
    fn when_digivolving_opp_plays_from_trash() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG, &PUR3, &PUR4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["EX5-060".into()];
        g.players[0].deck = vec!["T-P4".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-P3".into()]; // a purple Lv.3 for effect[2]
        g.players[1].trash = vec!["T-OBG".into(), "T-OSM".into()]; // a Lv.6 (no) + a Lv.4 (yes)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0]), // the opponent's forced Lv.4 trash pick
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // own purple Lv.3 from the trash
            ],
        );
        let c = e.committed();
        let played = c.players[1]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-OSM"))
            .expect("the opponent played the Lv.4 from their trash");
        assert!(played.suspended, "…suspended");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "effect[2] played the purple Lv.3 from own trash for free"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            8 - 3,
            "the Purple Lv.4 line cost 3"
        );
    }

    // [On Play]: the opponent plays a Lv≤4 Digimon from their trash (suspended, no [On Play]). Then
    // effect[2] fires (an effect played an opponent's Digimon) and Dragomon's controller may play a
    // purple Digimon (level ≤ the played one's) from their own trash for free.
    #[test]
    fn on_play_opp_plays_then_self_plays() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &OPP_BIG, &PUR3, &PUR5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        // Enough memory that paying Dragomon's cost 7 keeps p0's memory ≥ 0 — otherwise the turn
        // ends and p1's unsuspend phase would unsuspend the just-forced suspended opponent Digimon
        // before the assertion (§6-1-4 turn handover on memory < 0).
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-060".into()];
        g.players[0].trash = vec!["T-P5".into(), "T-P3".into()]; // a Lv.5 (too big) + a Lv.3 (ok)
        g.players[1].trash = vec!["T-OBG".into(), "T-OSM".into()]; // a Lv.6 (no) + a Lv.4 (yes)
        let opp_before = g.players[1].battle.len();
        let own_before = g.players[0].battle.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    // Prefer the Lv.4 opp card / the Lv.3 own card; pick index 0 works for both here.
                    let idx = options
                        .iter()
                        .position(|c| c == "T-OSM" || c == "T-P3")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.len() > opp_before
                && c.players[1]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-OSM")),
            "the opponent played the Lv.4 from their trash"
        );
        let opp_tok = c.players[1]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-OSM"));
        assert!(
            opp_tok.unwrap().suspended,
            "the opponent's Digimon entered suspended"
        );
        // effect[2]: Dragomon (top) + the played Lv.3 → own field grew by 2 (Dragomon + the Lv.3).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "own controller played a purple Lv.3 (≤ Lv.4) from their trash"
        );
        assert!(c.players[0].battle.len() >= own_before + 2);
    }

    // Q3658/3659 snapshot: effect[2] can only reach level ≤ the just-played Digimon. A Lv.4 played by
    // the opponent lets a Lv.3 in but NOT a Lv.5 (the Lv.5 stays in the trash).
    #[test]
    fn self_play_bounded_by_snapshot_level() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL, &PUR3, &PUR5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-060".into()];
        g.players[0].trash = vec!["T-P5".into()]; // ONLY a Lv.5 → nothing ≤ the Lv.4 opp play
        g.players[1].trash = vec!["T-OSM".into()]; // a Lv.4
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_self_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_self_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_self_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !saw_self_gate,
            "no self-play gate — the only own trash card (Lv.5) exceeds the snapshot"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-P5".to_string()),
            "the Lv.5 stayed in the trash"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
