//! EX4-005 Agumon（アグモン） — Digimon / Red·Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine / [Dinosaur].
//! Digivolve: Red/Yellow Lv.2: Cost 1 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 0 from [Koromon]
//!   [Start of Your Main Phase] If you have a red or yellow Tamer in play, gain 1 memory.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When one of your red or yellow Tamers becomes suspended, ＜Draw 1＞.
//!     (Draw 1 card from your deck.)
//! [Security] (none)
//!
//! - digivolve: printed Red/Yellow Lv.2 → two single-colour OR lines; PLUS the special line
//!   `[Digivolve] 0 from [Koromon]` = a bare-bracket `name_exact: Some("コロモン")`, cost 0.
//! - effect[0] `[Start of Your Main Phase]`: gain 1 memory iff the controller has a red or yellow
//!   Tamer in play (a battle-area Tamer whose colours include Red or Yellow).
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenSuspended`, broadcast): when one of the
//!   controller's red/yellow Tamers becomes suspended (any cause) on the controller's turn → ＜Draw 1＞.

use crate::cards::prelude::*;

/// A battle-area Tamer whose printed colours include Red or Yellow.
fn red_or_yellow_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer() && (d.has_color(Color::Red) || d.has_color(Color::Yellow))
}

fn start_of_main_gain(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        red_or_yellow_tamer(d)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn inherited_tamer_suspended_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_tamer
            && (m.facts.colors.contains(&Color::Red) || m.facts.colors.contains(&Color::Yellow))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-005",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [Koromon] (colour-agnostic, bare name).
        DigivolveReq {
            name_exact: Some("コロモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a red or yellow Tamer in play, gain 1 memory.",
                "【自分のメインフェイズ開始時】赤か黄の自分のテイマーがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方紅色或黃色馴獸師，記憶體+1。",
                "【我方的主要阶段开始时】若我方的场上存在红色或黄色驯兽师，则内存值+1。",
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
                "[Your Turn][Once Per Turn] When one of your red or yellow Tamers becomes suspended, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】[ターンに1回]赤か黄の自分のテイマーがレストしたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】［每回合1次］我方紅色或黃色馴獸師休息時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当我方的红色或黄色驯兽师转换为休息状态时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main_gain(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_tamer_suspended_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Lv.4 body to wear the buried card, and a Tamer whose [Main] suspends instance 2.
    static TOP4: CardDef = CardDef {
        number: "T-TOP4",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // Inherited [Your Turn][OPT] (effect index 1): your red Tamer becoming suspended draws you 1.
    #[test]
    fn inherited_red_tamer_suspend_draws_one() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &TOP4, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-005", "T-TOP4"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-RT"])); // the red Tamer that gets suspended
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        g.players[0].deck = vec!["T-TOP4".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 3 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the red Tamer really suspended"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-TOP4".to_string()],
            "the inherited box drew 1"
        );
        assert_eq!(c.players[0].deck.len(), 2, "…off the deck");
    }

    #[test]
    fn start_of_main_gains_memory_with_red_tamer() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX4-005"]));
        g.players[0].battle.push(inst(2, &["T-RT"]));
        let mut e = Engine::new(g, &reg);
        // Advance Breeding → Main (fires the Start of Main Phase trigger).
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(e.committed().phase, Phase::Main);
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "gained 1 memory at start of main phase"
        );
    }

    // Regression: "a red or yellow Tamer in play" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the
    // [Start of Your Main Phase] memory fires. (The printed read answered "blue" and gained nothing.)
    #[test]
    fn start_of_main_gains_memory_with_a_tamer_that_is_red_only_by_effect() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "BlueTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX4-005"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "the Tamer is red NOW ⇒ +1 memory at the start of the main phase"
        );
    }

    #[test]
    fn digivolve_line_from_koromon_is_free() {
        // Verify the special Koromon line exists at cost 0 (name-exact, colour-agnostic).
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("コロモン") && r.cost == 0)
        );
    }
}
