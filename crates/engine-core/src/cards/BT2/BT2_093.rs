//! BT2-093 Shield of the Just（ファイナル・エリシオン） — option / red / Lv.— / DP — / play 6 / — / — / (none).
//! Digivolve: (none).
//! Effect: 【メイン】DP5000以下の相手のデジモン1体を消滅させる。赤の自分のテイマーがいるとき、代わりに、DP8000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: 【セキュリティ】このカードの【メイン】効果を発揮する。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_093::DELETE_PICK;

/// "you have a red Tamer in play" — any battle-area top card that is a Tamer with Red in its colors.
fn has_red_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    })
}

fn main_delete(ctx: &Ctx) -> RunResult {
    // The red-Tamer branch raises the single delete's DP cap (5000 → 8000), it does not add a
    // second delete ("delete 1 … with 8000 DP or less INSTEAD").
    let cap: i32 = if has_red_tamer(ctx) { 8000 } else { 5000 };
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(cap).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT2-093",
    name: "ファイナル・エリシオン",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(6),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's Digimon with 5000 DP or less. If you have a red Tamer in play, delete 1 of your opponent's Digimon with 8000 DP or less instead.",
                "【メイン】DP5000以下の相手のデジモン1体を消滅させる。赤の自分のテイマーがいるとき、代わりに、DP8000以下の相手のデジモン1体を消滅させる。",
                "【主要】消滅對方1隻DP值5000以下的數碼寶貝。場上存在我方紅色馴獸師時，則可消滅對方1隻DP值8000以下的數碼寶貝。",
                "【主要】消灭对方1只DP不高于5000的数码宝贝。当我方的场上存在红色驯兽师时，则效果改为消灭对方1只DP不高于8000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTM",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A red Digimon source on p0's field satisfies the §4-22 colour requirement for using this
    // red Option WITHOUT being a red Tamer — so the "no red Tamer" 5000-cap branch is exercised.
    static RED_SRC: CardDef = CardDef {
        number: "T-RSRC",
        name: "Red Source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // No red Tamer: only ≤5000 is in range (the 7000 one is untargetable).
    #[test]
    fn without_red_tamer_only_5000_in_range() {
        let reg = Registry::new(vec![&CARD, &MID, &SMALL, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT2-093".into()];
        // §4-22: a red Digimon (not a Tamer) satisfies the colour requirement to use this red Option.
        g.players[0].battle = vec![inst(20, &["T-RSRC"])];
        g.players[1].battle = vec![inst(10, &["T-MID"]), inst(11, &["T-SML"])];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        if let DecisionKind::ChooseDigimon { options, .. } = kind {
            assert!(
                options.contains(&11) && !options.contains(&10),
                "only the 5000 one is in range"
            );
        } else {
            panic!("expected a digimon choice");
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 11));
    }

    // effect[1] [Security]: activates the same [Main] delete body (no red Tamer → cap 5000).
    #[test]
    fn security_activates_the_delete_at_base_cap() {
        let reg = Registry::new(vec![&CARD, &MID, &SMALL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-MID"])); // attacker (also the 7000-DP non-target)
        g.players[1].battle.push(inst(2, &["T-SML"])); // 5000 DP → in range
        g.players[0].security = vec!["BT2-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&2) && !options.contains(&1),
                        "only the ≤5000 one is in range (no red Tamer)"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤5000 opponent was deleted from security"
        );
    }

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTM",
        name: "Blue Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: "a red Tamer in play" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the cap is 8000 and
    // the 7000 Digimon is in range. (§4-22 is satisfied by a plain red Digimon so only the cap
    // is under test.)
    #[test]
    fn with_a_tamer_that_is_red_only_by_effect_8000_in_range() {
        let reg = Registry::new(vec![&CARD, &MID, &SMALL, &BLUE_TAMER, &RED_SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT2-093".into()];
        let mut tamer = inst(1, &["T-BTM"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![tamer, inst(20, &["T-RSRC"])];
        g.players[1].battle = vec![inst(10, &["T-MID"])]; // 7000
        let mut e = Engine::new(g, &reg);
        act_scripted_with(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])],
            |d| {
                if let DecisionKind::ChooseDigimon { options, .. } = &d.kind {
                    assert!(
                        options.contains(&10),
                        "the Tamer is red NOW, so the 7000 one is in range"
                    );
                }
            },
        );
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    // With a red Tamer: the cap rises to 8000, so the 7000 Digimon becomes a legal target.
    #[test]
    fn with_red_tamer_8000_in_range() {
        let reg = Registry::new(vec![&CARD, &MID, &SMALL, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT2-093".into()];
        g.players[0].battle = vec![inst(1, &["T-RTM"])];
        g.players[1].battle = vec![inst(10, &["T-MID"])]; // 7000
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let kind = e
            .decision()
            .expect("decision")
            .kind
            .selection_kind()
            .clone();
        if let DecisionKind::ChooseDigimon { options, .. } = kind {
            assert!(
                options.contains(&10),
                "the 7000 one is in range with a red Tamer"
            );
        } else {
            panic!("expected a digimon choice");
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }
}
