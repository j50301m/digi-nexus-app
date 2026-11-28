//! BT25-015 Garudamon（ガルダモン） — digimon / red·green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Birdkin]·[Iliad]·[TS].
//! Digivolve: colors red·green; cost 4; level 4.
//! Effect: [特殊進化] 〔進化〕特徴「巨鳥型」/「TS」を持つLv.4:コスト3
//! ≪突進≫≪不屈≫【登場時】【進化時】DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【お互いのターン】[ターン1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_015::DELETE_PICK;

/// `[On Play]`/`[When Digivolving]`: delete 1 opponent Digimon with 6000 DP or less (mandatory).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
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
    number: "BT25-015",
    name: "ガルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Giant Bird]/[TS] trait: trait "/" OR = two lines.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["巨鳥型"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BIRDKIN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Raid, Property::Fortitude],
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
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
                "【お互いのターン】[ターン1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        // Inherited [All Turns][OPT]: battle-win (survived) → trash the opponent's top security.
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    // [All Turns] — no turn gate; the M-B trigger already guarantees a survived
                    // Digimon-vs-Digimon battle win by the carrier.
                    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: 1 - ctx.controller,
                        n: 1,
                    }]))
                },
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A Lv.6 top that buries Garudamon and wins battles (12000 DP).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn printed_keywords_and_or_lines() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Fortitude));
        assert_eq!(
            CARD.attribute.as_trait(),
            ["ワクチン種"],
            "§2-3-2: the [Vaccine] attribute cell IS a trait"
        );
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.colors.len() <= 1 && r.traits.len() <= 1),
            "dual colour and trait-/ lines are each split into OR lines"
        );
    }

    // [On Play]: delete the 3000 DP Digimon; the 9000 one is out of range.
    #[test]
    fn on_play_deletes_up_to_6000() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-015".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"], false));
        g.players[1].battle.push(inst(11, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤6000 Digimon is a candidate");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 one stayed"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Garudamon also deletes a ≤6000 DP foe.
    #[test]
    fn when_digivolving_deletes_up_to_6000() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &SMALL, &BIG]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].hand = vec!["BT25-015".into()];
        g.players[1].battle.push(inst(10, &["T-SMALL"], false));
        g.players[1].battle.push(inst(11, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤6000 Digimon died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 one stayed"
        );
    }

    // [On Play] with no ≤6000 candidate: a silent no-op (mandatory delete, empty pool).
    #[test]
    fn on_play_no_candidate_is_noop() {
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-015".into()];
        g.players[1].battle.push(inst(11, &["T-BIG"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 11));
    }

    // Inherited [All Turns][OPT]: a battle win with Garudamon buried trashes the opponent's top
    // security card.
    #[test]
    fn inherited_battle_win_trashes_top_security() {
        let reg = Registry::new(vec![&CARD, &TOP, &SMALL, &FILL]);
        let mut g = base();
        // Attacker stack: Garudamon buried under a 12000 top.
        g.players[0]
            .battle
            .push(inst(1, &["BT25-015", "T-TOP"], false));
        g.players[1].battle.push(inst(10, &["T-SMALL"], true)); // suspended → attackable
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the battle was won"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the inherited box trashed the opponent's top security card"
        );
    }

    // Q6261: an equal-DP double KO (the carrier dies at the same timing) never fires the
    // inherited box — the winner must SURVIVE.
    #[test]
    fn q6261_double_ko_does_not_fire_inherited() {
        // Same 12000 top on both sides → §14-2-1 double KO.
        let reg = Registry::new(vec![&CARD, &TOP, &FILL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["BT25-015", "T-TOP"], false));
        g.players[1].battle.push(inst(10, &["T-TOP"], true)); // suspended → attackable
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier died too"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "Q6261: no security trash on a simultaneous double-KO"
        );
    }
}
