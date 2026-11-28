//! BT11-004 Tanemon（タネモン） — Green Digi-Egg, Lv.2, In-Training, [Bulb].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play a green Tamer, ＜Draw 1＞. (Draw 1 card from
//!            your deck.)
//! Security: (none)

use crate::cards::prelude::*;

fn when_play_green_tamer_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "When YOU play …"
        }
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| d.has_color(Color::Green))
        {
            return false; // "a green Tamer"
        }
        true
    })
}

fn when_play_green_tamer(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-004",
    name: "タネモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Green],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play a green Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】[ターンに1回]緑の自分のテイマーが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方綠色馴獸師登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方的绿色驯兽师登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(when_play_green_tamer_trigger)),
            run: |ctx| when_play_green_tamer(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GT",
        name: "GreenTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn run_play_tamer(tamer: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &CARRIER, &GREEN_TAMER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-004", "T-CAR"]));
        g.players[0].hand = vec![tamer.into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        e.committed().players[0].hand.len()
    }

    #[test]
    fn draws_when_playing_green_tamer() {
        assert_eq!(run_play_tamer("T-GT"), 1, "playing a green Tamer drew 1");
    }

    #[test]
    fn no_draw_when_playing_non_green_tamer() {
        assert_eq!(run_play_tamer("T-RT"), 0, "a non-green Tamer → no draw");
    }

    // An aura that makes every friendly card ALSO green on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static GREEN_AURA: CardDef = CardDef {
        number: "T-AURA-G",
        name: "Green Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Green)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "when you play a green Tamer" is judged by the played Tamer's CURRENT
    // colour. A printed-red Tamer the board makes green IS a green Tamer — the draw fires. (The
    // printed read answered "red" and drew nothing.)
    #[test]
    fn draws_when_the_played_tamer_is_green_only_by_board_effect() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &RED_TAMER, &GREEN_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-004", "T-CAR"]));
        g.players[0].battle.push(inst(2, &["T-AURA-G"]));
        g.players[0].hand = vec!["T-RT".into()]; // printed RED
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "the played Tamer is green NOW ⇒ drew 1"
        );
    }
    #[test]
    fn departed_green_tamer_still_causes_draw_after_restore() {
        static LEAVING_TAMER: CardDef = CardDef {
            number: "T-LEAVING-GREEN-TAMER",
            card_type: CardType::Tamer,
            colors: &[Color::Green],
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0)),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &LEAVING_TAMER]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 3;
        game.memory = 5;
        game.next_iid = 30;
        game.players[0]
            .battle
            .push(inst(1, &[CARD.number, CARRIER.number]));
        game.players[0].hand = vec![LEAVING_TAMER.number.into()];
        game.players[0].deck = vec![CARRIER.number.into(); 3];
        let mut engine = Engine::new(game, &reg);
        let mut result = engine.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..6 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let DecisionKind::ChoosePendingEffect { options } = &engine.decision().unwrap().kind
            else {
                panic!("unexpected decision: {:?}", engine.decision());
            };
            let choice = options
                .iter()
                .position(|option| option.card == LEAVING_TAMER.number)
                .unwrap_or(0);
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            result = engine.answer_choice(Answer::Number(choice as i32));
        }
        assert_eq!(result, StepResult::Idle);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == LEAVING_TAMER.number)
        );
        assert_eq!(engine.committed().players[0].deck.len(), 2);
    }
}
