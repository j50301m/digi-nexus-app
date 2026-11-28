//! BT8-055 Climbmon（クライモン） — Green Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Insectoid], Virus.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: [When Digivolving] If this Digimon is suspended, return 1 of your opponent's suspended
//!         Digimon with DP less than or equal to this Digimon's DP to its owner's hand.
//! Inherited: [Your Turn] When this Digimon becomes unsuspended during your unsuspend phase, suspend
//!         1 of your opponent's Digimon.
//! Security: (none)
//!
//! References: Q1735, §2-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_055::RETURN_PICK;
use crate::decision::prompt::catalog::bt8_055::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon is suspended" — the carrier must currently be suspended (digivolved from a
    // suspended source).
    if !is_suspended(ctx.game, &me) {
        return Ok(Outcome::Nothing);
    }
    // "DP less than or equal to this Digimon's DP" — a dynamic cap on the opponent's SUSPENDED Digimon
    // (effective DP, §2-5). No op alters self DP before this read, so reading it now is correct.
    let self_dp = ctx.dp(&me);
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true).max_dp(self_dp),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no qualifying suspended opponent → nothing
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

fn inherited_on_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[Your Turn] … during your unsuspend phase" — your turn AND the unsuspend phase.
    if ctx.game.turn() != ctx.controller || ctx.game.phase() != Phase::Unsuspend {
        return Ok(Outcome::Nothing);
    }
    // "When THIS Digimon becomes unsuspended" — the broadcast event must name this carrier.
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon → nothing
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-055",
    name: "クライモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID],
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
                "[When Digivolving] If this Digimon is suspended, return 1 of your opponent's suspended Digimon with DP less than or equal to this Digimon's DP to its owner's hand.",
                "【進化時】このデジモンがレスト状態のとき、このデジモンのDP以下のレスト状態の相手のデジモン1体を手札に戻す。",
                "【進化時】此數碼寶貝為休息狀態時，將對方1隻DP值低於此數碼寶貝且休息狀態的數碼寶貝放回手牌。",
                "【进化时】当此数码宝贝处于休息状态时，将对方1只DP不高于此数码宝贝的处于休息状态的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon becomes unsuspended during your unsuspend phase, suspend 1 of your opponent's Digimon.",
                "【自分のターン】このデジモンがアクティブフェイズでアクティブになったとき、相手のデジモン1体をレストさせる。",
                "【我方回合】此數碼寶貝在活動階段為活動狀態時，使對方1隻數碼寶貝休息。",
                "【我方的回合】当此数码宝贝在激活阶段中转换为活跃状态时，将对方的1只数码宝贝转换为休息状态。",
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
            When::WhenUnsuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SMALL_FOE: CardDef = CardDef {
        number: "T-SF",
        name: "Smallfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BIG_FOE: CardDef = CardDef {
        number: "T-BF",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-T6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolving from a SUSPENDED source → Climbmon is suspended → return 1
    // opponent SUSPENDED Digimon whose DP ≤ Climbmon's 8000. The 11000 foe and the unsuspended foe
    // are out of scope.
    #[test]
    fn suspended_digivolve_returns_le_dp_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE4, &SMALL_FOE, &BIG_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-B4"], true)); // suspended source → Climbmon stays suspended
        g.players[0].hand = vec!["BT8-055".into()];
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1].battle.push(inst(10, &["T-SF"], true)); // 7000 suspended → candidate
        g.players[1].battle.push(inst(11, &["T-BF"], true)); // 11000 suspended → out of ≤8000 scope
        g.players[1].battle.push(inst(12, &["T-SF"], false)); // 7000 UNsuspended → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "≤8000 suspended foe is a candidate");
                    assert!(
                        !options.contains(&11),
                        "11000 foe is out of the ≤8000 scope"
                    );
                    assert!(!options.contains(&12), "unsuspended foe is not a candidate");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤8000 suspended foe was bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-SF"),
            "returned to the owner's hand"
        );
    }

    // [When Digivolving]: digivolving from an UNSUSPENDED source → Climbmon is unsuspended → the "if
    // this Digimon is suspended" gate fails → nothing happens.
    #[test]
    fn unsuspended_digivolve_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE4, &SMALL_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-B4"], false)); // UNsuspended source → Climbmon unsuspended
        g.players[0].hand = vec!["BT8-055".into()];
        g.players[0].deck = vec!["T-B4".into()];
        g.players[1].battle.push(inst(10, &["T-SF"], true));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "unsuspended → gate fails → no pick");
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe stays (gate failed)"
        );
    }

    // Inherited [Your Turn]: Climbmon (suspended, as a digivolution card under a top) unsuspends at
    // its controller's turn start → suspend 1 opponent Digimon (Q1735 timing).
    #[test]
    fn inherited_unsuspend_at_turn_start_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP6, &SMALL_FOE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn ending; Pass hands over to p0 whose unsuspend phase runs
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        // p0 has a TOP6 over Climbmon, suspended → unsuspends at p0's turn start; Climbmon's inherited
        // box fires.
        g.players[0]
            .battle
            .push(inst(1, &["BT8-055", "T-T6"], true));
        g.players[1].battle.push(inst(2, &["T-SF"], false)); // the suspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // end p1's turn → p0's unsuspend phase
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline any breeding/other prompt
            };
        }
        let c = e.committed();
        assert_eq!(c.turn, 0, "it is now p0's turn");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Climbmon's carrier unsuspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the opponent Digimon was suspended"
        );
    }
}
