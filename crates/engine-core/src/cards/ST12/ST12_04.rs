//! ST12-04 Huckmon（ハックモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mini Dragon], Data.
//! Digivolve: 0 from a Lv.2 Red.
//! Effect: [Your Turn][Once Per Turn] When you play a Digimon with [Sistermon] in its name, gain
//!         1 memory.
//! Inherited: [All Turns] While this Digimon has [Huckmon] in its name or [Royal Knight] in its
//!            traits, it gets +1000 DP.
//! Security: (none)

use crate::card_query::catalog::st12_04 as query;
use crate::cards::prelude::*;

fn on_sistermon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn] only
        }
        let CardPlayFacts { iid, player, .. } = play.receipt();
        if *player != ctx.controller {
            return false; // "When YOU play a Digimon"
        }
        // The played Digimon's name must contain "Sistermon" (alias-aware).
        if !top_card_def(ctx.game, ctx.registry, iid.clone())
            .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_1))
        {
            return false;
        }
        true
    })
}

fn on_sistermon_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST12-04",
    name: "ハックモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Red],
    attribute: Attribute::Data,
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
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play a Digimon with [Sistermon] in its name, gain 1 memory.",
            "【自分のターン】［ターンに1回］名称に「シスタモン」を含む自分のデジモンが登場したとき、メモリー+1。",
            "【我方回合】［每回合1次］我方名稱包含「修女獸」的數碼寶貝登場時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方名称中包含“修女兽”的数码宝贝登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_sistermon_played_trigger)),
            run: |ctx| on_sistermon_played(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |argument_0| {
                inherited_huckmon_rk_condition(
                    argument_0,
                    &crate::card_query::catalog::st12_04::NAME_CONTAINS_2,
                    &crate::card_query::catalog::st12_04::TRAIT_EXACT_1,
                )
            },
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Sistermon-named Digimon to play (a Rookie, cost 0 so memory stays on p0's side).
    static SISTER: CardDef = CardDef {
        number: "T-SISTER",
        name: "シスタモン テスト",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A carrier whose name has neither Huckmon nor a Royal Knight trait — so the inherited DP
    // bonus depends purely on the carrier's identity.
    static PLAINTOP: CardDef = CardDef {
        number: "T-PLAINTOP",
        name: "Plaintopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RKTOP: CardDef = CardDef {
        number: "T-RKTOP",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &SISTER, &OTHER, &PLAINTOP, &RKTOP])
    }

    #[test]
    fn playing_a_sistermon_gains_one_memory_once() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST12-04"])); // Huckmon in play
        g.next_iid = 100; // played cards get fresh iids (avoid colliding with the manual iid 1)
        g.players[0].hand = vec!["T-SISTER".into(), "T-SISTER".into()];
        let mut e = Engine::new(g, &reg);
        // Play the first Sistermon (cost 0) → +1 memory.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 1);
        // A second Sistermon the same turn → no further memory ([Once Per Turn]).
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 1);
    }

    #[test]
    fn playing_a_non_sistermon_gains_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(stack_of(1, &["ST12-04"]));
        g.next_iid = 100;
        g.players[0].hand = vec!["T-OTHER".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 0);
    }

    #[test]
    fn inherited_dp_reads_the_carrier_identity() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        // Huckmon as a digivolution card under a plain (non-RK, non-Huckmon) Lv.4 → no bonus.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST12-04", "T-PLAINTOP"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 4000);
        assert_eq!(effective_dp(&g, &reg, 1), 4000);
        // Under a Royal Knight carrier → +1000.
        g.players[0]
            .battle
            .push(stack_of(2, &["ST12-04", "T-RKTOP"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(effective_dp(&g, &reg, 2), 5000);
    }
}
