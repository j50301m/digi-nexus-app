//! BT15-005 Kyokyomon（キョキョモン） — Digimon (Digi-Egg) / Black / Lv.2 / In-Training / [Lesser]·[X Antibody].
//! Effect: (none)
//! Inherited: [Opponent's Turn][Once Per Turn] When a Digimon becomes unsuspended, ＜Draw 1＞.
//! Security: (none)
//!
//! - Inherited `[Opponent's Turn][Once Per Turn]` (`When::WhenUnsuspended`, V4 broadcast): the engine
//!   emits `Event::Unsuspended` once per actual suspended→unsuspended transition of a BATTLE-area
//!   Digimon (`subject` is `None`), so this card in play reacts to ANY Digimon's unsuspend. Scoped to
//!   the OPPONENT's turn (`ctx.game.turn() != ctx.controller`); the wording is unrestricted as to WHOSE
//!   Digimon unsuspended (either side counts). Benefit: ＜Draw 1＞ (`Op::Draw`, mandatory). The
//!   `[Once Per Turn]` throttle collapses §6-2-1 simultaneous unsuspends to one draw.

use crate::cards::prelude::*;

fn inherited_on_unsuspend(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn] only
    }
    let Event::Unsuspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.facts.is_digimon) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-005",
    name: "キョキョモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    // [X Antibody] canonical engine trait is HYPHENATED ("X-Antibody") — a space form silently fails
    // every `t == "X抗体"` stack check (e.g. BT15-081's [X Antibody]-under-card source filter).
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Opponent's Turn] [Once Per Turn]",
            "【相手のターン】［ターンに1回］",
            "【對方回合】［每回合1次］",
            "【对方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Opponent's Turn] [Once Per Turn] When a Digimon becomes unsuspended, ＜Draw 1＞.",
            "【相手のターン】［ターンに1回］デジモンがアクティブになったとき、≪1ドロー≫。",
            "【對方回合】［每回合1次］此數碼寶貝為活動狀態時，《1抽》。",
            "【对方的回合】[每回合1次]当数码宝贝转换为活跃状态时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnsuspended,
        EffectBox {
            turn: TurnScope::OpponentTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_on_unsuspend(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 Digimon whose [Main] unsuspends iid 10 (a suspended Digimon) — drives the broadcast.
    static UNSUSPENDER: CardDef = CardDef {
        number: "T-UNS",
        name: "Unsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Unsuspend {
                            iid: ctx.game.test_reference(10),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Opponent's Turn]: a Digimon unsuspends on the opponent's turn → ＜Draw 1＞ for the controller.
    #[test]
    fn draws_on_unsuspend_during_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 1; // the OPPONENT's (p1's) turn — p0 controls the egg
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // p0's host carries Kyokyomon (its inherited box live).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-005", "T-HOST"], false));
        g.players[0].deck = vec!["T-HOST".into()]; // a card to draw
        // p1 plays the unsuspender; iid 10 is a suspended Digimon that will wake.
        g.players[1].battle.push(stack_of(2, &["T-UNS"], false));
        g.players[1].battle.push(stack_of(10, &["T-HOST"], true)); // suspended → will unsuspend
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            before + 1,
            "controller drew 1 on the opponent-turn unsuspend"
        );
    }

    // Negative: on the CONTROLLER's own turn the [Opponent's Turn] gate blocks the draw.
    #[test]
    fn no_draw_on_own_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNSUSPENDER]);
        let mut g = Game::new();
        g.turn = 0; // the controller's OWN turn → gate blocks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-005", "T-HOST"], false));
        g.players[0].deck = vec!["T-HOST".into()];
        // p0 owns the unsuspender + the suspended Digimon (its own-turn unsuspend).
        g.players[0].battle.push(stack_of(2, &["T-UNS"], false));
        g.players[0].battle.push(stack_of(10, &["T-HOST"], true));
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "no draw — it's the controller's own turn"
        );
    }

    // [X Antibody] canonical trait must be hyphenated so stack-reads (e.g. BT15-081) match it.
    #[test]
    fn x_antibody_trait_is_hyphenated() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "[X Antibody] canonical trait = \"X-Antibody\""
        );
        assert!(
            !CARD
                .traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X-Antibody")
                && !CARD
                    .traits
                    .iter()
                    .copied()
                    .map(crate::TypeTrait::as_str)
                    .collect::<Vec<_>>()
                    .contains(&"X Antibody"),
            "the English spellings silently fail trait checks"
        );
    }
}
