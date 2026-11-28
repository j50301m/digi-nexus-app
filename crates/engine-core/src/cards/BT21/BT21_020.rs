//! BT21-020 Aldamon（アルダモン） — Digimon / Red / Lv.5 / DP 8000 / play 8 / Hybrid / Variable / [Wizard].
//! Digivolve: Red Lv.4: Cost 4.
//! [Effect]
//!   When any of your Digimon with [Agunimon] or [BurningGreymon] in their digivolution cards would
//!     digivolve into this card in the hand, reduce the digivolution cost by 1.
//!   ＜Security A. +1＞
//!   [On Deletion] You may play 1 red Tamer card with inherited effects from your hand or trash
//!     without paying the cost.
//! [Inherited] [On Deletion] You may play 1 red Tamer card with inherited effects from your hand or
//!   trash without paying the cost.
//! [Security] (none)
//!
//! References: §4-3-2.

use crate::card_query::catalog::bt21_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_020::PLAY_GATE;

/// "a red Tamer card with inherited effects".
fn red_tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Red) && tamer_with_inherited(&d)
}

/// `[WouldBeDigivolved]` reducer: −1 when the source's digivolution cards contain [Agunimon] or
/// [BurningGreymon] and the digivolve is INTO this card.
fn would_digivolve_reduce(ctx: &IncomingDigivolutionCtx) -> RunResult {
    let has = ctx.digivolving_digimon_sources().iter().any(|iid| {
        ctx.game.instance(iid).is_some_and(|inst| {
            inst.under_cards(ctx.registry).any(|(_, d)| {
                query::NAME_EXACT_AGUNIMON.matches(&d)
                    || query::NAME_EXACT_BURNINGGREYMON.matches(&d)
            })
        })
    });
    if !has {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

/// `[On Deletion]` (printed + inherited): play 1 red Tamer with inherited effects from hand/trash free.
fn on_deletion_play_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        red_tamer_with_inherited,
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT21-020",
    name: "アルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(4),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 red Tamer card with inherited effects from your hand or trash without paying the cost.",
                "【消滅時】自分の手札/トラッシュから、進化元効果を持つ赤のテイマーカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌/廢卡區中，1張持有進化元效果的紅色馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的红色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 red Tamer card with inherited effects from your hand or trash without paying the cost.",
                "【消滅時】自分の手札/トラッシュから、進化元効果を持つ赤のテイマーカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌/廢卡區中，1張持有進化元效果的紅色馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌/废弃区中，不支付费用登场1张拥有进化源效果的红色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When any of your Digimon with [Agunimon] or [BurningGreymon] in their digivolution cards would digivolve into this card in the hand, reduce the digivolution cost by 1.",
                "進化元に「アグニモン」/「ヴリトラモン」がある自分のデジモンが手札のこのカードに進化するとき、支払う進化コスト-1。",
                "我方進化元中有「火神獸」/「炎龍獸」的數碼寶貝進化成手牌中的這張卡片時，耗費進化消耗值-1。",
                "当我方进化源中存在“火神兽”/“炎龙兽”的数码宝贝将要进化成手牌中的此卡牌时，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_digivolve_reduce(ctx),
        }),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_tamer(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_tamer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AGUNIMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A red Tamer with an inherited box.
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTM",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // WouldDigivolve: a source carrying [Agunimon] under it digivolves into Aldamon for 4 − 1 = 3.
    #[test]
    fn agunimon_source_reduces_digivolve_cost() {
        let reg = Registry::new(vec![&CARD, &AGUNIMON, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        // Source: a Lv.4 red top over an [Agunimon] under-card.
        g.players[0].battle.push(inst(1, &["T-AGU", "T-P4"]));
        g.players[0].hand = vec!["BT21-020".into()];
        g.players[0].deck = vec!["T-P4".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // 8000 Aldamon over a Lv.4 → printed cost 4, reduced to 3.
        assert_eq!(
            c.memory,
            before - 3,
            "digivolve cost 4 − 1 = 3 (Agunimon under-card)"
        );
    }

    // A COPY ALREADY ON THE FIELD must not answer for the copy in hand: this box is
    // `once_per_turn: false`, so §15-14-1 caps nothing and N field copies would mean N extra
    // reductions. 4 − 1 = 3, never 4 − 2 = 2.
    //
    // What holds that up is now the keying, not the gate: moved this box to
    // `ActiveAt::Hand`, which the on-field sweeps cannot produce, so the field copy below is never
    // collected in the first place. Reverting `Ctx::digivolving_into_this_card` alone no longer
    // turns this red — the test that does is `sim::digivolve`'s
    // `on_field_copy_does_not_answer_the_in_hand_window`. This one pins the board result.
    #[test]
    fn field_copy_does_not_stack_its_reduction() {
        let reg = Registry::new(vec![&CARD, &AGUNIMON, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-AGU", "T-P4"]));
        g.players[0].battle.push(inst(2, &["BT21-020"])); // a second Aldamon, already on the field
        g.players[0].hand = vec!["BT21-020".into()];
        g.players[0].deck = vec!["T-P4".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().memory,
            before - 3,
            "one digivolution, one −1: the field copy is in nobody's hand"
        );
    }

    // WouldDigivolve negative: no [Agunimon]/[BurningGreymon] under-card → full cost 4.
    #[test]
    fn no_reduction_without_matching_under_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4", "T-P4"]));
        g.players[0].hand = vec!["BT21-020".into()];
        g.players[0].deck = vec!["T-P4".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            before - 4,
            "full cost 4 (no matching under-card)"
        );
    }

    // [On Deletion]: play a red Tamer with inherited effects from hand for free.
    #[test]
    fn on_deletion_plays_red_tamer_free() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's Aldamon
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 40;
        let mut ald = inst(1, &["BT21-020"]);
        ald.suspended = true;
        g.players[0].battle.push(ald);
        g.players[0].hand = vec!["T-RTM".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RTM")),
            "red Tamer played"
        );
        assert_eq!(c.memory, before, "the Tamer was played for free");
    }

    static HOST20: CardDef = CardDef {
        number: "T-HOST20",
        name: "Hostmon20",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // Inherited [On Deletion]: Aldamon BURIED under a host — the host's deletion still fires
    // Aldamon's inherited box (whole-stack deletion), playing a red Tamer free.
    #[test]
    fn inherited_on_deletion_plays_red_tamer_free() {
        let reg = Registry::new(vec![&CARD, &HOST20, &RED_TAMER, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks and deletes p0's host (buries Aldamon with it)
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 0;
        g.next_iid = 40;
        let mut host = inst(1, &["BT21-020", "T-HOST20"]);
        host.suspended = true;
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["T-RTM".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RTM")),
            "the inherited [On Deletion] played the red Tamer free"
        );
    }
}
