//! BT10-044 Angoramon（アンゴラモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Vaccine.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [Your Turn][Once Per Turn] When you play a green Tamer, ＜Draw 1＞. (Draw 1 card from your
//!         deck.)
//! Inherited: [Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)

use crate::cards::prelude::*;

fn on_green_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        // "[Your Turn] when YOU play a green Tamer".
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false;
        }
        let is_green =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Green));
        if !is_green {
            return false;
        }
        true
    })
}

fn on_green_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn inherited_on_opp_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-044",
    name: "アンゴラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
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
                "[Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】[ターンに1回]相手のデジモンがレストしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】［每回合1次］對方的數碼寶貝休息時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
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
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_green_tamer_played_trigger)),
                run: |ctx| on_green_tamer_played(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_opp_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GT",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 5000-DP carrier over a buried Angoramon (the inherited box) that suspends an opponent.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // A [Main] that suspends a chosen opponent Digimon (fires the buried Angoramon reactor).
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let target = ctx
                        .all_digimons(crate::FilterData::opponent_digimon())
                        .into_iter()
                        .next();
                    Ok(match target {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::Suspend { iid }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // effect[0]: playing a GREEN Tamer on your turn draws 1.
    #[test]
    fn green_tamer_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &FILLER]);
        let mut g = base();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT10-044"]));
        g.players[0].hand = vec!["T-GT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-FILL"),
            "drew the filler"
        );
    }

    // effect[0]: a RED Tamer is not green → no draw.
    #[test]
    fn red_tamer_play_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER]);
        let mut g = base();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT10-044"]));
        g.players[0].hand = vec!["T-RT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[0].hand.iter().any(|x| x == "T-FILL"),
            "a red Tamer draws nothing"
        );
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
    fn playing_a_tamer_that_is_green_only_by_board_effect_draws_one() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER, &GREEN_AURA]);
        let mut g = base();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT10-044"]));
        g.players[0].battle.push(inst(2, &["T-AURA-G"]));
        g.players[0].hand = vec!["T-RT".into()]; // printed RED
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-FILL"),
            "the played Tamer is green NOW, so Angoramon drew the filler"
        );
    }

    // inherited: an opponent's Digimon becoming suspended (by an effect) on your turn draws 1.
    #[test]
    fn inherited_draws_when_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FILLER]);
        let mut g = base();
        // Suspender over a buried Angoramon (the inherited box's carrier).
        g.players[0].battle.push(inst(1, &["BT10-044", "T-SUS"]));
        g.players[0].deck = vec!["T-FILL".into()]; // the draw source
        g.players[1].battle.push(inst(10, &["T-FILL"])); // an opponent to suspend
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent was suspended"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the inherited box drew 1 when the opponent was suspended"
        );
    }
}
