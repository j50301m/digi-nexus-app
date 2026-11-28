//! BT11-027 Veedramon（ブイドラモン） — Blue Digimon, Lv.4, DP 6000, play cost 6, Champion, Vaccine,
//! [Mythical Dragon].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [Your Turn][Once Per Turn] When you play a blue Tamer, ＜Draw 1＞. (Draw 1 card from your
//!         deck.)
//! Inherited: [Your Turn][Once Per Turn] When you play a blue Tamer, gain 1 memory.
//! Security: (none)
//!
//! - effect[1] inherited `[Your Turn][Once Per Turn]`: same trigger → gain 1 memory.

use crate::cards::prelude::*;

/// "you play a blue Tamer" — on YOUR turn, the just-played Tamer is yours and (effectively) blue.
fn played_blue_tamer(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false;
        }
        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Blue))
    })
}

fn on_blue_tamer_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn inherited_blue_tamer_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-027",
    name: "ブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYTHICAL_DRAGON],
    effect_texts: &[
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
                "[Your Turn][Once Per Turn] When you play a blue Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】[ターンに1回]青の自分のテイマーが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】［每回合1次］我方藍色馴獸師登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
                "[Your Turn][Once Per Turn] When you play a blue Tamer, gain 1 memory.",
                "【自分のターン】[ターンに1回]青の自分のテイマーが登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方藍色馴獸師登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的蓝色驯兽师登场时，内存值+1。",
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
                condition: Some(EffectCondition::AtTrigger(played_blue_tamer)),
                run: |ctx| on_blue_tamer_draw(ctx),
            },
        ),
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(played_blue_tamer)),
                run: |ctx| inherited_blue_tamer_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0]: playing a blue Tamer on your turn draws 1.
    #[test]
    fn blue_tamer_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-027"]));
        g.players[0].hand = vec!["T-BT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // The drawn card lands in hand (the blue Tamer left it, the draw replaced it).
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew 1 from the blue Tamer play"
        );
    }

    // effect[0]: a red Tamer is not blue → no draw.
    #[test]
    fn red_tamer_play_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-027"]));
        g.players[0].hand = vec!["T-RT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            !e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "a red Tamer triggers no draw"
        );
    }

    // inherited: playing a blue Tamer gains 1 memory (buried Veedramon).
    #[test]
    fn inherited_blue_tamer_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // a Lv.5 carrier over a buried Veedramon (inherited box).
        g.players[0].battle.push(inst(1, &["BT11-027", "T-FILL"]));
        g.players[0].hand = vec!["T-BT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // started at 10, played the Tamer (cost 2) then +1 from the inherited box → 10 - 2 + 1 = 9.
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            9,
            "inherited +1 memory"
        );
    }

    // An aura that makes every friendly card ALSO blue on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static BLUE_AURA: CardDef = CardDef {
        number: "T-AURA-B",
        name: "Blue Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Blue)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "when you play a blue Tamer" is judged by the played Tamer's CURRENT
    // colour. A printed-red Tamer the board makes blue IS a blue Tamer — the draw fires. (The
    // printed read answered "red" and drew nothing.)
    #[test]
    fn playing_a_tamer_that_is_blue_only_by_board_effect_draws_one() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER, &BLUE_AURA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT11-027"]));
        g.players[0].battle.push(inst(2, &["T-AURA-B"]));
        g.players[0].hand = vec!["T-RT".into()]; // printed RED
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the played Tamer is blue NOW ⇒ ＜Draw 1＞"
        );
    }
}
