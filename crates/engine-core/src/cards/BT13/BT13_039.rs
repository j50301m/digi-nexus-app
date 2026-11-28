//! BT13-039 KnightChessmon（ナイトチェスモン） — Yellow/Black Digimon, Lv.4, DP 4000, play cost 5, Champion, Virus,
//! [Puppet].
//! Digivolve: Yellow/Black Lv.3: Cost 3.
//! [Special Digivolution Condition] [Digivolve] 2 from Lv.3 w/[Chessmon] in name.
//! Effect: [On Deletion] If it's your turn, you may play 1 level 4 or lower Digimon card with
//!         [Chessmon] in its name from your hand without paying the cost.
//! Inherited: ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase)
//! Security: (none)
//!
//! - digivolve: the printed Lv.3 cost-3 line PLUS the special "2 from Lv.3 w/[Chessmon] in name"
//!   (a name-scoped cheaper line — `name: Some("チェスモン")`, contains/alias-aware).
//! - `[On Deletion]`: the BT13 Chessmon chain shared body (Lv ≤4, no trash-bonus clause).
//! - inherited ＜Reboot＞: role-scoped `Persistent` grant.

use crate::cards::card_bt13_035::chessmon_on_deletion_play;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_039::PLAY_GATE;
use crate::decision::prompt::catalog::bt13_039::PLAY_PICK;

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    chessmon_on_deletion_play(ctx, 4, false, &PLAY_GATE, &PLAY_PICK)
}

pub static CARD: CardDef = CardDef {
    number: "BT13-039",
    name: "ナイトチェスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] 2 from a Lv.3 w/[Chessmon] in name.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            name: Some("チェスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] If it's your turn, you may play 1 level 4 or lower Digimon card with [Chessmon] in its name from your hand without paying the cost.",
            "【消滅時】自分のターンなら、自分の手札から、名称に「チェスモン」を含むLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【消滅時】若是我方回合，從我方手牌中，1張名稱包含「棋獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
            "【消灭时】若在我方的回合中，则可以从我方的手牌中，不支付费用登场1张名称中包含“棋兽”且等级不高于Lv.4的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PAWN: CardDef = CardDef {
        number: "T-PAWN",
        name: "ポーンチェスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion] on your turn: play a Lv.≤4 [Chessmon] from hand free.
    #[test]
    fn on_deletion_plays_chessmon_free() {
        let reg = Registry::new(vec![&CARD, &PAWN, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-039"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        g.players[0].hand = vec!["T-PAWN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PAWN")),
            "the [Chessmon] was played free"
        );
    }

    #[test]
    fn special_digivolve_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("チェスモン") && r.cost == 2 && r.level == Some(3)),
            "the 'w/[Chessmon] in name' Lv.3 cost-2 line is present"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
