//! BT5-010 Greymon（グレイモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Champion, [Dinosaur], Vaccine.
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [When Digivolving] If this Digimon has [Agumon] in its digivolution cards, gain 1 memory.
//! Inherited: [Your Turn] While this Digimon has [Omnimon] or [Greymon] (other than [DoruGreymon],
//!            [BurningGreymon], or [DexDoruGreymon]) in its name, it gets +2000 DP.
//! Security: (none)

use crate::card_query::catalog::bt5_010 as query;
use crate::cards::prelude::*;

fn has_agumon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_AGUMON.matches(&d))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_agumon_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn name_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::PRINTED_1)
            || greymon_named(&d, &crate::card_query::catalog::bt5_010::NAME_CONTAINS_1)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-010",
    name: "グレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DINOSAUR],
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
            "[When Digivolving] If this Digimon has [Agumon] in its digivolution cards, gain 1 memory.",
            "【進化時】このデジモンの進化元に「アグモン」があるとき、メモリーを+1する。",
            "【進化時】此數碼寶貝的進化元有「亞古獸」時，記憶體+1。",
            "【进化时】当此数码宝贝的进化源中存在“亚古兽”时，内存值+1。",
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
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: name_dp_condition,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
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
    static OTHER3: CardDef = CardDef {
        number: "T-OTH3",
        name: "Other3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Greymon]-family carrier (for the inherited DP test).
    static METAL: CardDef = CardDef {
        number: "T-MGREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_memory_when_agumon_underneath() {
        let reg = Registry::new(vec![&CARD, &AGUMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-AGU"]));
        g.players[0].hand = vec!["BT5-010".into()];
        g.players[0].deck = vec!["T-AGU".into()]; // §8-1-3 draw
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
        // cost 2 paid (3 → 1), then +1 from the [When Digivolving] (1 → 2).
        assert_eq!(e.committed().memory, 2, "−2 digivolve +1 Agumon-under");
    }

    #[test]
    fn no_memory_without_agumon() {
        let reg = Registry::new(vec![&CARD, &OTHER3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["T-OTH3"]));
        g.players[0].hand = vec!["BT5-010".into()];
        g.players[0].deck = vec!["T-OTH3".into()];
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
        assert_eq!(
            e.committed().memory,
            1,
            "only −2 digivolve, no Agumon under"
        );
    }

    #[test]
    fn inherited_dp_for_greymon_family_carrier() {
        let reg = Registry::new(vec![&CARD, &METAL]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0].battle.push(inst(1, &["BT5-010", "T-MGREY"])); // MetalGreymon top
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 10000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000,
            "8000 + 2000 (name has Greymon)"
        );
    }
}
