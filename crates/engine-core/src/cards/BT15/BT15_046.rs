//! BT15-046 Woodmon（ウッドモン） — Digimon / Green / Lv.4 / DP 3000 / play 3 / digivolve Green 2 from Lv.3
//!   / Champion / Virus
//! Traits: Vegetation
//! [Effect]
//!   [Your Turn] [Once Per Turn] When one of your Digimon becomes suspended, ＜Draw 1＞.
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[0] `[Your Turn][Once Per Turn]` `When::WhenSuspended` (the ST4-14 broadcast — fires for
//!   ANY instance, so re-apply the printed gate): a suspended instance that is one of YOUR Digimon
//!   (`owner == controller`, a field Digimon — a Tamer is not a Digimon), on YOUR turn → ＜Draw 1＞.
//!   "becomes suspended" includes Woodmon itself (attacking) — no self-exclusion in the text.

use crate::cards::prelude::*;

fn when_your_digimon_suspended(ctx: &Ctx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| {
        m.owner == ctx.controller && m.facts.is_digimon && ctx.game.turn() == ctx.controller
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-046",
    name: "ウッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When one of your Digimon becomes suspended, ＜Draw 1＞.",
            "【自分のターン】［ターンに1回］自分のデジモンがレストしたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］我方數碼寶貝休息時，《1抽》。",
            "【我方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_your_digimon_suspended(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn][OPT]: Woodmon attacks → it becomes suspended → ＜Draw 1＞.
    #[test]
    fn your_digimon_suspended_draws() {
        let reg = Registry::new(vec![&CARD, &FOE, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-046"], false)); // Woodmon attacker
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended foe → legal target
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // ＜Draw 1＞ source
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].deck.len(),
            before - 1,
            "Woodmon becoming suspended drew 1"
        );
    }

    // [Your Turn] gate: an opponent Digimon becoming suspended on YOUR turn does NOT draw.
    #[test]
    fn opponent_suspended_does_not_draw() {
        // A green [Main] Option that suspends 1 opponent Digimon (the §4-22 green req met by FILL).
        fn susp(ctx: &Ctx) -> RunResult {
            let t = ctx.pick_digimon(
                crate::FilterData::opponent_digimon().suspended(false),
                false,
            )?;
            Ok(crate::OutcomeData::Sequence(
                t.into_iter()
                    .map(|iid| crate::OpData::Suspend {
                        iid: ctx.game.test_reference(iid),
                    })
                    .collect(),
            ))
        }
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspmon",
            card_type: CardType::Option,
            colors: &[Color::Green],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| susp(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &FILL, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-046"], false)); // Woodmon (its box should NOT fire)
        g.players[0].battle.push(inst(2, &["T-FILL"], false)); // green source for §4-22
        g.players[0].hand = vec!["T-SUS".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // the opponent suspend target
        let before = g.players[0].deck.len();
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
        assert_eq!(
            e.committed().players[0].deck.len(),
            before,
            "suspending an OPPONENT Digimon does not draw (only YOUR Digimon)"
        );
    }
}
