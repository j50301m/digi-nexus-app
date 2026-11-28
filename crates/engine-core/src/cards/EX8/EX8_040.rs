//! EX8-040 Kabuterimon（カブテリモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion, Vaccine,
//! [Insectoid][NSp].
//! Digivolve: Green Lv.3: Cost 2 (printed same-colour cost-area line).
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSp] trait: Cost 2 (trait-gated line).
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 Digimon.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)
//! Q&A:
//!   Q3925 — the [On Play]/[When Digivolving] "suspend 1 Digimon" may target EITHER player's Digimon
//!     (your own or your opponent's).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_040::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex8_040::SUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side, Q3925).
fn suspend_one(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
        {
            Some(iid) => Ok(Outcome::Sequence(vec![Op::Suspend { iid: iid.clone() }])),
            None => Ok(Outcome::Nothing),
        }
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-040",
    name: "カブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // Printed same-colour cost-area line: Green Lv.3 cost 2.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[NSp] trait: Cost 2 (trait-gated, no colours).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::NSP],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may suspend 1 Digimon.",
            "【登場時】【進化時】デジモン1体をレストできる。",
            "【登場時】【進化時】1隻數碼寶貝可以休息。",
            "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。",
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
                run: |ctx| suspend_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_one(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NSP_LV3: CardDef = CardDef {
        number: "T-NPLV3",
        name: "Nsplv3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue], // off-colour: reaches Kabuterimon only via the [NSp] trait line
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSP],
        ..CardDef::EMPTY
    };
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
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_from_off_colour_nsp_lv3_via_trait_line() {
        let reg = Registry::new(vec![&CARD, &NSP_LV3, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-NPLV3"])); // blue [NSp] Lv.3
        g.players[0].hand = vec!["EX8-040".into()];
        g.players[0].deck = vec!["T-HOST".into()]; // §8-1-3 draw
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "an off-colour [NSp] Lv.3 is a source via the trait line"
        );
    }

    // [On Play]: suspend a chosen opponent Digimon (Q3925 — either side is a legal target).
    #[test]
    fn on_play_suspends_chosen_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX8-040".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("target")
                .suspended,
            "the chosen opponent Digimon was suspended"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same optional suspend on the
    // other trigger (the off-colour [NSp] Lv.3 base reaches Kabuterimon via the trait line only,
    // so no line choice is raised).
    #[test]
    fn when_digivolving_suspends_chosen_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE, &NSP_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-NPLV3"]));
        g.players[0].hand = vec!["EX8-040".into()];
        g.players[0].deck = vec!["T-NPLV3".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![10]))))],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the chosen opponent Digimon was suspended"
        );
        assert_eq!(c.memory, 5 - 2, "the [NSp] trait line cost 2");
    }

    // [On Play]: declining the gate leaves everything unsuspended.
    #[test]
    fn on_play_decline_gate_no_suspend() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX8-040".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the yes/no gate
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.suspended),
            "declining the gate leaves the target unsuspended"
        );
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX8-040", "T-HOST"]));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
