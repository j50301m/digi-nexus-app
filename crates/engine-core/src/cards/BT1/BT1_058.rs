//! BT1-058 Chirinmon（チィリンモン） — Yellow Lv.5 Digimon, DP 7000, play cost 6, [Holy Beast], Vaccine.
//! Digivolve: Lv.4 yellow, cost 3.
//! Effect: [When Attacking] Gain 3 memory. At end of turn, lose 3 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! The gain is immediate; the scheduled loss repeats at this turn's end timings.
//! Q5524/Q5525 by analogy; direct confirmation for memory repayment remains pending.

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::GainMemory {
            player: p,
            delta: 3,
        },
        Op::GainMemoryAtEndOfTurn {
            player: p,
            delta: -3,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-058",
    name: "チィリンモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Gain 3 memory. At end of turn, lose 3 memory.",
            "【アタック時】メモリーを+3する。このターン終了時、メモリーを-3する。",
            "【攻擊時】記憶體+3。此回合結束時，記憶體-3。",
            "【攻击时】内存值+3。当本回合结束时，内存值-3。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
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
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn attacking_gains_3_now_and_schedules_minus_3() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-058"], false));
        g.players[1].battle.push(inst(2, &["T-FOE"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 3);
        assert_eq!(
            c.pending_eot_memory
                .iter()
                .map(|pending| (pending.player, pending.delta))
                .collect::<Vec<_>>(),
            vec![(0usize, -3)]
        );
    }
}
