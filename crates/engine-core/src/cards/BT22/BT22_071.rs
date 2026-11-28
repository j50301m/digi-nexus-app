//! BT22-071 Devimon（デビモン） — Digimon / Purple·Red / Lv.4 / DP 6000 / play 5 / Champion / Virus /
//!   [Fallen Angel]/[CS].
//! Digivolve: Purple/Red Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[Flame]/[CS] trait: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Jimmy KEN] from your hand
//!     without paying the cost.
//! [Inherited]
//!   [On Deletion] You may return 1 Digimon card with the [Flame] or [CS] trait from your trash to
//!     the hand.
//! [Security] (none)
//! (no official Q&A for this card)
//!
//! - digivolve: "Purple/Red Lv.3 cost 3" = TWO single-colour OR lines (§4-24); the special condition
//!   "Lv.3 w/[Flame]/[CS]" is an OR-of-traits → TWO single-trait lines cost 2.
//! - effect[0] `[When Digivolving]`: if the controller has ≤1 Tamer, a labeled yes/no gate → play 1
//!   [Jimmy KEN] (a Tamer) from hand for free (`Op::PlayCardFromZone{free}`, BT21-009 idiom).
//! - inherited `[On Deletion][OPT]`: labeled yes/no gate → return 1 [Flame]/[CS] Digimon from trash to
//!   hand (`Op::MoveToHand`).

use crate::card_query::catalog::bt22_071 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_071::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_071::PLAY_PICK;
use crate::decision::prompt::catalog::bt22_071::RETURN_GATE;
use crate::decision::prompt::catalog::bt22_071::RETURN_PICK;

/// The controller's battle-area Tamer count.
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[When Digivolving]`: if ≤1 Tamer, play 1 [Jimmy KEN] from hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "if you have 1 or fewer Tamers"
    }
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// "a Digimon card with the [Flame] or [CS] trait" (the trash return target).
fn flame_or_cs_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt22_071::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt22_071::TRAIT_EXACT_2.matches(&d))
}

/// Inherited `[On Deletion][OPT]`: you may return 1 [Flame]/[CS] Digimon from trash to hand.
fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(flame_or_cs_digimon))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_idx) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-071",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Flame]/[CS]: Cost 2 (OR = two lines).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["火炎型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL, crate::TypeTrait::CS],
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
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Jimmy KEN] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「ジミィKEN」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「吉米肯」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“Jimmy Ken”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may return 1 Digimon card with the [Flame] or [CS] trait from your trash to the hand.",
                "【消滅時】自分のトラッシュから、特徴に「火炎型」/「CS」を持つデジモンカード1枚を手札に戻せる。",
                "【消滅時】從我方廢卡區中，可將1張擁有「火焰型」/「CS」特徵的數碼寶貝卡放回手牌。",
                "【消灭时】可以从我方的废弃区中，将1张拥有“火炎型”/“CS”特征的数码宝贝卡牌放回到手牌中。",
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
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static JIMMY: CardDef = CardDef {
        number: "T-JIM",
        name: "ジミィKEN",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FLAME3: CardDef = CardDef {
        number: "T-FL3",
        name: "フレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::FLAME],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["火炎型"] && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 2)
        );
    }

    // [When Digivolving] with 0 Tamers → play [Jimmy KEN] from hand for free.
    #[test]
    fn digivolving_plays_jimmy_free() {
        let reg = Registry::new(vec![&CARD, &JIMMY, &FLAME3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        // Flame Lv.3 source (special line accepts it); Devimon in hand, Jimmy in hand.
        g.players[0].battle.push(inst(1, &["T-FL3"]));
        g.players[0].hand = vec!["BT22-071".into(), "T-JIM".into()];
        g.players[0].deck = vec!["T-FL3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // pick a digivolve cost line
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-JIM")),
            "Jimmy KEN played from hand for free"
        );
    }

    // Inherited [On Deletion] (effect index 1): when the whole stack (Devimon buried inside)
    // is deleted, you may return a [Flame]/[CS] Digimon from the trash to hand.
    #[test]
    fn inherited_on_deletion_returns_matching_from_trash() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FLAME3, &DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Devimon buried under a top card — its inherited [On Deletion] box is live.
        g.players[0].battle.push(inst(1, &["BT22-071", "T-FL3"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].trash = vec!["T-FL3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the whole stack was deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FL3"),
            "the [Flame] Digimon was returned from trash to hand"
        );
    }
}
