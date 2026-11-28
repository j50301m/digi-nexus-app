//! BT5-083 Megidramon（メギドラモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega, [Evil Dragon]
//! [Four Great Dragons], Virus.
//! Digivolve: Purple Lv.5: Cost 3 / Red Lv.5: Cost 3 (TWO alternative lines).
//! Effect: [When Digivolving] Both players trash the top 5 cards of their decks.
//!         [On Deletion] If you have a Tamer in play, you may play 1 level 6 Digimon card with
//!         [Gallantmon] in its name from your hand or trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! DATA FIX: the `storage/cards.jsonl` dump shows the digivolve requirement as purple only; the
//! dtcg oracle reads "PurpleRed 3 from Lv.5" — i.e. Purple OR Red Lv.5 cost 3 as TWO alternative
//! lines (M12 multi-line, the BT3-040 idiom), NOT a single both-colour source. Authored as two
//! `DigivolveReq` entries.
//!
//! - effect[0] `[When Digivolving]`: BOTH players trash the top 5 of their decks — `Op::TrashTopDeck
//!   { p0, 5 }` + `Op::TrashTopDeck { p1, 5 }` (mandatory, no prompt).
//! - effect[1] `[On Deletion]`: gate "you have a Tamer in play" (manual battle scan, your side),
//!   then an optional "you may play 1 level 6 [Gallantmon] Digimon from your hand OR trash without
//!   paying its memory cost" via `common::play_one_card_from_zones_gated(&[Hand, Trash], …)` (no
//!   "[On Play] don't activate" text → the played Gallantmon fires its [On Play] normally).

use crate::card_query::catalog::bt5_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_083::PLAY_GALLANTMON_GATE;

fn is_lv6_gallantmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(6)
        && query::NAME_CONTAINS_GALLANTMON.matches(&d)
}

// "you have a Tamer in play" — a battle-area Tamer on the controller's side.
fn controls_tamer(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|inst| top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()))
}

// [When Digivolving] Both players trash the top 5 cards of their decks.
fn when_digivolving_both_trash5(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck { player: me, n: 5 },
        Op::TrashTopDeck {
            player: 1 - me,
            n: 5,
        },
    ]))
}

// [On Deletion] If you have a Tamer in play, you may play 1 level 6 [Gallantmon] Digimon from
// hand or trash for free.
fn on_deletion_play_gallantmon(ctx: &ActivationCtx) -> RunResult {
    if !controls_tamer(ctx) {
        return Ok(Outcome::Nothing); // "If you have a Tamer in play"
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        is_lv6_gallantmon,
        &PLAY_GALLANTMON_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT5-083",
    name: "メギドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::EVIL_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[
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
                "[When Digivolving] Both players trash the top 5 cards of their decks.",
                "【進化時】お互いのデッキの上から5枚破棄する。",
                "【進化時】雙方從卡組最上面廢除5張卡片。",
                "【进化时】丢弃双方卡组最上方的5张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you have a Tamer in play, you may play 1 level 6 Digimon card with [Gallantmon] in its name from your hand or trash without paying its memory cost.",
                "【消滅時】自分のテイマーがいるとき、自分の手札かトラッシュから、名称に「デュークモン」を含むLv.6のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】場上存在我方馴獸師時，從我方的手牌或廢卡區中，1張名稱包含「紅蓮騎士獸」的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】当我方的场上存在驯兽师时，可以从我方的手牌或废弃区中，不支付费用登场1张名称中包含“公爵兽”的Lv.6数码宝贝卡牌。",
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
                run: |ctx| when_digivolving_both_trash5(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play_gallantmon(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Redfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GALLANTMON: CardDef = CardDef {
        number: "T-GAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // DATA FIX: a RED Lv.5 source can digivolve into Megidramon (the red alternative line), and
    // [When Digivolving] both players trash 5.
    #[test]
    fn red_line_digivolve_and_both_trash_5() {
        let reg = Registry::new(vec![&CARD, &RED5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["T-R5"], false)); // a RED Lv.5 source
        g.players[0].hand = vec!["BT5-083".into()];
        g.players[0].deck = vec!["T-FILL".into(); 8]; // ≥5 + the §8-1-3 draw
        g.players[1].deck = vec!["T-FILL".into(); 8];
        let p0_deck_before = g.players[0].deck.len();
        let p1_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        // No [When Digivolving] decision (mass mandatory).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the red Lv.5 cost-3 line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("BT5-083"),
            "the red Lv.5 digivolved into Megidramon"
        );
        // Both decks lost 5 to the trash; p0 also drew 1 (§8-1-3) — net p0 deck -6.
        assert_eq!(c.players[0].deck.len(), p0_deck_before - 6);
        assert_eq!(c.players[1].deck.len(), p1_deck_before - 5);
        assert_eq!(c.players[0].trash.len(), 5);
        assert_eq!(c.players[1].trash.len(), 5);
    }

    // [On Deletion] with a Tamer in play: may play a level 6 [Gallantmon] from trash for free.
    #[test]
    fn on_deletion_plays_gallantmon_with_a_tamer() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &GALLANTMON, &TAMER, &BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's Megidramon in battle
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT5-083"], true)); // suspended ⇒ attackable
        g.players[0].battle.push(stack_of(2, &["T-TMR"], false)); // a Tamer in play
        g.players[0].trash = vec!["T-GAL".into()]; // a level 6 [Gallantmon] in trash
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the trash Gallantmon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // Megidramon deleted
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAL")),
            "a level 6 [Gallantmon] was played from trash"
        );
    }

    // [On Deletion] with NO Tamer in play: the clause is skipped entirely (no prompt).
    #[test]
    fn on_deletion_skipped_without_a_tamer() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON, &BIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT5-083"], true));
        g.players[0].trash = vec!["T-GAL".into()]; // a Gallantmon, but no Tamer in play
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        // No [On Deletion] prompt (the Tamer gate fails) — the deletion resolves directly.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // deleted
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-GAL".to_string()),
            "Gallantmon stayed in trash"
        );
    }
}
