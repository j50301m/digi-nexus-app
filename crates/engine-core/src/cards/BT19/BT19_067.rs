//! BT19-067 Impmon（インプモン） — Digimon / Purple / Lv.3 / DP 2000 / play 4 / Rookie / Virus / [Evil].
//! Digivolve: Purple Lv.2: Cost 0.
//! [Effect]
//!   [On Play] If you have 1 or fewer Tamers, you may play 1 purple Tamer with a play cost of 4 or
//!     less from your trash without paying the cost.
//! [Inherited]
//!   ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was
//!     battling.)
//! [Security] (none)
//! Q&A: none.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_067::PLAY_TAMER_GATE;

/// "a purple Tamer with a play cost of 4 or less" — the trash play candidate.
fn purple_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::Purple)
        && d.is_play_cost_at_most(4)
}

/// How many Tamers the controller has in play — battle-area instances whose TOP card is a Tamer.
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count()
}

// [On Play]: "If you have 1 or fewer Tamers, you may play 1 purple Tamer (cost ≤4) from trash free."
fn on_play(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_tamer_le4, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT19-067",
    name: "インプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] If you have 1 or fewer Tamers, you may play 1 purple Tamer with a play cost of 4 or less from your trash without paying the cost.",
            "【登場時】自分のテイマーが1体以下なら、自分のトラッシュから、紫の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
            "【登場時】若我方馴獸師在1隻以下，從我方廢卡區中，1張紫色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
            "【登场时】若我方场上存在的驯兽师不多于1张，则可以从我方的废弃区中，不支付费用登场1张登场费用不高于4的紫色驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    // inherited ＜Retaliation＞ (live only as a digivolution card under a Digimon).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE_TAMER4: CardDef = CardDef {
        number: "T-PT4",
        name: "Purpletamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PURPLE_TAMER5: CardDef = CardDef {
        number: "T-PT5",
        name: "Pricytamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5), // cost 5 → NOT a candidate
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_line_and_inherited_retaliation() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.next_iid = 30;
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(2) && r.cost == 0)
        );
        // Inherited box live only when buried (a digivolution card under a Digimon).
        g.players[0].battle.push(inst(1, &["BT19-067", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["BT19-067"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "inherited ＜Retaliation＞ on the carrier"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Retaliation),
            "not printed on the top card"
        );
    }

    // [On Play] with 0 Tamers + a purple cost-4 Tamer in trash → play it for free as a Tamer.
    #[test]
    fn on_play_plays_purple_tamer_from_trash() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER4, &PURPLE_TAMER5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4; // hard-play Impmon (cost 4) → 4-4=0, turn doesn't end
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-067".into()];
        // Trash: a cost-4 purple Tamer (candidate) + a cost-5 purple Tamer (NOT a candidate).
        g.players[0].trash = vec!["T-PT5".into(), "T-PT4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().any(|c| c == "T-PT4")
                            && !options.iter().any(|c| c == "T-PT5"),
                        "only the cost-≤4 purple Tamer is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PT4")),
            "the purple cost-4 Tamer was played from the trash for free"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PT5"),
            "the cost-5 Tamer is untouched"
        );
    }

    // >1 Tamer in play ⇒ the [On Play] does nothing (no gate offered).
    #[test]
    fn on_play_skipped_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT19-067".into()];
        g.players[0].trash = vec!["T-PT4".into()];
        g.players[0].battle.push(inst(10, &["T-PT4"])); // Tamer #1
        g.players[0].battle.push(inst(11, &["T-PT4"])); // Tamer #2 → "1 or fewer" fails
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // No gate at all: the [On Play] is skipped, so the play resolves with no decision.
        assert_eq!(
            r,
            StepResult::Idle,
            "no decision — clause skipped with >1 Tamer"
        );
        assert!(
            e.committed().players[0].trash.iter().any(|x| x == "T-PT4"),
            "trash Tamer not played"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
