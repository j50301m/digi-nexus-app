//! EX5-069 Biting Crush（ロストルム） — Option / Purple / play cost 8.
//! [Effect]
//!   [Main] By trashing 1 card in your hand, delete 1 of your opponent's level 6 or lower Digimon. If
//!     this effect trashed a card with the [Seven Great Demon Lords] trait, place this card in the
//!     battle area.
//!   [All Turns] When an effect plays an opponent's Digimon, ＜Delay＞.
//!     ・You may play 1 [Leviamon] from your trash without paying the cost.
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q3674 — "[Seven Great Demon Lords] trait" refers to the card trashed FROM YOUR HAND (not the
//!   deleted opponent Digimon). Q3675 — the ＜Delay＞ is optional (trash THIS card in the battle area
//!   to activate; you can decline). Q3676 — a Digimon played into the BREEDING area does NOT trigger
//!   the ＜Delay＞ (intrinsic: `PlayedByEffect` fires only for battle-area effect-plays). Q3678 — the
//!   ＜Delay＞ also triggers when ONE OF YOUR OWN effects plays an opponent's Digimon (the trigger keys
//!   on the PLAYED Digimon's owner, not the effect's owner).
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[2] `[Security]`: the SAME `[Main]` body runs (the marker op is handled by the §13 check
//!   flow, so a trashed-[Seven Great Demon Lords] card still places this Option in the battle area).
//!
//! References: §15-7-2, §16-17.

use crate::card_query::catalog::ex5_069 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_069::DELAY_GATE;
use crate::decision::prompt::catalog::ex5_069::DELAY_PICK;
use crate::decision::prompt::catalog::ex5_069::DELETE_PICK;
use crate::decision::prompt::catalog::ex5_069::MAIN_GATE;
use crate::decision::prompt::catalog::ex5_069::TRASH_PICK;

/// `[Main]` (also `[Security]`): trash 1 hand card, delete 1 opponent Lv.6-or-lower Digimon, and — if
/// the trashed card carried [Seven Great Demon Lords] — place this Option in the battle area.
static BITING_CRUSH_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let trashed_sgdl = input.paid().is_some_and(|paid| {
            paid.trashed_hand_cards(ctx.registry)
                .any(|d| crate::card_query::catalog::ex5_069::TRAIT_EXACT_1.matches(&d))
        });
        {
            let mut ops: Vec<Op> = Vec::new();
            // "delete 1 of your opponent's level 6 or lower Digimon."
            if let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(6),
                false,
                &DELETE_PICK,
            )? {
                ops.push(Op::Delete { iid });
            }
            // "If this effect trashed a card with the [Seven Great Demon Lords] trait, place this
            // card in the battle area." (The marker op is resolved by `use_option` / the §13 check
            // flow.)
            if trashed_sgdl {
                ops.push(Op::PlaceThisOptionInBattle);
            }
            Ok(ops_or_nothing(ops))
        }
    }),
});

