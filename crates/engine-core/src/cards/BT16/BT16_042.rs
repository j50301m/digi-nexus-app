//! BT16-042 BladeKuwagamon（ブレイドクワガーモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / digivolve Green 2 from Lv.3 /
//!   Champion / Virus / [Machine].
//! [Effect] [On Play] [When Digivolving] 1 of your Digimon gets +3000 DP until the end of your
//!   opponent's turn.
//!   (Rule) Trait: Has [Insectoid] type.
//! [Inherited] [All Turns] While this Digimon is suspended, it gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_042::BUFF_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    // "1 of your Digimon gets +3000 DP until the end of your opponent's turn" — mandatory if any.
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: 3000,
        duration: until_their_turn_end(ctx),
    }]))
}

/// inherited `[All Turns]` +1000 DP while the carrier (`self_iid`) is suspended.
fn inherited_suspended_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .is_some_and(|instance| instance.suspended())
}

pub static CARD: CardDef = CardDef {
    number: "BT16-042",
    name: "ブレイドクワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    // (Rule) Has [Insectoid] type.
    rule_traits: &["昆虫型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] 1 of your Digimon gets +3000 DP until the end of your opponent's turn.",
            "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体をDP+3000。",
            "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝的DP值+3000。",
            "【登场时】【进化时】直到对方的回合结束为止，我方1只数码宝贝的DP+3000。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_suspended_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ALLY: CardDef = CardDef {
        number: "T-ALLY",
        name: "Allymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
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
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: digivolve onto the Lv.3 green base, then +3000 DP to a chosen ally until opp turn end.
    #[test]
    fn when_digivolving_buffs_a_friendly() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G3"], false)); // digivolve source
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // 4000 ally
        g.players[0].hand = vec!["BT16-042".into()];
        g.players[0].deck = vec!["T-G3".into()]; // §8-1-3 draw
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            7000,
            "ally +3000 (4000 → 7000)"
        );
    }

    // (Rule) [Insectoid] is part of the card's effective traits.
    #[test]
    fn rule_trait_insectoid() {
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "昆虫型"),
            "(Rule) Has [Insectoid]"
        );
    }

    // inherited [All Turns]: a suspended carrier (BladeKuwagamon buried) gets +1000 DP.
    #[test]
    fn inherited_suspended_plus_1000() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT16-042", "T-HOST"], true));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "7000 + 1000 (suspended)"
        );
        g.players[0].battle[0].suspended = false;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "not suspended → base DP"
        );
    }

    // box0 [On Play]: playing BladeKuwagamon from hand also +3000 DP to a chosen ally.
    #[test]
    fn on_play_buffs_a_friendly() {
        let reg = Registry::new(vec![&CARD, &ALLY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-ALLY"], false)); // 4000 ally
        g.players[0].hand = vec!["BT16-042".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            7000,
            "ally +3000 (4000 → 7000)"
        );
    }
}
