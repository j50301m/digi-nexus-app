//! BT21-048 Mushroomon（マッシュモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Vegetation]·[WG].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[WG] trait: Cost 0
//!   [On Play] You may suspend 1 Digimon.
//! [Inherited] ＜Piercing＞
//! [Security] (none)
//! Q&A: Q4552 — the [On Play] may suspend EITHER your own or your opponent's Digimon.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_048::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_048::SUSPEND_PICK;

fn on_play_suspend(ctx: &ActivationCtx) -> RunResult {
    // Q4552: either player's Digimon. Only an UNsuspended one can be suspended (§1-3-3).
    let cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}
pub static CARD: CardDef = CardDef {
    number: "BT21-048",
    name: "マッシュモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[WG] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["WG"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::WG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] You may suspend 1 Digimon.",
            "【登場時】デジモン1体をレストできる。",
            "【登場時】1隻數碼寶貝可以休息。",
            "【登场时】可以将1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_suspend(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: may suspend either side's Digimon (Q4552) — here the opponent's.
    #[test]
    fn on_play_may_suspend_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-048".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
    }

    // Declining the "you may" suspends nothing.
    #[test]
    fn on_play_decline_suspends_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-048".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.suspended),
            "declined → nothing suspended"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
