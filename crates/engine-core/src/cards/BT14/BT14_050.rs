//! BT14-050 Piximon（ピッコロモン） — Digimon / Green / Lv.5 / DP 7000 / play 6 / digivolve Green 3 from Lv.4
//!   / Ultimate / Data
//! Traits: Fairy
//! [Effect]
//!   [On Play][When Digivolving] 1 of your opponent's Digimon doesn't unsuspend until the end of
//!     their turn.
//! [Inherited] (none)
//! [Security] (none)
//!
//! `[On Play][When Digivolving]` (the same run on both timings, one box): pick 1 opponent Digimon and
//! lock it with `Op::Restrict { Restriction::Unsuspend }` until their turn ends — a timed prohibition
//! (§15-1-3), so neither the unsuspend phase nor an effect unsuspends it before then. A single specific
//! target (NOT a DP-gated mass set). Empty opponent board ⇒ no-op.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_050::LOCK_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT14-050",
    name: "ピッコロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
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
            "[On Play][When Digivolving] 1 of your opponent's Digimon doesn't unsuspend until the end of their turn.",
            "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
            "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
            "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: a suspended opponent Digimon marked don't-unsuspend stays suspended through its owner's
    // next unsuspend phase.
    #[test]
    fn on_play_locks_opponent_from_unsuspending() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-050".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended opp
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "the opponent Digimon carries the don't-unsuspend marker"
        );
    }

    static SRC: CardDef = CardDef {
        number: "T-SRC50",
        name: "Sourcemon50",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same lock effect, fired via digivolving into Piximon instead of playing it.
    #[test]
    fn when_digivolving_locks_opponent_from_unsuspending() {
        let reg = Registry::new(vec![&CARD, &SRC, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC50"], false));
        g.players[0].hand = vec!["BT14-050".into()];
        g.players[0].deck = vec!["T-FOE".into(); 2];
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // suspended opp
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
                .unwrap()
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "the opponent Digimon carries the don't-unsuspend marker"
        );
    }
}
