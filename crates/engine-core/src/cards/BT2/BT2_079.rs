//! BT2-079 VenomMyotismon（ヴェノムヴァンデモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Dark Animal], Virus.
//! Digivolve: Purple Lv.5: Cost 4.
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         [Opponent's Turn] When one of your opponent's Digimon becomes suspended, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed ＜Security Attack +1＞ → `properties: &[Property::SecurityAttack(1)]` (BT2-018 idiom).
//! - `[Opponent's Turn]` reactor on `When::WhenSuspended`: the M-E `Event::Suspended` broadcast
//!   fires for ANY instance, so the run re-applies the printed gate — the suspended instance is an
//!   OPPONENT's (`owner != controller`) **Digimon** (ST4-14 idiom: a field Digi-Egg counts, a Tamer
//!   does NOT), and it is the opponent's turn (`game.turn() != controller`). Effect: `Op::GainMemory`.

use crate::cards::prelude::*;

fn gain_on_opp_suspend(ctx: &Ctx) -> RunResult {
    // [Opponent's Turn]: only while it is NOT the controller's turn.
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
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
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-079",
    name: "ヴェノムヴァンデモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DARK_ANIMAL],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Opponent's Turn]",
            "【相手のターン】",
            "【對方回合】",
            "【对方的回合】",
        )),
        text: PromptText::new(
            "[Opponent's Turn] When one of your opponent's Digimon becomes suspended, gain 1 memory.",
            "【相手のターン】相手のデジモンがレストしたとき、メモリーを+1する。",
            "【對方回合】對方的數碼寶貝休息時，記憶體+1。",
            "【对方的回合】当对方的数码宝贝转换为休息状态时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| gain_on_opp_suspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] Option that suspends 1 opponent Digimon — drives the M-E trigger on the
    // opponent's own turn. (The opponent suspends one of THEIR OWN Digimon for the test.)
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let t = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                Ok(crate::OutcomeData::Sequence(
                    t.into_iter()
                        .map(|iid| crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    // Purple so the suspender (purple, §4-22) can be used by its controller, and so the
    // suspend target is itself a Digimon.
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn has_printed_security_attack() {
        // ＜Security Attack +1＞ is PRINTED on the card (in `properties`), not a granted Modifier,
        // so `collect_modifiers` (which only collects grants/buffs) won't list it. `has_keyword`
        // is the board-read that battle uses: it checks the top card's printed `properties` first.
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "BT2-079"));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
    }

    #[test]
    fn gains_memory_when_opponent_digimon_suspends_on_opponent_turn() {
        // p1's turn; p1 plays SUSPENDER on its own Digimon → p1's Digimon (p0's opponent)
        // suspends → p0's VenomMyotismon gains 1 memory.
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FOE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn from p0's view
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // p1 side, so p1's turn doesn't auto-end
        g.players[0].battle.push(inst(1, "BT2-079")); // p0's VenomMyotismon
        g.players[1].battle.push(inst(10, "T-FOE")); // p1's Digimon (sole ⇒ forced suspend target)
        g.players[1].hand = vec!["T-SUSP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 1,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("foe")
                .suspended
        );
        // memory was -3 (p1 side); p0 gaining 1 moves it +1 toward p0 ⇒ -2.
        assert_eq!(c.memory, -2);
    }

    #[test]
    fn no_gain_on_your_own_turn() {
        // [Opponent's Turn] gate: an opponent's Digimon suspending on the CONTROLLER's turn
        // does not trigger. p0 attacks with VenomMyotismon — the attacker (p0's own) suspends,
        // which is an own-side suspend anyway; here we drive a suspend of p1's Digimon on p0's
        // turn via a p0 [Main] option to prove the turn gate.
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // p0's own turn ⇒ [Opponent's Turn] inactive
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(inst(1, "BT2-079"));
        g.players[0].battle.push(inst(2, "T-FOE")); // a p0 Digimon for SUSPENDER to suspend
        g.players[0].hand = vec!["T-SUSP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        // The suspended Digimon is p0's OWN (and it's p0's turn) ⇒ no trigger; memory unchanged.
        assert_eq!(e.committed().memory, 3);
    }
}
