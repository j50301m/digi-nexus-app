//! BT7-055 Ebonwumon（シェンウーモン） — Green Digimon, Lv.6, DP 13000, play cost 13, Mega, [Holy Beast]
//! (ja type cell: 聖獣型), Vaccine.
//! Official ruling 2021-08-26「ネクストアドベンチャー【BT-07】カードの特徴に関するお知らせ」
//! (<https://digimoncard.com/rule/rule_change/>): 「特徴に「四聖獣」を持つカードとして扱う。」
//! Digivolve: Green Lv.5: Cost 5.
//! Effect: [When Digivolving] Suspend 1 of your opponent's Digimon. Then, gain 1 memory for each of
//!         your opponent's suspended Digimon.
//!         [Opponent's Turn] All of your opponent's Digimon gain "[Your Turn] You must trash 1 card
//!         in your hand to unsuspend this Digimon."
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1599, Q1597, Q1600, Q1598.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_055::SUSPEND_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| gain_per_suspended(ctx),
        )),
        None => gain_per_suspended(ctx),
    }
}

fn gain_per_suspended(ctx: &Ctx) -> RunResult {
    let count = ctx
        .all_digimons(Filter::opponent_digimon().suspended(true))
        .len();
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: count as i32,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-055",
    name: "シェンウーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 5,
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
    // Not printed on the Japanese face: a ruling-added trait (see the header).
    rule_traits: &["四聖獣"],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Suspend 1 of your opponent's Digimon. Then, gain 1 memory for each of your opponent's suspended Digimon.",
            "【進化時】相手のデジモン1体をレストさせる。その後、レスト状態の相手のデジモン1体ごとに、メモリーを+1する。",
            "【進化時】使對方1隻數碼寶貝休息。之後，對方每有1隻休息狀態的數碼寶貝，記憶體+1。",
            "【进化时】将对方的1只数码宝贝转换为休息状态。此后，对方场上每存在1只休息状态的数码宝贝，内存值+1。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        // Q1599: opponent's DIGIMON only (a Tamer top is excluded by the predicate).
        scope: Scope::OpponentInstanceMatching(|d, _| d.is_digimon()),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::UnsuspendTax],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    /// 2021-08-26 ruling: 特徴に「四聖獣」を持つカードとして扱う. The Japanese face prints only
    /// 聖獣型, so the trait has to come from `rule_traits`.
    #[test]
    fn the_ruling_added_four_sovereigns_trait_is_read_as_a_trait() {
        assert!(
            !CARD
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"四聖獣"),
            "the type cell does not print it"
        );
        assert!(crate::TraitRef::test_exact("四聖獣").matches(&crate::LiveCard::loose(&CARD)));
        assert!(crate::test_base_traits(&CARD).any(|t| t == "四聖獣"));
        assert!(
            CardFilter::any()
                .with_trait(const { &crate::TraitRef::test_exact("四聖獣") })
                .matches(Some(LiveCard::loose(&CARD)))
        );
    }

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE_TAMER: CardDef = CardDef {
        number: "T-FTMR",
        name: "Foetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: suspend 1 opponent Digimon, then gain 1 memory per opponent suspended
    // Digimon. Here a foe (iid 11) is already suspended and we suspend iid 10 → 2 suspended → +2.
    #[test]
    fn when_digivolving_suspends_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // digivolve source
        g.players[0].hand = vec!["BT7-055".into()];
        g.players[0].deck = vec!["T-BASE".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // to suspend
        g.players[1].battle.push(inst(11, &["T-FOE"], true)); // already suspended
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        // memory: started 1, the digivolve cost was paid first... use the suspend+gain delta only:
        // both opponent Digimon now suspended → +2 memory.
        assert_eq!(
            crate::memory_from(c, 0),
            1 - 5 + 2,
            "1 start − 5 digivolve cost + 2 (two suspended foes), §8-1-3 draw is free"
        );
    }

    // M4: the [Opponent's Turn] grant lands `UnsuspendTax` on each opponent DIGIMON (per-copy
    // count), but NOT on Tamers (Q1599), and only on the opponent's turn.
    #[test]
    fn grants_unsuspend_tax_to_opponent_digimon_only() {
        let reg = Registry::new(vec![&CARD, &FOE, &FOE_TAMER]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's turn (p1) → the [Opponent's Turn] window of p0's Ebonwumon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.players[0].battle.push(inst(1, &["BT7-055"], false)); // p0's Ebonwumon (the granter)
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // an opponent Digimon
        g.players[1].battle.push(inst(11, &["T-FTMR"], true)); // an opponent Tamer
        fn tax(g: &Game, reg: &Registry, iid: crate::Iid) -> usize {
            crate::collect_modifiers(g, reg, iid)
                .iter()
                .filter(|m| matches!(m, Modifier::UnsuspendTax))
                .count()
        }
        assert_eq!(
            tax(&g, &reg, 10),
            1,
            "opponent Digimon gets one UnsuspendTax"
        );
        assert_eq!(tax(&g, &reg, 11), 0, "opponent Tamer is NOT taxed (Q1599)");
        assert_eq!(
            tax(&g, &reg, 1),
            0,
            "the granter's own Digimon is not taxed"
        );
        // On p0's own turn the [Opponent's Turn] grant is inactive.
        g.turn = 0;
        assert_eq!(tax(&g, &reg, 10), 0, "no tax on the granter's turn");
    }

    // M4 end-to-end: on the taxed player's unsuspend phase, paying the tax (yes + trash 1) unsuspends
    // the Digimon; the trashed card moves hand → trash.
    #[test]
    fn unsuspend_tax_paid_unsuspends_and_trashes() {
        let reg = Registry::new(vec![&CARD, &FOE, &BASE]);
        let mut g = Game::new();
        // p1 is about to start their turn (their unsuspend phase). p0's Ebonwumon taxes p1's Digimon.
        g.turn = 1;
        g.phase = Phase::Unsuspend;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT7-055"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // p1's suspended Digimon (taxed)
        // Two hand cards so the tax-trash pick is a REAL choice (a single card auto-resolves).
        g.players[1].hand = vec!["T-FOE".into(), "T-BASE".into()];
        g.players[1].deck = vec!["T-FOE".into(), "T-FOE".into()]; // for the draw phase
        let mut e = Engine::new(g, &reg);
        // Advancing the phase runs p1's unsuspend sweep → the tax gate fires for iid 10.
        let mut r = e.act(Action::AdvancePhase);
        let mut paid = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the tax
                DecisionKind::ChooseCards { .. } => {
                    paid = true;
                    e.answer_choice(Answer::Indices(vec![0])) // trash the first hand card (T-FOE)
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(paid, "the tax-trash pick was offered");
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the taxed Digimon unsuspended after paying"
        );
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "exactly one card was trashed for the tax"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-FOE"),
            "the paid card moved hand → trash"
        );
    }

    // M4: declining the tax leaves the Digimon suspended (Q1598).
    #[test]
    fn unsuspend_tax_declined_stays_suspended() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Unsuspend;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT7-055"], false));
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].hand = vec!["T-FOE".into()]; // could pay, but declines
        g.players[1].deck = vec!["T-FOE".into(), "T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the tax
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "declining the tax leaves it suspended (Q1598)"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-FOE"),
            "no card trashed when declined"
        );
    }
}
