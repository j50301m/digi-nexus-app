//! EX4-017 Gaogamon（ガオガモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / Champion / Data / [Beast].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] Return 1 of your opponent's level 3 Digimon to its owner's hand.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When an effect adds cards to your opponent's hand, gain 1 memory.
//! [Security] (none)
//!
//! - effect[0] `[When Digivolving]`: return 1 opponent LEVEL-3 Digimon to its owner's hand (mandatory
//!   when any exist).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_017::RETURN_PICK;

fn when_digivolving_return_lv3(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    match ctx.pick_digimon_prompt(filter, false, &RETURN_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// inherited `[Your Turn][Once Per Turn]` `When::OpponentCardAddedToHand`: an effect grew the
/// opponent's hand on your turn → gain 1 memory.
fn inherited_opp_hand_grew(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::CardAddedToHand { player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if player == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-017",
    name: "ガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Return 1 of your opponent's level 3 Digimon to its owner's hand.",
                "【進化時】Lv.3の相手のデジモン1体を手札に戻す。",
                "【進化時】將對方1隻Lv.3的數碼寶貝放回手牌。",
                "【进化时】将对方1只Lv.3的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect adds cards to your opponent's hand, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手の手札が効果で増えたとき、メモリー+1。",
                "【我方回合】［每回合1次］對方的手牌因效果增加時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的手牌因效果而增加时，内存值+1。",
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
                run: |ctx| when_digivolving_return_lv3(ctx),
            },
        ),
        Effect::new(
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_hand_grew(ctx),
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
    static LV3_FOE: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4_FOE: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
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

    // A Tamer whose [Main] makes the OPPONENT draw — an EFFECT add to their hand.
    static GIVER: CardDef = CardDef {
        number: "T-GIVER",
        name: "Givermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn][OPT] (effect index 1): an effect growing the opponent's hand on your
    // turn gains you 1 memory.
    #[test]
    fn inherited_opponent_hand_growth_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV3_FOE, &LV4_FOE, &GIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-017", "T-L4"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-GIVER"]));
        g.players[1].deck = vec!["T-L3".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "the opponent's hand grew by effect"
        );
        assert_eq!(c.memory, 6, "…so the inherited box gained 1 memory");
    }

    #[test]
    fn digivolving_returns_only_level_3_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV3_FOE, &LV4_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // blue Lv.3 source
        g.players[0].hand = vec!["EX4-017".into()];
        g.players[0].deck = vec!["T-SRC".into(), "T-SRC".into()];
        g.players[1].battle.push(inst(10, &["T-L3"])); // level 3 — returnable
        g.players[1].battle.push(inst(11, &["T-L4"])); // level 4 — NOT a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only Lv.3 is a target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 opponent was returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 opponent stayed"
        );
    }
}
