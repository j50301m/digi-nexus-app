//! BT20-025 Wingdramon（ウイングドラモン） — digimon / blue·red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Sky Dragon].
//! Digivolve: colors blue·red; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕「コアドラモン」:コスト3
//! 【登場時】【進化時】DP6000以下の相手のデジモン1体を消滅させる。【お互いのターン】このデジモンは「エグザモン」のジョグレス進化で、「スレイヤードラモン」・Lv.6としても扱う。
//! Inherited: ≪Sアタック+1≫（このデジモンがチェックする枚数+1）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_025::DELETE_PICK;

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with ≤6000 DP (printed numeric cap).
fn delete_le6000(ctx: &Ctx) -> RunResult {
    let targets = ctx.all_digimons(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
    );
    let Some(iid) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-025",
    name: "ウイングドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Coredramon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("コアドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SKY_DRAGON],
    // N7: also treated as Lv.6 [Slayerdramon] for [Examon]'s DNA digivolution (Q4314).
    dna_treat_as: &[DnaTreatAs {
        target_name: "エグザモン",
        turn: TurnScope::Always,
        target_origin: None,
        as_name: Some("スレイヤードラモン"),
        as_level: 6,
    }],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【登場時】【進化時】DP6000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值6000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::DnaTreatAs(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon is also treated as Lv.6 [Slayerdramon] for [Examon]'s DNA digivolution.",
                "【お互いのターン】このデジモンは「エグザモン」のジョグレス進化で、「スレイヤードラモン」・Lv.6としても扱う。",
                "【雙方回合】此數碼寶貝在「艾克薩獸」的合體進化中，也可視為「斬龍獸」・Lv.6。",
                "【双方的回合】在“艾可萨兽”的合步进化中，此数码宝贝也视为“斩龙兽”·Lv.6。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le6000(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_le6000(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CORE: CardDef = CardDef {
        number: "T-CORE",
        name: "コアドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_LOW: CardDef = CardDef {
        number: "T-FLOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_HIGH: CardDef = CardDef {
        number: "T-FHI",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: delete the ≤6000 opponent (the 6000 one), the 7000 one stays.
    #[test]
    fn on_play_deletes_le6000() {
        let reg = Registry::new(vec![&CARD, &FOE_LOW, &FOE_HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-025".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FLOW"])); // 6000 — deletable
        g.players[1].battle.push(inst(11, &["T-FHI"])); // 7000 — safe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 6000 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 7000 opp stays (>6000)"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): delete the ≤6000 opponent, via a real
    // digivolve off the special [Coredramon] line.
    #[test]
    fn when_digivolving_deletes_le6000() {
        let reg = Registry::new(vec![&CARD, &CORE, &FOE_LOW, &FOE_HIGH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-CORE"]));
        g.players[0].hand = vec!["BT20-025".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FLOW"])); // 6000 — deletable
        g.players[1].battle.push(inst(11, &["T-FHI"])); // 7000 — safe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // CORE now satisfies both a split colour line and the special
                // [Coredramon] line — pick whichever is cheapest (index 0); this test only checks
                // board state, not the exact cost paid.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 6000 opp was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 7000 opp stays (>6000)"
        );
    }

    // Special digivolve line: digivolving from a [Coredramon] costs 3.
    #[test]
    fn special_digivolve_line_from_coredramon() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("コアドラモン") && r.cost == 3)
        );
        // Printed Blue/Red Lv.4 cost-4 line — a colour list in ONE slot is an OR (Q2965,),
        // so two single-colour lines.
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 4)
        );
    }

    // N7: the dna_treat_as field carries exactly the [Examon]→Lv.6 [Slayerdramon] entry (the engine's
    // `dna_cost` consumer is authoritatively tested in `sim::execute_and_dna_material_tests`).
    #[test]
    fn dna_treat_as_field_present() {
        assert_eq!(CARD.dna_treat_as.len(), 1);
        let t = &CARD.dna_treat_as[0];
        assert_eq!(t.target_name, "エグザモン");
        assert_eq!(t.as_name, Some("スレイヤードラモン"));
        assert_eq!(t.as_level, 6);
    }

    // Inherited ＜Security A. +1＞: while Wingdramon is a digivolution card the carrier checks +1.
    #[test]
    fn inherited_security_attack() {
        let reg = Registry::new(vec![&CARD, &FOE_HIGH]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-025", "T-FHI"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "inherited ＜Security A. +1＞"
        );
    }
}
