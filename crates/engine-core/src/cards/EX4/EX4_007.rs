//! EX4-007 GeoGreymon（ジオグレイモン） — Digimon / Red·Yellow / Lv.4 / DP 5000 / play 5 / Champion / Vaccine /
//!   [Dinosaur].
//! Digivolve: Red/Yellow Lv.3: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Agumon] in name and [Dinosaur] trait
//!   [Start of Your Main Phase] If you have a red or yellow Tamer in play, gain 1 memory.
//! [Inherited]
//!   [Your Turn][Once Per Turn] When one of your red or yellow Tamers becomes suspended, ＜Draw 1＞.
//!     (Draw 1 card from your deck.)
//! [Security] (none)
//!
//! - digivolve: printed Red/Yellow Lv.3 → two single-colour OR lines; PLUS `[Digivolve] 2 from Lv.3
//!   w/[Agumon] in name and [Dinosaur] trait` = a colour-agnostic line `{ level:3, name:"アグモン"
//!   (contains), traits:["恐竜型"], cost:2 }`.
//! - effect[0] `[Start of Your Main Phase]`: gain 1 memory iff a red/yellow Tamer is in play.
//! - inherited `[Your Turn][Once Per Turn]`: red/yellow Tamer becomes suspended → ＜Draw 1＞. Identical
//!   text to EX4-005 Agumon.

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
    number: "EX4-007",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["恐竜型"],
            name: Some("アグモン"),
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

    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YellowTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A Lv.5 body to wear the buried card, and a Tamer whose [Main] suspends instance 2.
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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

    // Inherited [Your Turn][OPT] (effect index 1): your yellow Tamer becoming suspended draws you 1.
    #[test]
    fn inherited_yellow_tamer_suspend_draws_one() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &TOP5, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-007", "T-TOP5"])); // the carrier wearing the box
        g.players[0].battle.push(inst(2, &["T-YT"])); // the yellow Tamer that gets suspended
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        g.players[0].deck = vec!["T-TOP5".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 3 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the yellow Tamer really suspended"
        );
        assert_eq!(
            c.players[0].hand,
            vec!["T-TOP5".to_string()],
            "the inherited box drew 1"
        );
    }

    #[test]
    fn no_memory_without_tamer() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX4-007"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            0,
            "no Tamer → no memory gain"
        );
    }

    #[test]
    fn memory_with_yellow_tamer() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX4-007"]));
        g.players[0].battle.push(inst(2, &["T-YT"]));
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
            "yellow Tamer → gain 1 memory"
        );
    }

    // Regression: "a red or yellow Tamer in play" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer — the
    // memory fires. (The printed read answered "blue" and gained nothing.)
    #[test]
    fn memory_with_a_tamer_that_is_yellow_only_by_effect() {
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
        g.players[0].battle.push(inst(1, &["EX4-007"]));
        let mut tamer = inst(2, &["T-BT"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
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
            "the Tamer is yellow NOW ⇒ +1 memory"
        );
    }
}
