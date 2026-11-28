//! BT5-024 Garurumon（ガルルモン） — Blue Digimon, Lv.4, DP 5000, play cost 5, Champion, [Beast], Vaccine.
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [When Digivolving] If this Digimon has [Gabumon] in its digivolution cards, gain 1 memory.
//! Inherited: [All Turns] While this Digimon has [Garurumon] or [Omnimon] in its name, it gets
//!            +1000 DP.
//! Security: (none)

use crate::card_query::catalog::bt5_024 as query;
use crate::cards::prelude::*;

fn has_gabumon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_GABUMON.matches(&d))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_gabumon_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn name_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-024",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEAST],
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
            "[When Digivolving] If this Digimon has [Gabumon] in its digivolution cards, gain 1 memory.",
            "【進化時】このデジモンの進化元に「ガブモン」があるとき、メモリーを+1する。",
            "【進化時】此數碼寶貝的進化元有「加布獸」時，記憶體+1。",
            "【进化时】当此数码宝贝的进化源中存在“加布兽”时，内存值+1。",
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
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always, // [All Turns]
        apply: PersistentApply::Conditional {
            condition: name_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static GARU_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_memory_when_gabumon_underneath() {
        let reg = Registry::new(vec![&CARD, &GABUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-GABU"]));
        g.players[0].hand = vec!["BT5-024".into()];
        g.players[0].deck = vec!["T-GABU".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 2, "−2 digivolve +1 Gabumon-under");
    }

    #[test]
    fn inherited_dp_all_turns_even_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &GARU_TOP]);
        let mut g = Game::new();
        g.turn = 1; // OPPONENT's turn — [All Turns] still applies
        g.players[0].battle.push(inst(1, &["BT5-024", "T-GTOP"])); // WereGarurumon top
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 9000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            9000,
            "8000 + 1000 ([All Turns])"
        );
    }
}
