//! BT17-066 HippoGryphonmon（ヒポグリフォモン） — Digimon / Purple·Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Mythical Beast].
//! Digivolve: Purple/Yellow Lv.4: Cost 4.
//! Special Digivolution Condition: [Digivolve] [Darcmon]: Cost 3
//! Effect: ＜Blocker＞
//!         [When Digivolving] You may play 1 level 3 purple or yellow Digimon card from your hand
//!           without paying the cost.
//! Inherited: ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_066::PLAY_GATE;

/// "1 level 3 purple or yellow Digimon card."
fn lv3_purple_or_yellow(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && (d.printed_colors().contains(&Color::Purple)
            || d.printed_colors().contains(&Color::Yellow))
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lv3_purple_or_yellow, &PLAY_GATE)
}
pub static CARD: CardDef = CardDef {
    number: "BT17-066",
    name: "ヒポグリフォモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Darcmon]: Cost 3
        DigivolveReq {
            name_exact: Some("ダルクモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may play 1 level 3 purple or yellow Digimon card from your hand without paying the cost.",
            "【進化時】自分の手札から、紫/黄のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
            "【進化時】從我方手牌中，1張紫色/黃色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【进化时】可以从我方的手牌中，不支付费用登场1张Lv.3的紫色/黄色数码宝贝卡牌。",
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
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DARCMON: CardDef = CardDef {
        number: "T-DARC",
        name: "ダルクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    #[test]
    fn special_digivolve_from_darcmon_costs_3() {
        // [Darcmon]: Cost 3 line is present on the def.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ダルクモン") && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [When Digivolving]: play a purple Lv.3 from hand for free (the red Lv.3 is not offered).
    #[test]
    fn when_digivolving_plays_lv3_purple_from_hand() {
        let reg = Registry::new(vec![&CARD, &DARCMON, &PURPLE3, &RED3]);
        let mut g = game();
        // a Darcmon on the board to digivolve from.
        g.players[0].battle.push(inst(1, &["T-DARC"]));
        g.players[0].hand = vec!["BT17-066".into(), "T-P3".into(), "T-R3".into()];
        g.players[0].deck = vec!["T-P3".into(); 3]; // §8-1-3 digivolve draw source
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut offered_red = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    if options.iter().any(|c| c == "T-R3") {
                        offered_red = true;
                    }
                    let pos = options
                        .iter()
                        .position(|c| c == "T-P3")
                        .expect("purple offered");
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                // DARCMON (Yellow Lv.4) now satisfies both the split Yellow colour line
                // (cost 4) and the special [Darcmon] line (cost 3) — pick either (index 0); this
                // test only checks which cards get played, not the exact cost paid.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(!offered_red, "the red Lv.3 is not a valid play");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P3")),
            "the purple Lv.3 was played from hand for free"
        );
    }

    // Inherited ＜Blocker＞: the carrier (HippoGryphonmon buried under another Digimon) grants Blocker.
    #[test]
    fn inherited_blocker_granted() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-066", "T-TOP"])); // HippoGryphonmon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "inherited ＜Blocker＞ grants the carrier Blocker"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
