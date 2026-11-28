//! BT1-053 Darcmon（ダルクモン） — Yellow Lv.4 Digimon, DP 4000, play cost 4, Champion, [Angel], Vaccine.
//! Digivolve: Lv.3 Yellow: Cost 2.
//! Effect: [Your Turn] When you play a level 3 yellow Digimon, if this Digimon is suspended,
//!         trigger ＜Draw 1＞ (Draw 1 card from your deck).
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn on_yellow_lv3_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn] only
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "When YOU play a Digimon"
        }
        // The played card's current top must be a level-3 yellow Digimon (§4-3-1 incl. field egg).
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| d.is_digimon() && d.is_level(3) && d.has_color(Color::Yellow))
        {
            return false;
        }
        true
    })
}

fn on_yellow_lv3_played(ctx: &Ctx) -> RunResult {
    // "if this Digimon is suspended" — the carrying instance's own suspended state.
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !is_suspended(ctx.game, self_iid) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-053",
    name: "ダルクモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When you play a level 3 yellow Digimon, if this Digimon is suspended, trigger ＜Draw 1＞ (Draw 1 card from your deck).",
            "【自分のターン】黄のLv.3の自分のデジモンが登場したとき、このデジモンがレスト状態なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】我方黃色Lv.3數碼寶貝登場時，此數碼寶貝若為休息狀態，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】当我方Lv.3的黄色数码宝贝登场时，若此数码宝贝处于休息状态，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(on_yellow_lv3_played_trigger)),
            run: |ctx| on_yellow_lv3_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A level-3 yellow Digimon to play (cost 0 so memory stays on p0's side).
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A level-3 RED Digimon (wrong color) to play.
    static R3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn setup(susp: bool, hand: &str) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &Y3, &R3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        let mut darc = stack_of(1, &["BT1-053"]);
        darc.suspended = susp;
        g.players[0].battle.push(darc);
        g.next_iid = 100;
        g.players[0].hand = vec![hand.into()];
        g.players[0].deck = vec!["T-Y3".into()];
        (reg, g)
    }

    #[test]
    fn draws_when_suspended_and_a_yellow_lv3_played() {
        let (reg, g) = setup(true, "T-Y3");
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // The drawn card moved deck → hand (deck shrank by 1).
        assert_eq!(e.committed().players[0].deck.len(), before - 1);
    }

    #[test]
    fn no_draw_when_unsuspended() {
        let (reg, g) = setup(false, "T-Y3");
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), before);
    }

    #[test]
    fn no_draw_when_played_is_wrong_color() {
        let (reg, g) = setup(true, "T-R3");
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), before);
    }

    // An aura that makes every friendly card ALSO yellow on the board (§2-2, the
    // Q1728 "gained colour" — a current fact the print cannot see).
    static YELLOW_AURA: CardDef = CardDef {
        number: "T-AURA-Y",
        name: "Yellow Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Yellow)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "a level 3 yellow Digimon" is judged by the played card's CURRENT
    // colour. A printed-red Lv.3 that the board makes yellow IS a yellow Digimon — the draw
    // fires. (The printed read answered "red" and drew nothing.)
    #[test]
    fn draws_when_played_lv3_is_yellow_only_by_board_effect() {
        let reg = Registry::new(vec![&CARD, &Y3, &R3, &YELLOW_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        let mut darc = stack_of(1, &["BT1-053"]);
        darc.suspended = true;
        g.players[0].battle.push(darc);
        g.players[0].battle.push(stack_of(2, &["T-AURA-Y"]));
        g.next_iid = 100;
        g.players[0].hand = vec!["T-R3".into()]; // printed RED
        g.players[0].deck = vec!["T-Y3".into()];
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().players[0].deck.len(),
            before - 1,
            "the played Lv.3 is yellow NOW, so the ＜Draw 1＞ fires"
        );
    }

    #[test]
    fn played_colour_is_fixed_but_the_carriers_suspended_state_is_live() {
        static LOSES_YELLOW: CardDef = CardDef {
            number: "T-PLAY-LOSE-YELLOW",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(2),
                            },
                            crate::OpData::Suspend {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static GAINS_YELLOW: CardDef = CardDef {
            number: "T-PLAY-GAIN-YELLOW",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::AddColor {
                                targets: vec![
                                    ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                                ],
                                colors: vec![Color::Yellow],
                                duration: crate::DurationData::ThisTurn,
                            },
                            crate::OpData::Suspend {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &Y3, &YELLOW_AURA, &LOSES_YELLOW, &GAINS_YELLOW]);
        for initially_yellow in [false, true] {
            let played = if initially_yellow {
                LOSES_YELLOW.number
            } else {
                GAINS_YELLOW.number
            };
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 10;
            game.players[0].battle.push(stack_of(1, &[CARD.number]));
            if initially_yellow {
                game.players[0]
                    .battle
                    .push(stack_of(2, &[YELLOW_AURA.number]));
            }
            game.players[0].hand = vec![played.into()];
            game.players[0].deck = vec![Y3.number.into(); 3];
            let mut engine = Engine::new(game, &reg);
            let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
            for _ in 0..6 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let DecisionKind::ChoosePendingEffect { options } =
                    &engine.decision().unwrap().kind
                else {
                    panic!("unexpected decision: {:?}", engine.decision());
                };
                let choice = options
                    .iter()
                    .position(|option| option.card == played)
                    .unwrap_or(0);
                let saved = serde_json::to_string(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                result = engine.answer_choice(Answer::Number(choice as i32));
            }
            assert_eq!(result, StepResult::Idle);
            assert!(engine.committed().players[0].battle[0].suspended);
            assert_eq!(
                engine.committed().players[0].deck.len(),
                if initially_yellow { 2 } else { 3 }
            );
        }
    }
}
