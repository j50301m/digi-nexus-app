//! BT10-081 Baalmon（バアルモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Free,
//! [Wizard]/[Bagra Army].
//! Digivolve: Purple 3 from Lv.4.
//! Effect:
//!   [When Attacking] You may trash up to 3 cards from the top of your deck.
//!   [On Deletion] If you have 10 or more cards in your trash, you may play 1 [Beelzemon] from your
//!     trash without paying its play cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Attacking]` (M6 mill idiom): an optional "up to 3" mill — a labeled number pick
//!   `0..=3` (0 = decline) then `Op::TrashTopDeck`.
//! - effect[1] `[On Deletion]`: Q2001 — the trash-count is read AT RESOLUTION, AFTER the deletion's
//!   own cards have reached the trash (`[On Deletion]` resolves once the card is gone), so 9 + this
//!   stack ⇒ ≥10 fires. Gate on `trash.len() >= 10`, then an optional labeled "you may play 1
//!   [Beelzemon] from trash free" via `play_one_card_from_zones_gated`.

use crate::card_query::catalog::bt10_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_081::BEELZE_GATE;
use crate::decision::prompt::catalog::bt10_081::MILL_PROMPT;

/// "1 [Beelzemon]" in the trash — name-CONTAINS (alias-aware) Digimon.
fn beelzemon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_BEELZEMON.matches(&d)
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let deck = ctx.game.deck_len(p);
    if deck == 0 {
        return Ok(Outcome::Nothing);
    }
    // "up to 3" optional mill — labeled number pick (0 declines).
    // The mill is paid out of the controller's OWN deck and nothing in this box scales with it.
    let n = ctx.pick_number_prompt(0, 3.min(deck as i32), NumberSense::SelfCost, &MILL_PROMPT)?;
    if n <= 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: p,
        n: n as u8,
    }]))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    // Q2001: the trash-count is read here, AFTER the deletion's own cards reached the trash.
    if ctx.game.trash_len(ctx.controller) < 10 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], beelzemon, &BEELZE_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT10-081",
    name: "バアルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::BAGRA_ARMY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may trash up to 3 cards from the top of your deck.",
                "【アタック時】自分のデッキの上から3枚まで破棄できる。",
                "【攻擊時】可以從我方卡組最上面廢除至多3張卡片。",
                "【攻击时】可以丢弃我方卡组最上方的最多3张卡牌。",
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
                "[On Deletion] If you have 10 or more cards in your trash, you may play 1 [Beelzemon] from your trash without paying its play cost.",
                "【消滅時】自分のトラッシュが10枚以上のとき、自分のトラッシュから、「ベルゼブモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】我方廢卡區有10張卡片以上時，從我方廢卡區中，1張「墮天地獄獸」不需耗費消耗值即可登場。",
                "【消灭时】当我方的废弃区中有10张或更多卡牌时，可以从我方的废弃区中，不支付费用登场1张“别西卜兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BEELZE: CardDef = CardDef {
        number: "T-BEELZE",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx
                            .pick_digimon(crate::FilterData::any_digimon().min_dp(7000), false)?
                        {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn when_attacking_mills_up_to_three() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT10-081"));
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let before_deck = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(3)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            before_deck - c.players[0].deck.len(),
            3,
            "milled 3 from the deck top"
        );
        assert_eq!(c.players[0].trash.len(), 3);
    }

    #[test]
    fn on_deletion_plays_beelzemon_when_trash_ten_or_more() {
        // 9 in trash before; Baalmon's own deletion (top + nothing else) pushes it to 10 → fires.
        let reg = Registry::new(vec![&CARD, &BEELZE, &FILLER, &DELETER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-DEL"));
        g.players[0].battle.push(on_field(2, "BT10-081"));
        // 8 filler + 1 Beelzemon = 9 in trash; deleting Baalmon adds its top (1) → 10.
        g.players[0].trash = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-BEELZE".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // delete Baalmon (iid 2)
                    let pick = if options.contains(&2) { 2 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BEELZE")),
            "Beelzemon was played from trash for free (trash reached 10 at resolution)"
        );
    }

    #[test]
    fn on_deletion_no_play_below_ten() {
        let reg = Registry::new(vec![&CARD, &BEELZE, &FILLER, &DELETER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "T-DEL"));
        g.players[0].battle.push(on_field(2, "BT10-081"));
        // 7 filler + 1 Beelzemon = 8; +1 (Baalmon's top) = 9 < 10 → no play.
        g.players[0].trash = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-BEELZE".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) { 2 } else { options[0] };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BEELZE")),
            "below 10 in trash → no free Beelzemon play"
        );
    }
}
