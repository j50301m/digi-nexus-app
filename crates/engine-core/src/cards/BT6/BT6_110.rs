//! BT6-110 Cutting Edge（カッティングエッジ） — White Option, play cost 6.
//! Effect: [Main] You may play 1 level 5 or lower [Eosmon] from your hand without paying its memory
//!         cost. Then, delete 1 of your opponent's Digimon with DP less than or equal to the Digimon
//!         played with this effect.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! References: Q1494.

use crate::card_query::catalog::bt6_110 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_110::DELETE_PICK;
use crate::decision::prompt::catalog::bt6_110::PLAY_PICK;

fn eosmon_le5(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.is_level_at_most(5)
        && query::NAME_EXACT_EOSMON.matches(&def)
}

fn main_body(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "You may play 1 Lv≤5 [Eosmon] from your hand for free" — the labeled gate, then the pick.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(eosmon_le5))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx
        .for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
        )?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&(hand_idx, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    let play = Op::PlayCardFromZone {
        player: p,
        zone: Zone::Hand,
        index: hand_idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    };
    // "Then, delete 1 of your opponent's Digimon with DP ≤ the played Eosmon's DP." — read from the
    // instance the play created, on the board it now stands on (Q1494: its effective DP, so a
    // Tamer's +1000 counts). Nothing played ⇒ nothing to compare ⇒ no delete.
    Ok(Outcome::then_sequence(vec![play], |ctx, applied| {
        let Some(played) = applied.played().first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        // Q1494: the EFFECTIVE DP of the instance that just entered (a Tamer's +1000 counts).
        let cap = ctx.dp(&played);
        Ok(
            match ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_dp(cap),
                false,
                &DELETE_PICK,
            )? {
                Some(target) => Outcome::Sequence(vec![Op::Delete { iid: target }]),
                None => Outcome::Nothing,
            },
        )
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-110",
    name: "カッティングエッジ",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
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
                "[Main] You may play 1 level 5 or lower [Eosmon] from your hand without paying its memory cost. Then, delete 1 of your opponent's Digimon with DP less than or equal to the Digimon played with this effect.",
                "【メイン】自分の手札から、Lv.5以下の「エオスモン」1枚をコストを支払わずに登場できる。その後、この効果で登場したデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【主要】從我方手牌中，使1張Lv.5以下的「厄俄斯獸」不需耗費消耗值即可登場。之後，消滅對方1隻DP值比以此效果登場的數碼寶貝少的數碼寶貝。",
                "【主要】可以从我方的手牌中，不支付费用登场1只等级不高于Lv.5的“厄俄斯兽”。此后，消灭对方1只DP不高于通过此效果所登场数码宝贝DP的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_body(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EOSMON5: CardDef = CardDef {
        number: "T-EOS5",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static EOSMON6: CardDef = CardDef {
        number: "T-EOS6",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // §4-22 colour source: a white Digimon for p0 so this white Option can be USED. Not named
    // [Eosmon], so it is never a play candidate; on p0's field, so never a delete target.
    static WHITE_SRC: CardDef = CardDef {
        number: "T-WSRC",
        name: "Whitesrc",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: play a Lv5 Eosmon (6000 DP), then delete an opp with ≤6000 DP (not the 11000).
    #[test]
    fn main_plays_eosmon_then_deletes_within_its_dp() {
        let reg = Registry::new(vec![&CARD, &EOSMON5, &OPP_SMALL, &OPP_BIG, &WHITE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT6-110".into(), "T-EOS5".into()];
        g.players[0].battle.push(stack_of(1, &["T-WSRC"])); // white colour source for §4-22
        g.players[1].battle.push(stack_of(20, &["T-OS"])); // 6000 (deletable: ≤ 6000)
        g.players[1].battle.push(stack_of(21, &["T-OB"])); // 11000 (not deletable)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play the Eosmon
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])), // delete the 6000
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-EOS5".to_string()]),
            "Eosmon played"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the ≤6000 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 11000 survives the 6000 cap"
        );
    }

    // effect[1] [Security]: activates the same play-then-delete body off a security check — the
    // defender plays their Eosmon (6000 DP) free, then deletes the attacker (DP ≤ 6000).
    #[test]
    fn security_plays_eosmon_then_deletes_the_attacker() {
        let reg = Registry::new(vec![&CARD, &EOSMON5, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-OS"])); // attacker, 6000 DP
        g.players[0].hand = vec!["T-EOS5".into()];
        g.players[0].security = vec!["BT6-110".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-EOS5".to_string()]),
            "Eosmon played from security's own hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the attacker (≤6000 DP) was deleted via [Security]"
        );
    }

    // Declining the play (the "you may") skips the delete entirely (no "Digimon played").
    #[test]
    fn declining_play_skips_delete() {
        let reg = Registry::new(vec![&CARD, &EOSMON5, &OPP_SMALL, &WHITE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].hand = vec!["BT6-110".into(), "T-EOS5".into()];
        g.players[0].battle.push(stack_of(1, &["T-WSRC"])); // white colour source for §4-22
        g.players[1].battle.push(stack_of(20, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline the play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "no Eosmon played → no delete"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-EOS5"),
            "the Eosmon stayed in hand"
        );
    }

    // Q1494: with a Tamer giving all your Digimon +1000, the played 6000 Eosmon reads
    // 7000 on the board, so the delete cap is 7000 — the opponent's 7000 IS a target. The
    // continuation reads the played instance's EFFECTIVE DP after the play, not the printed 6000.
    #[test]
    fn q1494_delete_cap_is_the_played_eosmons_effective_dp() {
        static TAMER_PLUS: CardDef = CardDef {
            number: "T-TAI",
            name: "Plustamer",
            card_type: CardType::Tamer,
            colors: &[Color::White],
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourAll,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
            }],
            ..CardDef::EMPTY
        };
        static OPP_7K: CardDef = CardDef {
            number: "T-O7K",
            name: "Sevenkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EOSMON5, &OPP_7K, &TAMER_PLUS, &WHITE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT6-110".into(), "T-EOS5".into()];
        g.players[0].battle.push(stack_of(1, &["T-WSRC"])); // white colour source for §4-22
        g.players[0].battle.push(stack_of(2, &["T-TAI"])); // +1000 to all your Digimon
        g.players[1].battle.push(stack_of(20, &["T-O7K"])); // 7000: in range only via the +1000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut delete_options = None;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    delete_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        let eos = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-EOS5".to_string()])
            .expect("Eosmon played");
        assert_eq!(
            crate::effective_dp(c, &reg, eos.iid),
            7000,
            "the played Eosmon reads 7000 under the Tamer"
        );
        assert_eq!(
            delete_options,
            Some(vec![20]),
            "the 7000 opponent was offered (cap = the played card's effective DP)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "Q1494: the 7000 opponent was deleted"
        );
    }

    // Only a Lv≤5 Eosmon is a play candidate — a Lv6 Eosmon in hand isn't offered (so no gate).
    #[test]
    fn lv6_eosmon_is_not_a_candidate() {
        let reg = Registry::new(vec![&CARD, &EOSMON6, &OPP_SMALL, &WHITE_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].hand = vec!["BT6-110".into(), "T-EOS6".into()];
        g.players[0].battle.push(stack_of(1, &["T-WSRC"])); // white colour source for §4-22
        g.players[1].battle.push(stack_of(20, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        // Even with a colour source, no Lv≤5 Eosmon → the whole effect is a no-op (no gate, no delete).
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-EOS6"),
            "Lv6 Eosmon untouched"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 20), "no delete");
    }
}
