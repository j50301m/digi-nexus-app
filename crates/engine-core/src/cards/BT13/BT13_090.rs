//! BT13-090 LordKnightmon（ロードナイトモン） — Digimon / Purple / Lv.6 / DP 11000 / play 12 / Mega / Virus / Holy Warrior · Royal Knight
//! Digivolve: Purple Lv.5 cost 3
//! [Effect]
//!   [On Play][When Digivolving] You may return 1 card with [Lucemon] in its name or the [Royal Knight]
//!     trait from your trash to the hand.
//!   [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, gain 1 memory for each of
//!     your Digimon with the [Royal Knight] trait.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: none.

use crate::card_query::catalog::bt13_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_090::RETURN_GATE;
use crate::decision::prompt::catalog::bt13_090::RETURN_PICK;

fn lucemon_or_rk(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_LUCEMON.matches(&d)
        || crate::card_query::catalog::bt13_090::TRAIT_EXACT_1.matches(&d)
}

// [On Play][When Digivolving]: you may return 1 [Lucemon]/RK card from trash to hand.
fn return_lucemon_rk(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let has = ctx
        .game
        .trash(p)
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(lucemon_or_rk));
    if !has {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        // A trash card with [Lucemon] in name OR the [Royal Knight] trait — built as an explicit list
        // (the OR of name + trait can't be a single CardFilter).
        let idxs: Vec<usize> = ctx
            .game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(lucemon_or_rk))
            .map(|(i, _)| i)
            .collect();
        let opts: Vec<CardId> = idxs.iter().map(|&i| ctx.game.trash(p)[i].clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&idx) = idxs.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// [Opponent's Turn][OPT] when an opp Digimon attacks, gain 1 memory per your RK Digimon.
fn opp_attack_gain_memory(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let count = ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::bt13_090::TRAIT_EXACT_1),
        )
        .len() as i32;
    if count == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: p,
        delta: count,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-090",
    name: "ロードナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may return 1 card with [Lucemon] in its name or the [Royal Knight] trait from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、名称に「ルーチェモン」を含むか、特徴に「ロイヤルナイツ」を持つカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張名稱包含「光明獸」、或擁有「皇家騎士」特徵的卡片放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张名称中包含“光明兽”或拥有“皇家骑士”特征的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, gain 1 memory for each of your Digimon with the [Royal Knight] trait.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、特徴に「ロイヤルナイツ」を持つ自分のデジモン1体ごとにメモリー+1。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，我方每有1隻擁有「皇家騎士」特徵的數碼寶貝，記憶體+1。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，我方场上每存在1只拥有“皇家骑士”特征的数码宝贝，内存值+1。",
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
                run: |ctx| return_lucemon_rk(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_lucemon_rk(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opp_attack_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RK: CardDef = CardDef {
        number: "T-RK",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ROYAL_KNIGHT],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: return a [Royal Knight] card from trash to hand.
    #[test]
    fn on_play_returns_rk_from_trash() {
        let reg = Registry::new(vec![&CARD, &RK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT13-090".into()];
        g.players[0].trash = vec!["T-RK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RK"),
            "RK returned to hand"
        );
        assert!(c.players[0].trash.is_empty(), "left the trash");
    }

    // [Opponent's Turn] opp attacks → +1 memory per RK (LordKnightmon + 1 RK = 2).
    #[test]
    fn opp_attack_gains_memory_per_rk() {
        let reg = Registry::new(vec![&CARD, &RK, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // p1 has the memory; p0 view is +3
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-090"])); // an RK (LordKnightmon)
        g.players[0].battle.push(inst(2, &["T-RK"])); // another RK
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        g.players[0].security = vec!["T-OPP".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        // The OPT trigger is mandatory-beneficial (no yes/no), so it resolves without a decision.
        assert_ne!(r, StepResult::AwaitDecision);
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0) - before,
            2,
            "+1 memory per RK Digimon (LordKnightmon + RK = 2)"
        );
    }

    // box1 [When Digivolving]: digivolving into LordKnightmon also returns an RK card from trash.
    #[test]
    fn when_digivolving_returns_rk_from_trash() {
        static HOST5: CardDef = CardDef {
            number: "T-HOST5",
            name: "T-HOST5",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RK, &HOST5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-HOST5"]));
        g.players[0].hand = vec!["BT13-090".into()];
        g.players[0].trash = vec!["T-RK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RK"),
            "RK returned to hand"
        );
        assert!(c.players[0].trash.is_empty(), "left the trash");
    }
}
