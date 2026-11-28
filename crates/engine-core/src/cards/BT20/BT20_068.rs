//! BT20-068 Bakemon（バケモン） — Digimon / Purple / Lv.4 / DP 4000 / play cost 4 / Champion / Virus /
//!   [Ghost]·[LIBERATOR].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Violet Inboots] from your hand
//!     without paying the cost.
//! [Inherited]
//!   [On Deletion] Gain 1 memory.
//! [Security] (none)
//!
//! - effect[0] `[When Digivolving]`: gated on "1 or fewer Tamers" (count the controller's battle-area
//!   Tamer instances ≤ 1) → OPTIONALLY play 1 [Violet Inboots] (the Tamer BT20-088) from your hand for
//!   free. The play is a single "you may" clause over the hand → `play_one_card_from_zones_gated`
//!   (labeled yes/no then mandatory pick; no candidate / >1 Tamer ⇒ the whole clause is skipped).
//!   [Violet Inboots] is a Tamer, so the free play enters it as a Tamer (`Op::PlayCardFromZone` by
//!   card type, the helper's behaviour).
//! - inherited `[On Deletion]`: gain 1 memory — a role-scoped `When::OnDeletion` `ActiveAt::Inherited`
//!   effect for whatever sits on top of Bakemon.

use crate::card_query::catalog::bt20_068 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_068::PLAY_GATE;

/// "1 [Violet Inboots]" — the exact-named Tamer (alias-aware bare-bracket reference).
fn violet_inboots(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// The controller's number of battle-area Tamers (top card is a Tamer).
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[When Digivolving]`: if you have ≤1 Tamer, you may play 1 [Violet Inboots] from hand free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers" gate fails
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], violet_inboots, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT20-068",
    name: "バケモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::GHOST, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Gain 1 memory.",
                "【消滅時】メモリー+1。",
                "【消滅時】記憶體+1。",
                "【消灭时】内存值+1。",
            ),
        },
        EffectText {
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
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Violet Inboots] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「ヴァイオレット・インブーツ」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「紫靴」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“薇奥莱特·因卜兹”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A stand-in [Violet Inboots] Tamer (the real BT20-088 isn't in this minimal registry).
    static VIOLET: CardDef = CardDef {
        number: "T-VI",
        name: "ヴァイオレット・インブーツ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    fn drive(e: &mut Engine, gate: bool) -> StepResult {
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(gate)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(gate)),
            };
        }
        r
    }

    // ≤1 Tamer, opt in → [Violet Inboots] enters as a Tamer for free.
    #[test]
    fn plays_violet_inboots_when_le1_tamer() {
        let reg = Registry::new(vec![&CARD, &SRC3, &VIOLET]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT20-068".into(), "T-VI".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let r = drive(&mut e, true);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VI")),
            "[Violet Inboots] played as a Tamer for free"
        );
    }

    // 2 Tamers already in play → the "1 or fewer Tamers" gate fails → no play offered.
    #[test]
    fn no_play_when_two_or_more_tamers() {
        let reg = Registry::new(vec![&CARD, &SRC3, &VIOLET, &TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(2, &["T-TMR"]));
        g.players[0].battle.push(inst(3, &["T-TMR"])); // 2 Tamers
        g.players[0].hand = vec!["BT20-068".into(), "T-VI".into()];
        g.players[0].deck = vec!["T-SRC3".into()];
        let mut e = Engine::new(g, &reg);
        let r = drive(&mut e, true);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-VI")),
            "the ≤1-Tamer gate failed → [Violet Inboots] not played"
        );
    }

    // Inherited [On Deletion]: Bakemon buried under a host deleted (§17 DP→0) → gain 1 memory.
    #[test]
    fn inherited_on_deletion_gains_memory() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        let mut carrier = inst(1, &["BT20-068", "T-HOST"]);
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-9000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(carrier);
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.memory - before,
            1,
            "inherited [On Deletion] gained 1 memory"
        );
    }
}
