//! EX5-039 Garudamon（ガルダモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Birdkin].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect]
//!   ＜Fortitude＞ (When this Digimon with digivolution cards is deleted, play this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] Suspend 1 of your opponent's Digimon with DP less than or equal to
//!     this Digimon's DP.
//! [Inherited]
//!   [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_039::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: suspend 1 opponent Digimon with DP ≤ this Digimon's DP.
fn suspend_le_self_dp(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let self_dp = ctx.game.dp(ctx.registry, &me);
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(self_dp),
        false,
        &SUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-039",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRDKIN],
    properties: &[Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Suspend 1 of your opponent’s Digimon with DP less than or equal to this Digimon’s DP.",
            "【登場時】【進化時】このデジモンのDP以下の相手のデジモン1体をレストさせる。",
            "【登場時】【進化時】使對方1隻DP值低於等於此數碼寶貝的數碼寶貝休息。",
            "【登场时】【进化时】将对方1只DP不高于此数码宝贝DP的数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_le_self_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_le_self_dp(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A base to digivolve Garudamon onto, and a filler to hatch.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon at 7000 DP (= Garudamon's DP → targetable, "≤").
    static FOE_EQ: CardDef = CardDef {
        number: "T-FEQ",
        name: "FoeEq",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Digimon above 7000 DP (never targetable).
    static FOE_BIG: CardDef = CardDef {
        number: "T-FBIG",
        name: "FoeBig",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: suspend the ≤7000 opponent (the 11000 one stays untargetable). Garudamon enters via
    // a from-hand play.
    #[test]
    fn on_play_suspends_le_self_dp() {
        let reg = Registry::new(vec![&CARD, &FOE_EQ, &FOE_BIG, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-039".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FEQ"], false)); // 7000 → targetable
        g.players[1].battle.push(inst(11, &["T-FBIG"], false)); // 11000 → not targetable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = *options.first().expect("has an option");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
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
                .is_some_and(|i| i.suspended),
            "the ≤7000 opponent was suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| !i.suspended),
            "the >7000 opponent stays unsuspended (untargetable)"
        );
    }

    // [When Digivolving] (effect index 1): the same ≤ self-DP suspend off a real Green Lv.4
    // digivolution.
    #[test]
    fn when_digivolving_suspends_le_self_dp() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE_EQ, &FOE_BIG, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["EX5-039".into()];
        g.players[0].deck = vec!["T-TOP".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FEQ"], false)); // 7000 = Garudamon's DP → targetable
        g.players[1].battle.push(inst(11, &["T-FBIG"], false)); // 11000 → never targetable
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.suspended),
            Some(true),
            "the ≤7000 opponent was suspended"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .map(|i| i.suspended),
            Some(false),
            "the 11000 opponent was never a target"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 3,
            "the Green Lv.4 line cost 3"
        );
    }

    // No ≤ self-DP target → the suspend is a no-op (the big opponent stays unsuspended).
    #[test]
    fn no_le_target_is_noop() {
        let reg = Registry::new(vec![&CARD, &FOE_BIG, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-039".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        g.players[1].battle.push(inst(11, &["T-FBIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| !i.suspended),
            "no ≤7000 target → nothing suspended"
        );
    }

    // Inherited: +1000 DP only while the carrier (over a buried Garudamon) is suspended.
    #[test]
    fn inherited_suspended_plus_1000() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["EX5-039", "T-TOP"], false));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "unsuspended → no bonus"
        );
        g.players[0].battle[0].suspended = true;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            4000,
            "suspended → +1000 inherited"
        );
    }
}
