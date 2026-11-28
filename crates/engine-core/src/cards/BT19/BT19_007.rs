//! BT19-007 Guilmon（ギルモン） — Red Digimon / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Reptile].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Start of Your Main Phase] If you have [Takato Matsuki] or [Calumon], gain 1 memory.
//! Inherited: [All Turns] While you have 0 or less memory, add 2000 to this Digimon's DP deletion
//!            effects' maximums.
//! Q&A:
//!   Q3059: "while you have 0 or less memory" = your memory at 0..=10 on the opponent's side, read
//!          when a DP-based deletion effect activates.
//!   Q3060: "add X to the maximum" raises the numeric cap a DP-based deletion effect can reach.
//!   Q3061: only DP-based deletion effects with a SHOWN numeric cap are augmentable (not "≤ this
//!          Digimon's DP").

use crate::card_query::catalog::bt19_007 as query;

use crate::cards::prelude::*;

/// "[Takato Matsuki] or [Calumon]" — a bracket-name reference (§2-3-1 exact, alias-aware via `name_is`).
fn takato_or_calumon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1) || d.matches_name(&query::NAME_EXACT_2)
}

/// `[Start of Your Main Phase]`: gain 1 memory if you control a [Takato Matsuki]/[Calumon] card.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        takato_or_calumon(d)
    }) {
        return Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]));
    }
    Ok(Outcome::Nothing)
}

fn inherited_cap_bonus_condition(pctx: &PersistentCtx) -> bool {
    // "While you have 0 or less memory" (Q3059: the controller's memory ≤ 0 on their side). Read
    // recursion-safely off the game memory normalised to the controller's perspective.
    crate::memory_from(pctx.game, pctx.controller) <= 0
}

pub static CARD: CardDef = CardDef {
    number: "BT19-007",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase]",
            "【自分のメインフェイズ開始時】",
            "【我方主要階段開始時】",
            "【我方的主要阶段开始时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] If you have [Takato Matsuki] or [Calumon], gain 1 memory.",
            "【自分のメインフェイズ開始時】自分の「松田啓人」/「クルモン」がいるなら、メモリー+1。",
            "【我方主要階段開始時】若場上存在我方「松田啟人」/「古樂獸」，記憶體+1。",
            "【我方的主要阶段开始时】若我方的场上存在“松田启人”/“古乐兽”，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::StartOf(Phase::Main),
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| start_of_main(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_cap_bonus_condition,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 2000,
                scope: DpDeletionCapScope::ThisDigimon,
            }],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAKATO: CardDef = CardDef {
        number: "T-TAK",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTH",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase] with a [Takato Matsuki] in play → gain 1 memory.
    #[test]
    fn start_main_with_takato_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TAKATO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT19-007"]));
        g.players[0].battle.push(on_field(2, &["T-TAK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "gained 1 memory (controls [Takato Matsuki])"
        );
    }

    // [Start of Your Main Phase] with no [Takato Matsuki]/[Calumon] → no memory gain.
    #[test]
    fn start_main_without_named_no_gain() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["BT19-007"]));
        g.players[0].battle.push(on_field(2, &["T-OTH"])); // not Takato/Calumon
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            2,
            "no qualifying card → no memory gain"
        );
    }

    // Inherited PROVIDER (BT9 M1): buried while the controller has ≤0 memory contributes +2000 to the
    // DP-deletion cap; at >0 memory it contributes nothing.
    #[test]
    fn inherited_cap_bonus_gated_on_memory() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.memory = -1; // ≤0 on the controller's side
        g.players[0]
            .battle
            .push(on_field(1, &["BT19-007", "T-TOP"])); // Guilmon buried
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 2000,
                    scope: DpDeletionCapScope::ThisDigimon
                }
            )),
            "≤0 memory → +2000 cap bonus"
        );
        g.memory = 3; // >0
        let mods2 = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods2
                .iter()
                .any(|m| matches!(m, Modifier::DpDeletionCapBonus { .. })),
            ">0 memory → no cap bonus"
        );
    }
    #[test]
    fn inherited_bonus_changes_which_digimon_is_deleted() {
        crate::persistent_test_support::assert_deletion_cap(&CARD, 2000);
    }
}
