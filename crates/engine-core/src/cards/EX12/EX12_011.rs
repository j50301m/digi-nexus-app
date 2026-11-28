//! EX12-011 Seasarmon（シーサモン） — digimon / red / Lv.4 / DP 5000 / play 5 / Champion / Vaccine / [Holy Beast]·[Shambala]·[TB].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: [特殊進化] 〔進化〕特徴「シャンバラ」を持つLv.3:コスト2
//! ≪突進≫【登場時】【進化時】DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】このデジモンをDP+2000。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_011::DELETE_PICK;

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with 5000 DP or less (mandatory;
/// no legal target ⇒ no-op).
fn delete_low_dp(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-011",
    name: "シーサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.3 w/[Shambala] trait" — trait line, no colour gate.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["シャンバラ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_BEAST,
        crate::TypeTrait::SHAMBALA,
        crate::TypeTrait::TB,
    ],
    properties: &[Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 5000 DP or less.",
            "【登場時】【進化時】DP5000以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】消滅對方1隻DP值5000以下的數碼寶貝。",
            "【登场时】【进化时】消灭对方1只DP不高于5000的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_low_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_low_dp(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        // [Inherited][Your Turn] This Digimon gets +2000 DP.
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 4000 DP opponent Digimon (legal delete target).
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 6000 DP opponent Digimon (over the cap — never a candidate).
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.3 Yellow [Shambala] source — matches ONLY the SDC trait line (not the Red line).
    static SHAM3: CardDef = CardDef {
        number: "T-SHAM3",
        name: "Shamrookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SHAMBALA],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-011");
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "Red Lv.3 line + Lv.3 [Shambala] SDC"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シャンバラ"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.properties.contains(&Property::Raid),
            "printed ＜Raid＞"
        );
        assert_eq!(
            CARD.effects.len(),
            2,
            "[On Play] + [When Digivolving] share the body"
        );
        assert_eq!(
            CARD.persistent.len(),
            1,
            "the inherited [Your Turn] +2000 DP"
        );
    }

    // [On Play]: deletes the ≤5000 DP opponent Digimon; the 6000 DP one survives.
    #[test]
    fn on_play_deletes_low_dp_opponent() {
        let reg = Registry::new(vec![&CARD, &LOW, &HIGH, &FILL]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].hand = vec!["EX12-011".into()];
        g.players[1].battle.push(inst(2, &["T-LOW"]));
        g.players[1].battle.push(inst(3, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![2])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the 4000 DP Digimon was deleted"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-LOW"),
            "T-LOW went to the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the 6000 DP Digimon survives"
        );
    }

    // No opponent Digimon at ≤5000 DP → the mandatory delete has no legal target and no-ops
    // (EX10-053 no-candidate idiom).
    #[test]
    fn no_legal_target_is_a_noop() {
        let reg = Registry::new(vec![&CARD, &HIGH]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX12-011"]));
        g.players[1].battle.push(inst(2, &["T-HIGH"]));
        let answers = [Answer::Iids(vec![])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX12-011".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match delete_low_dp(&ctx).expect("no pause") {
            crate::OutcomeData::Nothing => {}
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::Delete { .. })),
                    "no delete without a ≤5000 DP target, got {ops:?}"
                );
            }
            other => panic!("expected no delete, got {other:?}"),
        }
    }

    // SDC + [When Digivolving]: digivolving from a Yellow Lv.3 [Shambala] source rides the SDC
    // line at cost 2 and fires the delete.
    #[test]
    fn sdc_from_shambala_costs_two_and_deletes() {
        let reg = Registry::new(vec![&CARD, &SHAM3, &LOW, &FILL]);
        let mut g = base_game();
        g.memory = 2; // exactly the SDC cost
        g.players[0].battle.push(inst(1, &["T-SHAM3"]));
        g.players[0].hand = vec!["EX12-011".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(2, &["T-LOW"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        let top = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .and_then(|i| i.stack_top())
            .map(String::as_str);
        assert_eq!(
            top,
            Some("EX12-011"),
            "digivolved onto the [Shambala] source"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "paid the SDC cost 2 (2 → 0)");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "[When Digivolving] deleted the ≤5000 DP Digimon"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
