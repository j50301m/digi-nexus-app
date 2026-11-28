//! BT14-014 MetalGreymon ACE（メタルグレイモンACE） — digimon / red / Lv.5 / DP 8000 / play 4 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕名称に「グレイモン」を含むLv.4:コスト3
//! ［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【登場時】【進化時】DP6000以下の相手のデジモン1体を消滅させる。
//! [特別ルール] ≪オーバーフロー《-3》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-3）
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_014::DELETE_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT14-014");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining the sole hand counter
    // declines the counter itself (single-counter collapse, ST20-11).
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn delete_le_6000(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT14-014",
    name: "メタルグレイモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            // The printed [Special Digivolution Condition] names NO colour, so this line
            // must not inherit the cost-area line's one.
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("グレイモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    also_named: &["メタルグレイモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手札］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手札］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【登場時】【進化時】DP6000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值6000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le_6000(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le_6000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 [Greymon]-name source (satisfies the printed Red Lv.4 line).
    static GREYMON4: CardDef = CardDef {
        number: "T-G4",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_6K: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_8K: CardDef = CardDef {
        number: "T-O8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_and_ace_name_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT14-014"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(crate::test_name_is(&CARD, "メタルグレイモン"));
        assert!(crate::test_name_is(&CARD, "メタルグレイモンACE"));
    }

    // [When Digivolving]: digivolve onto Greymon → delete the ≤6000 opp; the 8000 survives.
    #[test]
    fn when_digivolving_deletes_le_6000() {
        let reg = Registry::new(vec![&CARD, &GREYMON4, &OPP_6K, &OPP_8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-G4"], false));
        g.players[0].hand = vec!["BT14-014".into()];
        g.players[0].deck = vec!["T-G4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O6"], false));
        g.players[1].battle.push(inst(11, &["T-O8"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Red") && labels[1].en.contains("Greymon"))
        );
        r = e.answer_choice(Answer::Number(0)); // Choose the printed colour condition.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deleted the ≤6000 opp"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 opp survives"
        );
    }

    // effects[1] [On Play] (a direct hand play, not a digivolution): deletes the ≤6000 opponent.
    #[test]
    fn on_play_from_hand_deletes_le_6000() {
        let reg = Registry::new(vec![&CARD, &OPP_6K, &OPP_8K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-014".into()];
        g.players[1].battle.push(inst(10, &["T-O6"], false));
        g.players[1].battle.push(inst(11, &["T-O8"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deleted the <=6000 opp via the direct-play [On Play] box"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 opp survives"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, the defender blast-digivolves
    // their Lv.4 Greymon into MetalGreymon for cost 0; the [When Digivolving] delete then fires.
    #[test]
    fn blast_counter_from_hand_during_attack() {
        let reg = Registry::new(vec![&CARD, &GREYMON4, &OPP_6K]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks p1's Greymon
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // p0 attacker is ≤6000 DP so MetalGreymon's [When Digivolving] can DELETE it (removing the
        // battle), letting the blast-digivolved MetalGreymon survive on the field.
        g.players[0].battle.push(inst(1, &["T-O6"], false)); // p0 attacker (6000)
        g.players[1].battle.push(inst(2, &["T-G4"], true)); // p1 Greymon (suspended, attackable)
        g.players[1].hand = vec!["BT14-014".into()];
        g.players[1].deck = vec!["T-G4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // The single hand counter goes to its optional source pick (ST20-11 collapse).
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    assert_eq!(labels.len(), 2);
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // delete the attacker
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst2 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst2.stack(),
            vec!["T-G4", "BT14-014"],
            "blast-digivolved into MetalGreymon"
        );
        assert!(
            !c.players[1].hand.iter().any(|x| x == "BT14-014"),
            "left the hand"
        );
    }

    // §4-19 ＜Overflow (-3)＞: leaving the field costs the controller 3 memory.
    #[test]
    fn overflow_loses_3_memory_on_leave() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        let mut mg = inst(1, &["BT14-014"], false);
        mg.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-8000),
            crate::DurationData::ThisTurn, // 0 DP → rule-check deletion (a field leave)
        ));
        g.players[0].battle.push(mg);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalGreymon left (0 DP)"
        );
        assert_eq!(c.memory, 2, "Overflow(-3): lost 3 memory (5 → 2)");
    }
}
