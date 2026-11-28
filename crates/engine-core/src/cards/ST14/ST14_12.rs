//! ST14-12 Rivals' Barrage（犬猿の凶弾） — Purple Option, play cost 7.
//! Effect: When this card is trashed from your deck, you may place it in the battle area.
//!         [Main] Delete 1 of your opponent's Digimon with the highest level.
//!         [Main] ＜Delay＞ (After this card is placed, by trashing it the next turn or later,
//!         activate the effect below.)
//!         ・Return 1 purple Digimon card or Tamer card from your trash to your hand.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's Digimon with the highest level.
//!
//! Using this Option resolves its delete effect, then trashes it (§9-1-5, §9-1-9).
//! Only its deck-trash effect places it in battle for a later ＜Delay＞ activation.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st14_12::DELAY_GATE;
use crate::decision::prompt::catalog::st14_12::DELETE_HIGHEST;
use crate::decision::prompt::catalog::st14_12::PLACE_GATE;
use crate::decision::prompt::catalog::st14_12::RETURN_TRASH;

/// M10: delete 1 of the opponent's Digimon with the highest printed level (pick among the tied
/// maximum). `Nothing` if the opponent has no Digimon. Mandatory once a target exists.
fn delete_opponent_highest_level(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let max = CardNumber::highest(opps.iter().map(|i| {
        top_card_def(ctx.game, ctx.registry, i).map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));
    if !max.exists() {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(max),
        false,
        &DELETE_HIGHEST,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

/// On-use `[Main]` delete box.
fn main_delete(ctx: &Ctx) -> RunResult {
    delete_opponent_highest_level(ctx)
}

/// In-battle ＜Delay＞ payload: trash this Option, then return 1 purple Digimon/Tamer from trash.
const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_iid) = ctx.self_iid.clone() else {
            return false; // self-guard: no-op when run on use (not in battle)
        };
        // §16-17: trashing this Option is the ＜Delay＞ activation cost, so the run asks before paying.

        // §15-7-5: the cost is paid even when the trash holds nothing to return.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // "1 purple Digimon card or Tamer card" — an OR over card types the AND-only CardFilter
            // can't express, so build the candidate trash positions directly. §15-8-3-7: read after
            // the cost was paid.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(ctx.controller)
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry.get(c).is_some_and(|d| {
                        d.printed_colors().contains(&Color::Purple)
                            && matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
                    })
                })
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let options: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let picks = ctx.pick_from_cards_prompt(options, 1, 1, &RETURN_TRASH)?;
            let Some(&(trash_idx, _)) = picks.first().and_then(|&j| cands.get(j)) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: ctx.controller,
                zone: CardZone::Trash,
                indices: vec![trash_idx],
            }]))
        }),
    }),
};

