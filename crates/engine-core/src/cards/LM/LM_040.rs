//! LM-040 Vikemon（ヴァイクモン） — Digimon / blue/yellow / Lv.6 / DP 12000 / play 12.
//! Mega / Free / Beastkin.
//! Digivolve: blue/yellow Lv.5: cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] [Shakkoumon]/[Zudomon]: Cost 3
//! ＜Iceclad＞[When Digivolving] Trash any 4 digivolution cards from your opponent's Digimon.[When Attacking] [Once Per Turn] If your opponent has no Digimon with as many or more digivolution cards as this Digimon, it unsuspends. Then, all of your opponent's Security Digimon get -6000 DP for the turn.(Rule) Trait: Has [Sea Beast] Type.
//! Inherited: none
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-040

//! Official Q&A: Q4843.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_040::*;
fn trash_four(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(trash_any_n_dv_under_opponent(
        ctx,
        4,
        &TRASH_PICK,
    )?))
}
fn attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let count = digivolution_card_count(ctx.game, &me);
    if ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .all(|i| digivolution_card_count(ctx.game, i) < count)
    {
        Ok(Outcome::then_sequence(
            vec![Op::Unsuspend { iid: me }],
            |ctx, _| security_dp(ctx),
        ))
    } else {
        security_dp(ctx)
    }
}
fn security_dp(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ModifySecurityDp {
        player: 1 - ctx.controller,
        delta: -6000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "LM-040",
    name: "ヴァイクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    form: Form::Mega,
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::BEASTKIN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("シャッコウモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("ズドモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Iceclad],
    rule_traits: &["海獣型"],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_four(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attack(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-1",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Iceclad＞", "≪氷装≫", "《冰裝》", "《冰装》"),
        },
        EffectText {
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
                "[When Digivolving] Trash any 4 digivolution cards from your opponent's Digimon.",
                "【進化時】相手のデジモンの進化元を選んで4枚破棄する。",
                "【進化時】選擇並廢除4張對方數碼寶貝的進化元卡。",
                "【进化时】选择并丢弃对方数码宝贝的4张进化源。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If your opponent has no Digimon with as many or more digivolution cards as this Digimon, it unsuspends. Then, all of your opponent's Security Digimon get -6000 DP for the turn.",
                "【アタック時】[ターンに1回]進化元枚数がこのデジモン以上の相手のデジモンがいないなら、このデジモンをアクティブにする。その後、ターン終了まで、相手のセキュリティデジモン全てをDP-6000。",
                "【攻擊時】［每回合1次］若場上不存在對方進化元卡張數多於等於此數碼寶貝的數碼寶貝，將此數碼寶貝置為活動狀態。之後，在回合結束前，對方全體安全區數碼寶貝DP值-6000。",
                "【攻击时】[每回合1次]若对方场上不存在进化源张数与此数码宝贝进化源张数相同或更多的数码宝贝，则将此数码宝贝转换为活跃状态。此后，直到回合结束为止，对方所有安防数码宝贝的DP-6000。",
            ),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Base",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Low target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "High target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    fn instance(iid: crate::Iid, stack: &[&str]) -> Instance {
        Instance::new(iid, stack.iter().map(|c| c.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 3;
        g.players[0].deck = vec!["T-FILL".into(); 12];
        g.players[1].deck = vec!["T-FILL".into(); 12];
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(); 6];
        g.ensure_next_iid(100);
        g
    }
    fn registry(extra: Vec<&'static CardDef>) -> Registry {
        let mut cards = vec![&CARD, &FILL, &BASE, &LOW, &HIGH, &TAMER];
        cards.extend(extra);
        Registry::new(cards)
    }
    fn digivolve() -> Action {
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }
    }
    fn attack() -> Action {
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }
    }
    fn scripted(e: &mut Engine, action: Action, answers: &[Answer]) {
        assert!(
            crate::legal_actions(e.committed(), e.registry())
                .unwrap()
                .contains(&action)
        );
        let mut step = e.act(action);
        let mut cursor = 0;
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let answer = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let value = answers
                        .get(cursor)
                        .unwrap_or_else(|| panic!("unexpected decision {:?}", e.decision()))
                        .clone();
                    cursor += 1;
                    value
                }
            };
            let saved = serde_json::to_vec(&e.snapshot()).unwrap();
            *e = Engine::restore(serde_json::from_slice(&saved).unwrap(), e.registry());
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(cursor, answers.len());
    }

    #[test]
    fn digivolving_trashes_four_across_multiple_stacks() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-BASE"]));
        g.players[0].hand = vec!["LM-040".into()];
        g.players[1].battle = vec![
            instance(20, &["T-FILL", "T-FILL", "T-HIGH"]),
            instance(21, &["T-FILL", "T-FILL", "T-HIGH"]),
        ];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, digivolve(), &[Answer::Indices(vec![0, 1, 2, 3])]);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .all(|i| i.stack().len() == 1)
        );
        assert_eq!(e.committed().players[1].trash.len(), 4);
    }
    #[test]
    fn security_dp_reduction_runs_when_unsuspend_condition_fails() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-040"]));
        g.players[1].battle.push(instance(20, &["T-HIGH"]));
        g.players[1].security = vec!["T-HIGH".into(); 3];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, attack(), &[]);
        assert_eq!(e.committed().players[0].battle.len(), 1);
        assert!(e.committed().players[0].battle[0].suspended);
        assert_eq!(e.committed().players[1].security.len(), 2);
    }
    #[test]
    fn fewer_opponent_sources_unsuspends_only_once_per_turn() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-FILL", "LM-040"]));
        g.players[1].battle.push(instance(20, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, attack(), &[]);
        assert!(!e.committed().players[0].battle[0].suspended);
        scripted(&mut e, attack(), &[]);
        assert!(e.committed().players[0].battle[0].suspended);
    }
    #[test]
    fn iceclad_battle_uses_sources_instead_of_dp() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-FILL", "LM-040"]));
        g.players[1]
            .battle
            .push(instance(20, &["T-HIGH"]).with_suspended(true));
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }

    static SHAKKOUMON: CardDef = CardDef {
        number: "T-SHAKKOU",
        name: "シャッコウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static ZUDOMON: CardDef = CardDef {
        number: "T-ZUDO",
        name: "ズドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn each_named_special_line_digivolves_for_three() {
        for base in ["T-SHAKKOU", "T-ZUDO"] {
            let reg = registry(vec![&SHAKKOUMON, &ZUDOMON]);
            let mut g = game();
            g.players[0].battle.push(instance(1, &[base]));
            g.players[0].hand = vec!["LM-040".into()];
            let mut e = Engine::new(g, &reg);
            scripted(&mut e, digivolve(), &[]);
            assert_eq!(e.committed().memory, 7);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some("LM-040")
            );
        }
    }
}
