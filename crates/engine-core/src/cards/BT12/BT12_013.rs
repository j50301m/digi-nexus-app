//! BT12-013 BurningGreymon（ヴリトラモン） — Red Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Dark Dragon], Variable.
//! Digivolve: Red Lv.3: Cost 3.
//! [Effect] [Special Digivolution Condition] [Digivolve] 1 from [Agunimon]
//!          You may digivolve this card from your hand onto one of your [Takuya Kanbara]s as if that
//!            card is a level 3 red Digimon for a digivolution cost of 2.
//!          [When Digivolving] This Digimon gets +2000 DP for the turn.
//! [Inherited] [Your Turn] While this Digimon has the [Hybrid] or [Ten Warriors] trait, it gets
//!             +2000 DP.
//! [Security] (none)
//!
//! Q&A references: Q6542.

use crate::cards::prelude::*;

fn when_digivolving_buff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 2000,
        duration: Duration::ThisTurn,
    }]))
}

/// inherited `[Your Turn]` +2000 DP while the carrier has the [Hybrid] or [Ten Warriors] trait.
fn dp_while_hybrid_or_ten_warriors_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::bt12_013::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt12_013::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT12-013",
    name: "ヴリトラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    // §2 "Variable" (Frontier Hybrid) has no engine Attribute enum → Unknown, like every spirit card.
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Digivolve] 1 from [Agunimon] (name-exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("アグニモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        names: &["神原拓也"],

        cost: SpiritCost::Memory(2),

        ..SpiritEvolution::EMPTY
    }],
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
            "[When Digivolving] This Digimon gets +2000 DP for the turn.",
            "【進化時】このターンの間、このデジモンをDP+2000。",
            "【進化時】此回合內，此數碼寶貝的DP值+2000。",
            "【进化时】本回合中，此数码宝贝的DP+2000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_buff(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: dp_while_hybrid_or_ten_warriors_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKUYA: CardDef = CardDef {
        number: "T-TK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HYBRID4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybrid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // E2 name-keyed spirit with a FIXED cost 2: onto [Takuya Kanbara] for 2 memory, +2000 [When Dig].
    #[test]
    fn spirit_evolves_onto_takuya_for_cost_2() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TK"]));
        g.players[0].hand = vec!["BT12-013".into()];
        g.players[0].deck = vec!["T-R3".into()];
        let before = e_mem(&g);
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert_eq!(
            stacked.and_then(|i| i.stack_top()).map(String::as_str),
            Some("BT12-013"),
            "spirit-evolved onto Takuya"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before - 2,
            "paid the fixed cost of 2"
        );
        // +2000 [When Digivolving] this turn: 6000 base + 2000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            8000,
            "6000 + 2000 [When Dig]"
        );
    }

    // inherited [Your Turn] while [Hybrid] trait → +2000.
    #[test]
    fn inherited_dp_while_hybrid() {
        let reg = Registry::new(vec![&CARD, &HYBRID4]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT12-013", "T-H4"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 + 2000 [Hybrid]"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "[Your Turn] only");
    }

    fn e_mem(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }
}
