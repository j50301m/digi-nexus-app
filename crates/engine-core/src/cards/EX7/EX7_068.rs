//! EX7-068 Wonder Stomp（ワンダーストンプ） — Yellow Option, play cost 2, [LIBERATOR].
//! [Effect]
//!   [Main] ＜Draw 1＞. Then, you may play 1 level 3 Digimon card with the [Puppet] trait from your hand
//!     without paying the cost.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effects.

use crate::cards::prelude::*;

/// The play payoff: a level-3 Digimon with the [Puppet] trait.
fn level3_puppet(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::ex7_068::TRAIT_EXACT_1.matches(&d)
}

fn main_body(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _| play_one_card_from_zones_step(ctx, &[Zone::Hand], level3_puppet),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-068",
    name: "ワンダーストンプ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Security] Activate this card's [Main] effects.",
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
                "[Main] ＜Draw 1＞. Then, you may play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost.",
                "【メイン】≪1ドロー≫。その後、自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【主要】《1抽》。之後，從我方手牌中，1張擁有「玩偶型」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【主要】《抽1张卡》。此后，可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌。",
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

    static PUPPET3: CardDef = CardDef {
        number: "T-PUP3",
        name: "Puppet3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: ＜Draw 1＞, then play a level-3 [Puppet] Digimon from hand free.
    #[test]
    fn main_draws_then_plays_level3_puppet() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX7-068".into()];
        g.players[0].deck = vec!["T-PUP3".into()];
        // The Yellow Digimon supplies the Option color.
        g.players[0].battle.push(inst(30, &["T-FILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut play_gate_seen = false;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if e.decision().expect("decision").prompt.label.as_ref()
                == Some(&GATED_PLAY_PICK_PROMPT)
            {
                play_gate_seen = true;
                assert!(e.game().players[0].deck.is_empty());
                assert_eq!(e.game().players[0].hand, ["T-PUP3"]);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(play_gate_seen, "the newly drawn Puppet is offered");
        let c = e.committed();
        assert!(
            c.players[0].deck.is_empty(),
            "＜Draw 1＞ emptied the 1-card deck"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP3")),
            "the level-3 [Puppet] Digimon was played for free"
        );
    }

    // [Main]: declining the play still keeps the draw.
    #[test]
    fn main_declining_play_still_draws() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX7-068".into()];
        g.players[0].deck = vec!["T-PUP3".into()];
        // The Yellow Digimon supplies the Option color.
        g.players[0].battle.push(inst(30, &["T-FILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut play_gate_seen = false;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if e.decision().expect("decision").prompt.label.as_ref()
                == Some(&GATED_PLAY_PICK_PROMPT)
            {
                play_gate_seen = true;
                assert!(e.game().players[0].deck.is_empty());
                assert_eq!(e.game().players[0].hand, ["T-PUP3"]);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline the play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(play_gate_seen, "the newly drawn Puppet is offered");
        let c = e.committed();
        assert!(c.players[0].deck.is_empty(), "the draw still happened");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP3")),
            "no Puppet played on decline"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUP3"),
            "the Puppet stayed in hand"
        );
    }

    // [Security]: activates the [Main] effects (draw + optional play) on the security owner's turn.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &PUPPET3, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-PUP3"])); // a DP-bearing attacker (FILLER has no DP)
        g.players[0].security = vec!["EX7-068".into()];
        g.players[0].deck = vec!["T-PUP3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut play_gate_seen = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if e.decision().expect("decision").prompt.label.as_ref()
                == Some(&GATED_PLAY_PICK_PROMPT)
            {
                play_gate_seen = true;
                assert!(e.game().players[0].deck.is_empty());
                assert_eq!(e.game().players[0].hand, ["T-PUP3"]);
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(play_gate_seen, "the newly drawn Puppet is offered");
        let c = e.committed();
        assert!(
            c.players[0].deck.is_empty(),
            "[Security] activated the ＜Draw 1＞"
        );
    }
}