/// M9 self-in-deck: when milled, optionally place THIS card into the battle area from the trash.
fn on_deck_trash(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&PLACE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // Use the original source; another same-number copy cannot replace it.
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceOptionFromTrashInBattle {
        player: ctx.controller,
        index: idx,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-12",
    name: "犬猿の凶弾",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with the highest level.",
                "【セキュリティ】最もLv.が高い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻Lv.最高的數碼寶貝。",
                "【安防】消灭对方1只Lv.最高的数码宝贝。",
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
                "[Main] Delete 1 of your opponent's Digimon with the highest level.",
                "【メイン】最もLv.が高い相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻Lv.最高的數碼寶貝。",
                "【主要】消灭对方1只Lv.最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (After this card is placed, by trashing it the next turn or later, activate the effect below.) ・Return 1 purple Digimon card or Tamer card from your trash to your hand.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・自分のトラッシュから、紫のデジモンカードかテイマーカード1枚を手札に戻す。",
                "【主要】《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮的效果） ・從我方廢卡區中，將1張紫色數碼寶貝卡或馴獸師卡放回手牌。",
                "【主要】《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）\n·从我方的废弃区中，将1张紫色数码宝贝卡牌或1张紫色驯兽师卡牌放回手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "deck-trash",
            registrations: &[2],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card is trashed from your deck, you may place it in the battle area.",
                "このカードがデッキから破棄されたとき、このカードをバトルエリアに置ける。",
                "這張卡片從卡組中被廢除時，這張卡片可以放置在戰鬥區。",
                "当此卡牌从卡组中被丢弃时，可以将此卡牌放置到战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
            },
        ),
        Effect::new(
            When::WhenTrashedFromDeck,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Deck,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deck_trash(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_opponent_highest_level(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PFIELD: CardDef = CardDef {
        number: "T-PFIELD",
        name: "Pfieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static PURPD: CardDef = CardDef {
        number: "T-PURPD",
        name: "Purpdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn mill_one(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashTopDeck {
                player: ctx.controller,
                n: 1,
            },
        ]))
    }
    static MILLER: CardDef = CardDef {
        number: "T-MILLER",
        name: "Miller",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_one(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn on_use_deletes_highest_level_and_trashes_the_option() {
        let reg = Registry::new(vec![&CARD, &PFIELD, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-PFIELD"])); // purple field (§4-22 colour req)
        g.players[0].hand = vec!["ST14-12".into()];
        g.players[1].battle.push(stack_of(20, &["T-OPP4"]));
        g.players[1].battle.push(stack_of(21, &["T-OPP6"])); // highest level
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![21])), StepResult::Idle); // delete the Lv.6
        let c = e.committed();
        assert!(c.players[1].battle.iter().all(|i| i.iid != 21)); // highest deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 20)); // the Lv.4 survives
        // §9-1-5: only the mill-triggered effect places this card in battle.
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().map(String::as_str) != Some("ST14-12"))
        );
        assert!(c.players[0].trash.iter().any(|x| x == "ST14-12"));
        assert_eq!(c.memory, 3);
        assert!(c.players[0].hand.is_empty());
    }

    #[test]
    fn delay_payload_returns_purple_digimon_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // The Option sits in the battle area from a PRIOR turn (lockout cleared).
        g.players[0]
            .battle
            .push(stack_of(1, &["ST14-12"]).with_effect_placement());
        g.players[0].trash = vec!["T-PURPD".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // accept the gate
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // return the purple Digimon
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Option trashed
        assert!(c.players[0].hand.iter().any(|x| x == "T-PURPD")); // returned to hand
        assert!(c.players[0].trash.iter().any(|x| x == "ST14-12")); // the trashed Option
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and returns nothing; the Option stays
    // in the battle area, still activatable.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &PURPD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST14-12"]).with_effect_placement());
        g.players[0].trash = vec!["T-PURPD".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("ST14-12")),
            "the Option was not trashed"
        );
        assert!(c.players[0].hand.is_empty(), "nothing returned to hand");
        assert_eq!(c.players[0].trash, vec!["T-PURPD".to_string()]);
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "declining is not an activation — the ＜Delay＞ is still offered"
        );
    }

    #[test]
    fn milled_may_place_in_battle_from_trash() {
        let reg = Registry::new(vec![&CARD, &MILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(2, &["T-MILLER"]));
        g.players[0].deck = vec!["ST14-12".into()]; // top → milled
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // yes, place it
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST14-12"))
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "ST14-12")); // moved out of trash
    }

    #[test]
    fn security_deletes_attackers_highest_level() {
        let reg = Registry::new(vec![&CARD, &OPP4, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 (attacker) has a Lv.4 attacker + a Lv.6; p1's [Security] deletes p0's highest.
        g.players[0].battle.push(stack_of(1, &["T-OPP4"])); // attacker (Lv.4)
        g.players[0].battle.push(stack_of(2, &["T-OPP6"])); // Lv.6 (highest)
        g.players[1].security = vec!["ST14-12".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle); // delete p0's Lv.6
        assert!(e.committed().players[0].battle.iter().all(|i| i.iid != 2));
    }
}
