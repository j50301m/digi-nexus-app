//! BT9-028 WereGarurumon (X Antibody)（ワーガルルモンX抗体） — Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! [Beastkin]/[X Antibody], Vaccine.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] 0 from [WereGarurumon]
//!         [When Digivolving] Unsuspend this Digimon. Then, if [WereGarurumon] or [X Antibody] is in
//!           this Digimon's digivolution cards, return 1 of your opponent's level 4 or lower Digimon
//!           to its owner's hand.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1827.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_028::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me.clone() }],
        move |ctx, _| {
            if (name_in_under_cards(
                ctx,
                me.clone(),
                &crate::card_query::catalog::bt9_028::NAME_EXACT_1,
            ) || name_in_under_cards(
                ctx,
                me,
                &crate::card_query::catalog::bt9_028::NAME_EXACT_2,
            )) && let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_level(4),
                false,
                &RETURN_PICK,
            )? {
                return Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]));
            }
            Ok(Outcome::Nothing)
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-028",
    name: "ワーガルルモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 0 from [WereGarurumon].
        DigivolveReq {
            cost: 0,
            name_exact: Some("ワーガルルモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Unsuspend this Digimon. Then, if [WereGarurumon] or [X Antibody] is in this Digimon’s digivolution cards, return 1 of your opponent’s level 4 or lower Digimon to its owner’s hand.",
            "【進化時】このデジモンをアクティブにする。その後、このデジモンの進化元に、「ワーガルルモン」か「X抗体」があるとき、Lv.4以下の相手のデジモン1体を手札に戻す。",
            "【進化時】此數碼寶貝置為活動狀態。之後，此數碼寶貝的進化元中，有「獸人加魯魯」或「X抗體」時，將對方1隻Lv.4以下的數碼寶貝放回手牌。",
            "【进化时】将此数码宝贝转换为活跃状态。此后，当此数码宝贝的进化源中存在“狼人加鲁鲁兽”或“X抗体”时，将对方1只等级不高于Lv.4的数码宝贝放回到其手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [WereGarurumon] base (so it sits as a digivolution card after digivolving — satisfies the
    // name gate, and being suspended lets us see the unsuspend).
    static WEREGARU: CardDef = CardDef {
        number: "T-WGB",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A plain Lv.4 base whose name is NOT WereGarurumon/X Antibody (the gate fails).
    // Carries the [X-Antibody] TRAIT on purpose while its NAME matches neither bracket:
    // that is what makes the "gate stays shut" assertions below discriminate a name read
    // from a trait read (Q1827) instead of merely proving "nothing qualifying is here".
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve from a suspended WereGarurumon base → unsuspend self + the under-
    // name gate passes → return a level-4 opponent.
    #[test]
    fn digivolving_unsuspends_and_returns_lv4() {
        let reg = Registry::new(vec![&CARD, &WEREGARU, &LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-WGB"], true)); // suspended base
        g.players[0].hand = vec!["BT9-028".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(stack_of(10, &["T-L4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Both digivolve lines match (printed + name_exact) → pick the cheapest line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(
                        !e.game().players[0].battle[0].suspended,
                        "unsuspend completed before return choice"
                    );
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
        let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(!inst.suspended, "unsuspended on digivolve");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "level-4 opponent returned"
        );
    }

    // Name gate fails (under-card is a plain name) → only unsuspend, no return.
    #[test]
    fn no_under_name_only_unsuspends() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-PLN"], true));
        g.players[0].hand = vec!["BT9-028".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-L4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // BOUNDED on purpose: `Answer::Bool` is the wrong answer type for the return-pick this test
        // asserts never happens, and the engine re-asks after a rejected answer. Unbounded, a
        // regression that OPENS the gate would hang here instead of failing.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle, "the gate must not ask for a target");
        let c = e.committed();
        let inst = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(!inst.suspended, "still unsuspended (always happens)");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no return (gate failed)"
        );
    }

    // A level-5 opponent is NOT a valid target (≤4 only) → no return even with the under-name.
    #[test]
    fn lv5_opponent_not_returned() {
        let reg = Registry::new(vec![&CARD, &WEREGARU, &LV5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["T-WGB"], true));
        g.players[0].hand = vec!["BT9-028".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-L5"], false));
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
                // Both digivolve lines match (printed + name_exact) → pick the cheapest line.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "lv5 stays"
        );
    }
}
