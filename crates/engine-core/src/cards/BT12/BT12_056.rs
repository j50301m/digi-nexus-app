//! BT12-056 GranKuwagamon（グランクワガーモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, Free, [Insectoid].
//! Digivolve: Green/Blue Lv.5: Cost 4.
//! [Effect] [Special Digivolution Condition] [Digivolve] 3 from [Dinobeemon]
//!          [When Digivolving] Suspend 1 of your opponent's Digimon. Then, this Digimon may attack an
//!            opponent's Digimon.
//!          [Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, gain 1 memory.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2182.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_056::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend 1 of your opponent's Digimon." (Mandatory when a target exists.)
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    // "Then, this Digimon may attack an opponent's Digimon." (Q2182: no target → ends without attack.)
    let attack_me = me.clone();
    let attack = move |_: &Ctx, _: &Applied| {
        Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
            attacker: attack_me,
            scope: OptionalAttackScope::Digimon,
            end_of_turn: false,
        }]))
    };
    if ops.is_empty() {
        Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
            attacker: me,
            scope: OptionalAttackScope::Digimon,
            end_of_turn: false,
        }]))
    } else {
        Ok(Outcome::then_sequence(ops, attack))
    }
}

fn when_opp_suspended(ctx: &Ctx) -> RunResult {
    // [Your Turn].
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "When an OPPONENT's Digimon becomes suspended" — the broadcast `owner` is the suspended
    // Digimon's controller; it must be the opponent.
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
    number: "BT12-056",
    name: "グランクワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from [Dinobeemon] — bare-bracket name line.
        DigivolveReq {
            name_exact: Some("ディノビーモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an opponent's Digimon becomes suspended, gain 1 memory.",
                "【自分のターン】[ターンに1回]相手のデジモンがレストしたとき、メモリー+1。",
                "【我方回合】［每回合1次］對方的數碼寶貝休息時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend 1 of your opponent’s Digimon. Then, this Digimon may attack an opponent's Digimon.",
                "【進化時】相手のデジモン1体をレストさせる。その後、このデジモンで相手のデジモンにアタックできる。",
                "【進化時】使對方1隻數碼寶貝休息。之後，可使用此數碼寶貝攻擊對方的數碼寶貝。",
                "【进化时】将对方的1只数码宝贝转换为休息状态。此后，可以用此数码宝贝攻击对方的数码宝贝。",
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
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_opp_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static DINOBEEMON: CardDef = CardDef {
        number: "T-DINO",
        name: "ディノビーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    #[test]
    fn dinobeemon_digivolve_line_present() {
        // Green/Blue Lv.5 cost 4 (a colour list in ONE slot is an OR — two single-colour
        // lines) PLUS the bare-name [Dinobeemon] cost-3 line.
        assert_eq!(CARD.digivolve.len(), 3);
        let named = CARD
            .digivolve
            .iter()
            .find(|req| req.name_exact == Some("ディノビーモン"))
            .expect("a bare-name [Dinobeemon] line");
        assert_eq!(named.cost, 3);
    }

    // [When Digivolving]: suspend an opponent Digimon; that suspend feeds the [Your Turn] +1 memory.
    #[test]
    fn digivolving_suspends_opp_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &DINOBEEMON, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Dinobeemon base (digivolve into GranKuwagamon via the [Dinobeemon] line, cost 3).
        g.players[0].battle.push(inst(1, &["T-DINO"]));
        g.players[0].hand = vec!["BT12-056".into()];
        g.players[0].deck = vec!["T-DINO".into(); 3];
        // An unsuspended opponent Digimon to suspend.
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let before_mem = 5;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The mandatory suspend pick (min 1) chooses iid 10; the OPTIONAL attack pick
                // (min 0, OptionalDigimonAttack) is declined with an empty selection — otherwise the
                // attack would delete iid 10 and the suspend assertion below could not observe it.
                DecisionKind::ChooseDigimon { min, .. } if min >= 1 => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .suspended
                    );
                    assert_eq!(
                        e.game().memory,
                        before_mem - 3,
                        "pending WhenSuspended Gain waits for this whole effect"
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                // DINOBEEMON now satisfies both the split colour line (cost 4) and the
                // named [Dinobeemon] line (cost 3) — pick the cheaper (index 0 of [3, 4]) to keep
                // this test's "via the [Dinobeemon] line, cost 3" framing.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "opponent Digimon suspended"
        );
        // The suspend fired the [Your Turn][Once Per Turn] +1 memory. Net memory = before − digivolve
        // cost (3) + the box's +1; without the box it would be `before − 3`, so the +1 is the box's
        // exact contribution.
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 3 + 1,
            "the opponent-suspend trigger gained 1 memory (net = before − 3 + 1)"
        );
    }
}
