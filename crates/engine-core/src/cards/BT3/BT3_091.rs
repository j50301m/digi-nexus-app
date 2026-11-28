//! BT3-091 Lilithmon（リリスモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega,
//!         [Demon Lord]/[Seven Great Demon Lords], Virus.
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: [When Digivolving] If you have 10 or more cards in your trash, you may return up to 2
//!           purple Option cards from your trash to your hand.
//!         [Your Turn][Once Per Turn] When you use an Option card, gain 2 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: a board gate (your trash ≥ 10) → a "you may return UP TO 2"
//!   mass pick (labeled, NOT yes/no-gated — "up to N" is a labeled mass pick per the UX rule) of
//!   purple Option cards in your trash → `Op::MoveToHand{Trash}`. An empty candidate set / a
//!   < 10 trash auto-resolves to nothing.
//! - effect[1] `[Your Turn][Once Per Turn]` reactor on `When::WhenOptionUsed` (N4 broadcast): the
//!   `run` scopes "WHEN YOU use an Option" (`OptionUsed.player == controller`) and `[Your Turn]`,
//!   then `Op::GainMemory{2}`. The OPT key is keyed on this effect so it pays out once per turn.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_091::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // "If you have 10 or more cards in your trash" — a pre-effect board gate.
    if ctx.game.trash_len(ctx.controller) < 10 {
        return Ok(Outcome::Nothing);
    }
    let picks = ctx.pick_zone_cards_prompt(
        ctx.controller,
        CardZone::Trash,
        CardFilter::any()
            .card_type(CardType::Option)
            .color(Color::Purple),
        0,
        2,
        &RETURN_PICK,
    )?;
    if picks.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: ctx.controller,
        zone: CardZone::Trash,
        indices: picks,
    }]))
}

fn when_you_use_option_gain(ctx: &Ctx) -> RunResult {
    // [Your Turn]: only on the controller's own turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "WHEN YOU use an Option card" — scope the broadcast to the controller's own use.
    let Event::OptionUsed { player, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-091",
    name: "リリスモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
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
                "[When Digivolving] If you have 10 or more cards in your trash, you may return up to 2 purple Option cards from your trash to your hand.",
                "【進化時】自分のトラッシュが10枚以上のとき、自分のトラッシュから、紫のオプションカード2枚までを手札に戻せる。",
                "【進化時】我方廢卡區有10張卡片以上時，從我方廢卡區中，可將至多2張紫色行動卡放回手牌。",
                "【进化时】当我方废弃区中有10张或更多的卡牌时，可以从我方的废弃区中，将最多2张紫色选项卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you use an Option card, gain 2 memory.",
                "【自分のターン】[ターンに1回]自分がオプションカードを使用したとき、メモリーを+2する。",
                "【我方回合】［每回合1次］我方使用行動卡時，記憶體+2。",
                "【我方的回合】[每回合1次]当我方使用选项卡牌时，内存值+2。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_you_use_option_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The purple Lv.5 base Lilithmon digivolves from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A purple Option (eligible return) whose [Main] draws 1.
    static P_OPT: CardDef = CardDef {
        number: "T-POPT",
        name: "Purple Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A blue Option — NOT an eligible return (wrong colour).
    static B_OPT: CardDef = CardDef {
        number: "T-BOPT",
        name: "Blue Option",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn fillers(n: usize) -> Vec<CardId> {
        (0..n).map(|_| "T-BASE".to_string()).collect()
    }

    // [When Digivolving] with a 10+ trash: return up to 2 purple Options (the blue one is not a
    // candidate).
    #[test]
    fn digivolving_returns_purple_options_when_trash_big() {
        let reg = Registry::new(vec![&CARD, &BASE, &P_OPT, &B_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-091".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 bonus draw filler
        // Trash: 2 purple Options + a blue Option + 8 fillers = 11 ≥ 10.
        let mut trash = vec![
            "T-POPT".to_string(),
            "T-POPT".to_string(),
            "T-BOPT".to_string(),
        ];
        trash.extend(fillers(8));
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, max, .. } => {
                assert_eq!(options.iter().filter(|c| *c == "T-POPT").count(), 2);
                assert!(
                    !options.iter().any(|c| c == "T-BOPT"),
                    "blue Option not a candidate"
                );
                assert_eq!(*max, 2);
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-POPT").count(),
            2,
            "both returned"
        );
    }

    // A < 10 trash → the [When Digivolving] box does nothing (no decision).
    #[test]
    fn digivolving_skips_when_trash_small() {
        let reg = Registry::new(vec![&CARD, &BASE, &P_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT3-091".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[0].trash = vec!["T-POPT".into()]; // 1 < 10
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                target: 1,
                hand_idx: 0,
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0].trash.iter().any(|x| x == "T-POPT"),
            "not returned"
        );
    }

    // [Your Turn][Once Per Turn] When YOU use an Option: gain 2 memory — and only once per turn.
    #[test]
    fn using_an_option_gains_two_memory_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &BASE, &P_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE", "BT3-091"])); // Lilithmon on top (its box live)
        g.players[0].hand = vec!["T-POPT".into(), "T-POPT".into()];
        g.players[0].deck = vec!["T-BASE".into(), "T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        // First use: pay 1 (Option), gain 2 (Lilithmon), draw 1 ([Main]) → memory 3−1+2 = 4.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 4, "−1 use +2 Lilithmon");
        // Second use SAME turn: the OPT is spent → no +2; memory 4−1 = 3.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 3, "[Once Per Turn]: no second +2");
    }
}
