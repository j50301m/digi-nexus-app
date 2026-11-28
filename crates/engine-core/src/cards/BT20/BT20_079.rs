//! BT20-079 Necromon（ネクロモン） — Digimon / Purple / Lv.6 / DP 12000 / play cost 12 / digivolve Purple Lv.5:
//!   Cost 4 / Mega / Virus / [Ghost]·[LIBERATOR].
//! [Effect]
//!   ＜Security A.+1＞ ＜Execute＞ (At the end of your turn, this Digimon may attack. At the end of that
//!     attack, delete this Digimon. Your opponent's unsuspended Digimon can also be attacked with this
//!     effect.)
//!   [On Play] [When Digivolving] Delete 1 of your opponent's Digimon with the lowest level.
//!   [On Play] [On Deletion] You may play 1 level 5 or lower Digimon card with the [Ghost] trait from
//!     your trash without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4403 — the [On Play] effects trigger simultaneously; the player chooses the activation order.
//!
//!
//! References: §16-38.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_079::DELETE_LOWEST_LEVEL;
use crate::decision::prompt::catalog::bt20_079::GHOST_PLAY_GATE;

/// A ≤Lv.5 Digimon card with the [Ghost] trait — the trash-play candidate filter.
fn ghost_le5(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.printed_level().matches(|l| l <= 5)
        && crate::card_query::catalog::bt20_079::TRAIT_EXACT_1.matches(&def)
}

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with the lowest level (ties = labeled
/// pick; a single lowest auto-takes).
fn delete_lowest_level(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    // "the lowest level" reads each Digimon's effective level (§4-3-1 field Digimon all have a level).
    let min_lv = CardNumber::lowest(opps.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));
    if !min_lv.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon → skip
    }
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                == min_lv
        })
        .collect();
    if ties.len() == 1 {
        return Ok(match ties.first() {
            Some(only) => Outcome::Sequence(vec![Op::Delete { iid: only.clone() }]),
            None => Outcome::Nothing,
        });
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(ties, 1, 1, &DELETE_LOWEST_LEVEL)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// `[On Play]`/`[On Deletion]`: you may play 1 ≤Lv.5 [Ghost] Digimon from your trash for free.
fn play_ghost_from_trash(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], ghost_le5, &GHOST_PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT20-079",
    name: "ネクロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    properties: &[Property::SecurityAttack(1), Property::Execute],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "delete-lowest",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with the lowest level.",
                "【登場時】【進化時】最もLv.の低い相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻Lv.最低的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "play-ghost",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [On Deletion]",
                "【登場時】【消滅時】",
                "【登場時】【消滅時】",
                "【登场时】【消灭时】",
            )),
            text: PromptText::new(
                "[On Play] [On Deletion] You may play 1 level 5 or lower Digimon card with the [Ghost] trait from your trash without paying the cost.",
                "【登場時】【消滅時】自分のトラッシュから、特徴に「ゴースト型」を持つLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】【消滅時】從我方廢卡區中，1張擁有「幽靈型」特徵Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“幽灵型”特征且等级不高于Lv.5的数码宝贝卡牌。",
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
                run: |ctx| delete_lowest_level(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_lowest_level(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_ghost_from_trash(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_ghost_from_trash(ctx),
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
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_L3: CardDef = CardDef {
        number: "T-L3",
        name: "OppL3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-L5",
        name: "OppL5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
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
    // A p1 [Main] card that deletes p0's Necromon (drives a real deletion → box #3 [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn security_attack_and_execute_icons() {
        assert!(
            CARD.properties.contains(&Property::SecurityAttack(1)),
            "＜Security A.+1＞"
        );
        assert!(
            CARD.properties.contains(&Property::Execute),
            "N1 ＜Execute＞ printed icon"
        );
    }

    // [When Digivolving]: delete the opponent's LOWEST-level Digimon (the Lv.3, not the Lv.5), then the
    // [On Play] ghost-play is offered — decline it (no candidate) and the lowest-level delete stands.
    #[test]
    fn deletes_lowest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_L3, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"])); // a purple Lv.5 source
        g.players[0].hand = vec!["BT20-079".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-L3"])); // Lv.3 → lowest
        g.players[1].battle.push(inst(11, &["T-L5"])); // Lv.5 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the ghost-play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])), // single lowest auto-takes
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 (lowest) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 survives"
        );
    }

    // [On Play]: play a ≤Lv.5 [Ghost] Digimon from the trash for free (gated yes → pick).
    #[test]
    fn on_play_plays_ghost_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &GHOST4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        // Memory ≥ the cost-12 play so memory stays ≥ 0 (turn 0 ends only at memory < 0): otherwise
        // the play flips the turn and opens Necromon's own ＜Execute＞ end-of-turn attack window.
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-079".into()];
        g.players[0].trash = vec!["T-GH4".into()]; // the free-play candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the ghost-play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH4")),
            "the ≤Lv.5 [Ghost] was played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-GH4"),
            "it left the trash"
        );
    }

    // box #0 [On Play]: delete the opponent's lowest-level Digimon, via a real play with an
    // opponent Digimon present (no trash Ghost candidate → the box #2 ghost-play offer skips).
    #[test]
    fn on_play_deletes_lowest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-079".into()];
        g.players[1].battle.push(inst(10, &["T-L3"])); // Lv.3 → lowest
        g.players[1].battle.push(inst(11, &["T-L5"])); // Lv.5 → survives
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 (lowest) was deleted on a plain play"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 survives"
        );
    }

    // box #3 [On Deletion]: when Necromon itself is deleted, you may play a ≤Lv.5 [Ghost] Digimon
    // from the trash for free.
    #[test]
    fn on_deletion_plays_ghost_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &GHOST4, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's [Main] effect deletes p0's Necromon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = -3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-079"])); // Necromon on the field
        g.players[0].trash = vec!["T-GH4".into()]; // the free-play candidate
        g.players[1].battle.push(inst(20, &["T-DEL"])); // the deleter
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 20 },
            &[
                Answer::Iids(vec![1]),
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GH4")),
            "the ≤Lv.5 [Ghost] was played from the trash on Necromon's own deletion"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-GH4"),
            "it left the trash"
        );
    }
}