/// The [Leviamon] cards in your trash, with their trash indices.
fn leviamon_in_trash(ctx: &Ctx, p: usize) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_LEVIAMON.matches(&d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[All Turns]` ＜Delay＞ (live while placed in the battle area): when an effect plays an OPPONENT's
/// Digimon, optionally trash this Option to play 1 [Leviamon] from your trash for free.
const DELAY_WHEN_OPP_PLAYED_BY_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if !ctx.event.effect_plays().any(|play| {
            let &CardPlayFacts { player, .. } = play.receipt();
            // "an effect plays an OPPONENT's Digimon" — the PLAYED Digimon's owner is the opponent (Q3678: it
            // does not matter whose effect played it).
            if player == ctx.controller {
                return false;
            }
            true
        }) {
            return false;
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: can't activate the turn this card entered the battle area (fail-closed if the
        // instance can't be found).
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // ＜Delay＞ is optional (Q3675). §15-7-5: the §16-17 trash cost stands on its own — whether a
        // [Leviamon] is in the trash to play is read after it is paid.

        // §16-17: trash this card (the activation cost) first, then the free play.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // "You may play 1 [Leviamon] from your trash without paying the cost." §15-8-3-7: read on
            // the board the cost left behind.
            let cands = leviamon_in_trash(ctx, p);
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            if opts.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Trash,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &DELAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-069",
    name: "ロストルム",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(8),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By trashing 1 card in your hand, delete 1 of your opponent's level 6 or lower Digimon. If this effect trashed a card with the [Seven Great Demon Lords] trait, place this card in the battle area.",
                "【メイン】自分の手札を1枚破棄することで、Lv.6以下の相手のデジモン1体を消滅させる。この効果で特徴に「七大魔王」を持つカードを破棄したなら、このカードをバトルエリアに置く。",
                "【主要】廢除我方手牌1張，消滅對方1隻Lv.6以下的數碼寶貝。若以此效果廢除擁有「七大魔王」特徵的卡片，將此卡片放置在戰鬥區。",
                "【主要】可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.6的数码宝贝。若通过此效果丢弃了拥有“七大魔王”特征的卡牌，则将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an effect plays an opponent's Digimon, ＜Delay＞. ・ You may play 1 [Leviamon] from your trash without paying the cost.",
                "【お互いのターン】効果で相手のデジモンが登場したとき、≪ディレイ≫。・自分のトラッシュから、「リヴァイアモン」1枚をコストを支払わずに登場できる。",
                "【雙方回合】對方數碼寶貝因效果登場時，《延遲》。・從我方廢卡區中，1張「利維坦獸」不需耗費消耗值即可登場。",
                "【双方的回合】当对方的数码宝贝因效果而登场时，《延迟》。\n・可以从我方的废弃区中，不支付费用登场1张“利维亚兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &BITING_CRUSH_MAIN_STAGES,
        }),
        Effect::staged(
            When::WhenPlayedByEffect,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_WHEN_OPP_PLAYED_BY_EFFECT_STAGES,
            },
        ),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &BITING_CRUSH_MAIN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Lv.6 Digimon — a legal delete target.
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // An opponent Lv.7 Digimon — above the Lv.6 cap (never a delete target).
    static OPP7: CardDef = CardDef {
        number: "T-O7",
        name: "Opp7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    // A [Seven Great Demon Lords] hand card (the place-in-battle trigger).
    static DEMON: CardDef = CardDef {
        number: "T-DEM",
        name: "Demonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LEVIAMON: CardDef = CardDef {
        number: "T-LEV",
        name: "リヴァイアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
        ..CardDef::EMPTY
    };
    // A purple Digimon on your field — satisfies the §4-22 purple colour requirement of the Option.
    static PURP_SRC: CardDef = CardDef {
        number: "T-PS",
        name: "PurpleSrc",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A ＜Delay＞ driver: an Option whose [Main] plays the first Digimon in its controller's trash
    // for free — i.e. it raises `PlayedByEffect` for that player.
    fn opp_summon(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        match ctx.game.trash(p).iter().position(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
        }) {
            Some(i) => Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlayCardFromZone {
                    player: p,
                    zone: Zone::Trash,
                    index: i,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                },
            ])),
            None => Ok(crate::OutcomeData::Nothing),
        }
    }
    static SUMMON: CardDef = CardDef {
        number: "T-SUMMON",
        name: "Summoner",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        color_waiver: Some(|_| true), // test helper: usable regardless of colour source
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| opp_summon(ctx),
        })],
        ..CardDef::EMPTY
    };

    // [Security] (effect index 2): checked off an opponent's attack, the same [Main] body runs from
    // the DEFENDER's seat — a hand card is trashed as the cost and the attacking player's Lv.6
    // Digimon is deleted (their Lv.7 attacker is out of range).
    #[test]
    fn security_trashes_hand_card_and_deletes_lv6() {
        let reg = Registry::new(vec![&CARD, &OPP6, &OPP7, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-O7"])); // the Lv.7 attacker — above the cap
        g.players[1].battle.push(inst(2, &["T-O6"])); // the Lv.6 → deletable
        g.players[0].security = vec!["EX5-069".into()];
        g.players[0].hand = vec!["T-PL".into()]; // a NON-[Seven Great Demon Lords] cost card
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]), // the §15-7-4 gate
                Answer::Indices(vec![0]), // the hand card trashed as the cost
                Answer::Iids(vec![2]),    // the Lv.6 delete target
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the Lv.6 opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 1),
            "the Lv.7 attacker was never a target"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PL".to_string()),
            "the hand card was trashed as the cost"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX5-069")),
            "a non-[Seven Great Demon Lords] cost card leaves the Option unplaced"
        );
    }

    // [Main]: trash a plain card → delete the Lv.6 opponent (the Lv.7 is out of range); no place.
    #[test]
    fn main_trash_and_delete_lv6_or_lower() {
        let reg = Registry::new(vec![&CARD, &OPP6, &OPP7, &PLAIN, &PURP_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-069".into(), "T-PL".into()];
        g.players[0].battle.push(inst(1, &["T-PS"])); // purple colour source
        g.players[1].battle.push(inst(10, &["T-O6"])); // Lv.6 → deletable
        g.players[1].battle.push(inst(11, &["T-O7"])); // Lv.7 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash T-PL
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // delete the Lv.6
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.7 opponent was not a target"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PL"),
            "the hand card was trashed"
        );
        // No [Seven Great Demon Lords] trashed → the Option went to the §9-1-5 trash (not battle).
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX5-069"),
            "the Option was trashed, not placed"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX5-069"))
        );
    }

    // [Main]: trashing a [Seven Great Demon Lords] card places this Option in the battle area (Q3674).
    #[test]
    fn main_places_option_when_demon_lord_trashed() {
        let reg = Registry::new(vec![&CARD, &OPP6, &DEMON, &PURP_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-069".into(), "T-DEM".into()];
        g.players[0].battle.push(inst(1, &["T-PS"])); // purple colour source
        g.players[1].battle.push(inst(10, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash T-DEM
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DEM"),
            "the [Seven Great Demon Lords] card was trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX5-069")),
            "the Option was placed in the battle area"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX5-069"),
            "…and not trashed"
        );
    }

    // [All Turns] ＜Delay＞: while placed (a prior turn), an opponent effect playing an opponent Digimon
    // lets you trash this Option to play a [Leviamon] from the trash for free.
    #[test]
    fn delay_plays_leviamon_when_opp_played_by_effect() {
        let reg = Registry::new(vec![&CARD, &SUMMON, &PLAIN, &LEVIAMON]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) is the turn player
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX5-069"]).with_effect_placement(); // placed a PRIOR turn (§16-17 lock cleared)
        opt.entered_turn = 3;
        g.players[0].battle.push(opt);
        g.players[0].trash = vec!["T-LEV".into()]; // the [Leviamon] to play
        g.players[1].hand = vec!["T-SUMMON".into()];
        g.players[1].trash = vec!["T-PL".into()]; // the opponent's Digimon played by their effect
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
            {
                saw_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the ＜Delay＞
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play T-LEV
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate was offered");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX5-069"),
            "the ＜Delay＞ trashed the placed Option"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LEV".to_string()]),
            "the [Leviamon] was played from the trash for free"
        );
    }

    #[test]
    fn delay_cost_can_decline_play_benefit() {
        let reg = Registry::new(vec![&CARD, &SUMMON, &PLAIN, &LEVIAMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX5-069"]).with_effect_placement();
        opt.entered_turn = 3;
        g.players[0].battle.push(opt);
        g.players[0].trash = vec!["T-LEV".into()];
        g.players[1].hand = vec!["T-SUMMON".into()];
        g.players[1].trash = vec!["T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut saw_paid_pause = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt.intent == PickIntent::MayActivate =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { min: 0, .. } => {
                    saw_paid_pause = true;
                    assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_paid_pause);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX5-069".to_string())
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-LEV".to_string())
        );
    }

    // §16-17: the ＜Delay＞ can't activate the SAME turn the Option was placed.
    #[test]
    fn delay_locked_same_turn_as_placement() {
        let reg = Registry::new(vec![&CARD, &SUMMON, &PLAIN, &LEVIAMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX5-069"]).with_effect_placement();
        opt.entered_turn = 4; // placed THIS turn (== turn_count) → locked
        g.players[0].battle.push(opt);
        g.players[0].trash = vec!["T-LEV".into()];
        g.players[1].hand = vec!["T-SUMMON".into()];
        g.players[1].trash = vec!["T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::YesNo | DecisionKind::Confirm
            ) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "§16-17: no ＜Delay＞ offer the turn the Option was placed"
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stays in the battle area (＜Delay＞ not activated)"
        );
    }

    // §15-7-5 (ruling 99): the §16-17 trash cost stands on its own — with no [Leviamon] anywhere in
    // the trash the ＜Delay＞ gate is still offered. Opting in really trashes this Option, the free
    // play finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_delay_gate_is_offered_with_no_leviamon_in_trash() {
        let reg = Registry::new(vec![&CARD, &SUMMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) is the turn player
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX5-069"]).with_effect_placement(); // placed a PRIOR turn (§16-17 lock cleared)
        opt.entered_turn = 3;
        g.players[0].battle.push(opt);
        g.players[0].trash = vec!["T-PL".into()]; // a Digimon, but no [Leviamon]
        g.players[1].hand = vec!["T-SUMMON".into()];
        g.players[1].trash = vec!["T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_gate = false;
        let mut saw_play_pick = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if d.prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == DELAY_PICK.en)
            {
                saw_play_pick = true;
            }
            if matches!(d.kind, DecisionKind::Optional { .. })
                && (d.prompt.intent == PickIntent::MayActivate)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt.intent == PickIntent::MayActivate =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the ＜Delay＞
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the ＜Delay＞ gate is offered with nothing to play"
        );
        assert!(!saw_play_pick, "…and the free-play pick is never asked");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX5-069"),
            "the cost really was paid — this Option was trashed"
        );
        assert!(
            c.players[0].battle.is_empty(),
            "nothing was played from the trash"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // §15-7-4: declining the gate trashes no hand card and deletes nothing.
    #[test]
    fn declining_the_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP6, &OPP7, &PLAIN, &PURP_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX5-069".into(), "T-PL".into()];
        g.players[0].battle.push(inst(1, &["T-PS"]));
        g.players[1].battle.push(inst(10, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opponent was not deleted"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-PL"),
            "no hand card was trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PL"),
            "the cost card stayed in hand"
        );
    }
}
