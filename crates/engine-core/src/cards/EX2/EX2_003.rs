//! EX2-003 Viximon（ポコモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more,
//!            ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! Inherited box = `When::WhenOptionUsed` (N4) + `ActiveAt::Inherited` + `[Once Per Turn]`. The event
//! is a broadcast; the `run` gates `[Your Turn]`, "YOU use" (`event.player == controller`) and the
//! used card's cost ≥ 2. `[Security]` Option resolutions and ＜Delay＞ activations are NOT uses (§9-1
//! vs §4-22), so the single emit choke never fires this for them (ST22-01 idiom).
//!
//! Q3307–Q3309: card-information changes count; payment-only discounts do not.

use crate::cards::prelude::*;

fn inherited_option_use_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    // "When YOU use an Option card with a cost of 2 or more" — scope by the user and the used
    // card's current use cost.
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let cost_ok = facts.use_cost().matches(|c| c >= 2);
    if !cost_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-003",
    name: "ポコモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Yellow],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【自分のターン】［ターンに1回］自分が使用コスト2以上のオプションカードを使用したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenOptionUsed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_option_use_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 carrier sitting over Viximon (so Viximon's inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option with use cost 2 ([Main] does nothing) — the qualifying trigger source.
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Cost2 Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    // An Option with use cost 1 — below the threshold, must not draw.
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Cost1 Option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static DRAWN: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HOST, &OPT2, &OPT1, &DRAWN])
    }

    fn game(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX2-003", "T-HOST"])];
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-DRAW".into()];
        g
    }

    #[test]
    fn a_real_dual_use_triggers_the_printed_use_cost_condition() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["EX2-003", "ST1-03"]));
        g.players[0].battle.push(inst(2, &["ST3-02"]));
        g.players[0].hand = vec!["ST24-07".into()];
        g.players[0].deck = vec!["ST1-02".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 5);
        assert_eq!(e.committed().players[0].hand, vec!["ST1-02".to_string()]);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == "ST24-07")
        );
    }

    #[test]
    fn using_cost_2_option_draws_one() {
        let reg = registry();
        let g = game(&["T-OPT2"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-DRAW"), "drew 1");
        assert!(c.players[0].deck.is_empty());
    }

    #[test]
    fn using_cost_1_option_does_not_draw() {
        let reg = registry();
        let g = game(&["T-OPT1"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "no draw — cost < 2");
        assert!(c.players[0].hand.is_empty());
    }

    #[test]
    fn once_per_turn_blocks_second_qualifying_use() {
        let reg = registry();
        let g = game(&["T-OPT2", "T-OPT2"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-DRAW"),
            "first use drew"
        );
        // Second cost-2 Option in the SAME turn: OPT already spent → no further draw.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0].deck.is_empty(),
            "deck already emptied by the first draw; the second use draws nothing (OPT)"
        );
    }
}
