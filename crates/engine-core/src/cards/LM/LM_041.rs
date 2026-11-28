//! LM-041 Regalecusmon（レガレクスモン） — Digimon / blue/black / Lv.6 / DP 12000 / play 12.
//! Mega / Virus / Aquatic / DS.
//! Digivolve: blue/black Lv.5: cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[DS] trait: Cost 3
//! [On Play] [When Digivolving] 1 of your Digimon with the [DS] trait unsuspends.[When Digivolving] [When Attacking] [Once Per Turn] If you have 1 or more memory, your opponent adds their top security card to the hand. Then, if you have 1 or less, until your opponent's turn ends, 1 of their Digimon or Tamers can't suspend.
//! Inherited: none
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-041

//! Official Q&A: none published.

use crate::card_query::catalog::lm_041 as query;

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_041::*;
fn unsuspend_ds(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::your_digimon().with_trait(&query::DS),
            false,
            &UNSUSPEND_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Unsuspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}
fn memory_effect(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if memory_from(ctx.game, ctx.controller) >= 1
        && let Some(top) = ctx.game.security_len(opp).checked_sub(1)
    {
        return Ok(Outcome::then_sequence(
            vec![Op::MoveToHand {
                player: opp,
                zone: CardZone::Security,
                indices: vec![top],
            }],
            |ctx, _| cannot_suspend(ctx),
        ));
    }
    cannot_suspend(ctx)
}
fn cannot_suspend(ctx: &Ctx) -> RunResult {
    if memory_from(ctx.game, ctx.controller) > 1 {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            ctx.game
                .live_top(ctx.registry, &i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &RESTRICT_PICK)?
            .first()
            .cloned()
        {
            Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Suspend,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "LM-041",
    name: "レガレクスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["DS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| unsuspend_ds(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| memory_effect(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your Digimon with the [DS] trait unsuspends.",
                "【登場時】【進化時】特徴に「DS」を持つ自分のデジモン1体をアクティブにする。",
                "【登場時】【進化時】將我方1隻擁有「DS」特徵的數碼寶貝置為活動狀態。",
                "【登场时】【进化时】将我方1只拥有“DS”特征的数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] If you have 1 or more memory, your opponent adds their top security card to the hand. Then, if you have 1 or less, until your opponent's turn ends, 1 of their Digimon or Tamers can't suspend.",
                "【進化時】【アタック時】[ターンに1回]メモリーが1以上なら、相手は自身のセキュリティを上から1枚手札に加える。その後、メモリーが1以下なら、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【進化時】【攻擊時】［每回合1次］若記憶體在1以上，對方從自身安全區最上面將1張卡片加入手牌。之後，若記憶體在1以下，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【进化时】【攻击时】[每回合1次]若内存值为1或更多，则对方将其安防区最上方的1张卡牌加入手牌。此后，若内存值不多于1，则直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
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

    static DS: CardDef = CardDef {
        number: "T-DS",
        name: "DS source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        traits: &[crate::TypeTrait::DS],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn exactly_one_memory_runs_both_conditions_and_shared_turn_limit() {
        let reg = registry(vec![&DS]);
        let mut g = game();
        g.memory = 4;
        g.players[0]
            .battle
            .push(instance(1, &["T-DS"]).with_suspended(true));
        g.players[0].hand = vec!["LM-041".into()];
        g.players[1].battle.push(instance(20, &["T-TAMER"]));
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            digivolve(),
            &[Answer::Iids(vec![1]), Answer::Iids(vec![20])],
        );
        assert_eq!(e.committed().players[1].security.len(), 5);
        assert!(!e.committed().players[0].battle[0].suspended);
        assert!(crate::restriction_active(
            e.committed(),
            &reg,
            20,
            Restriction::Suspend
        ));
        scripted(&mut e, attack(), &[]);
        assert_eq!(e.committed().players[1].security.len(), 4);
    }
    #[test]
    fn high_memory_only_removes_security_and_zero_memory_only_locks() {
        for memory in [0, 2] {
            let reg = registry(vec![]);
            let mut g = game();
            g.memory = memory;
            g.players[0].battle.push(instance(1, &["LM-041"]));
            g.players[1].battle.push(instance(20, &["T-TAMER"]));
            let mut e = Engine::new(g, &reg);
            let answers = if memory == 0 {
                vec![Answer::Iids(vec![20])]
            } else {
                vec![]
            };
            scripted(&mut e, attack(), &answers);
            assert_eq!(
                e.committed().players[1].security.len(),
                if memory == 0 { 5 } else { 4 }
            );
            assert_eq!(
                crate::restriction_active(e.committed(), &reg, 20, Restriction::Suspend),
                memory == 0
            );
        }
    }
}
