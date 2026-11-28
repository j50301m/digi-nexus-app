//! BT13-105 Full Moon Meteor Impact（フルムーンメテオインパクト） — Option / Blue / play 8
//! [Effect]
//!   [Main] Return 1 of your opponent's Digimon to the hand. Then, gain 1 memory for every 4 cards in
//!     your opponent's hand.
//! [Inherited] (none)
//! [Security] [Security] Return 1 of your opponent's Digimon to the hand.
//! Q&A: Q2353: memory goes to the controller. Read the opponent's actual hand after the return;
//! an absent or prevented return does not suppress this independent clause.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_105::RETURN_PICK;

fn main_return_and_gain(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RETURN_PICK)? {
        Some(target) => Ok(Outcome::then_sequence(
            vec![Op::ReturnToHand { iid: target }],
            |ctx, _| gain_from_hand(ctx),
        )),
        None => gain_from_hand(ctx),
    }
}

fn gain_from_hand(ctx: &Ctx) -> RunResult {
    let gain = (ctx.game.hand_len(1 - ctx.controller) / 4) as i32;
    Ok(if gain > 0 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: gain,
        }])
    } else {
        Outcome::Nothing
    })
}

// [Security]: only the return (no memory clause).
fn security_return(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &RETURN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-105",
    name: "フルムーンメテオインパクト",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(8),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Return 1 of your opponent's Digimon to the hand.",
                "【セキュリティ】相手のデジモン1体を手札に戻す。",
                "【安全區】將對方1隻數碼寶貝放回手牌。",
                "【安防】将对方的1只数码宝贝放回到其手牌中。",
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
                "[Main] Return 1 of your opponent's Digimon to the hand. Then, gain 1 memory for every 4 cards in your opponent's hand.",
                "【メイン】相手のデジモン1体を手札に戻す。その後、相手の手札4枚ごとに、メモリー+1。",
                "【主要】將對方1隻數碼寶貝放回手牌。之後，對方每有4張手牌，記憶體+1。",
                "【主要】将对方的1只数码宝贝放回到其手牌中。此后，对方每持有4张手牌，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_return_and_gain(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // [Main]: return an opp Digimon; the opponent has 7 cards in hand → after the return 8 → +2 memory.
    #[test]
    fn main_returns_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT13-105".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        g.players[1].hand = vec!["T-FOE".into(); 7]; // 7 + 1 returned = 8 → 8/4 = 2
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon returned"
        );
        assert_eq!(
            c.players[1].hand.len(),
            8,
            "the returned Digimon is in the opponent's hand"
        );
        // Net = start − the §9-1-9 use cost (8) + the +2 gain (8 post-return cards / 4).
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 8 + 2,
            "−8 use cost, then +2 memory (8 cards / 4)"
        );
    }

    // [Security]: just return an opp Digimon (no memory).
    #[test]
    fn security_returns_only() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-SRC"])); // p1 attacker
        g.players[0].security = vec!["BT13-105".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "security returned the attacker"
        );
    }
    #[test]
    fn no_enemy_still_counts_the_existing_opponent_hand() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT13-105".into()];
        g.players[1].hand = vec!["T-FOE".into(); 8];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.game().memory, 2);
        assert_eq!(e.game().players[1].hand.len(), 8);
    }
}
