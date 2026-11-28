//! BT5-016 WarGreymon（ウォーグレイモン） — digimon / red / Lv.6 / DP 11000 / play 11 / Mega / Vaccine / [Dragonkin].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: 【進化時】このデジモンの進化元に名称に「グレイモン」を含むデジモンカードがあるとき、≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。
//! Inherited: 【アタック時】DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_016::DELETE_BLOCKER;
use crate::decision::prompt::catalog::bt5_016::DELETE_LE3000;

fn has_greymon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| greymon_named(&d, &crate::card_query::catalog::bt5_016::NAME_CONTAINS_1))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_greymon_under(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().has_keyword(Property::Blocker),
        false,
        &DELETE_BLOCKER,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_LE3000,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-016",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DRAGONKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If a Digimon card with [Greymon] in its name (other than [DoruGreymon], [BurningGreymon], or [DexDoruGreymon]) is in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with ＜Blocker＞.",
                "【進化時】このデジモンの進化元に名称に「グレイモン」を含むデジモンカードがあるとき、≪ブロッカー≫を持つ相手のデジモン1体を消滅させる。",
                "【進化時】此數碼寶貝的進化元有名稱包含「暴龍獸」的數碼寶貝卡時，消滅對方1隻持有《格擋》的數碼寶貝。",
                "【进化时】当此数码宝贝的进化源中存在名称中包含“暴龙兽”的数码宝贝卡牌时，消灭对方1只拥有《阻挡者》效果的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREY5: CardDef = CardDef {
        number: "T-GREY5",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static NON_GREY5: CardDef = CardDef {
        number: "T-NG5",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static BLOCKER_FOE: CardDef = CardDef {
        number: "T-BLKFOE",
        name: "Blockerfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static PLAIN_FOE: CardDef = CardDef {
        number: "T-PFOE",
        name: "Plainfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A vanilla Lv.7 top so BT5-016 can sit UNDER it as a digivolution card (which is where its
    // inherited `[When Attacking]` box lives); high DP so the security battle is a clean win.
    static TOP7: CardDef = CardDef {
        number: "T-TOP7",
        name: "Toppermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolving_deletes_a_blocker_when_greymon_under() {
        let reg = Registry::new(vec![&CARD, &GREY5, &BLOCKER_FOE, &PLAIN_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-GREY5"])); // a [Greymon] family Lv.5
        g.players[0].hand = vec!["BT5-016".into()];
        g.players[0].deck = vec!["T-GREY5".into()];
        g.players[1].battle.push(inst(10, &["T-BLKFOE"])); // has ＜Blocker＞ → eligible
        g.players[1].battle.push(inst(11, &["T-PFOE"])); // no ＜Blocker＞ → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "Blocker only"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "blocker deleted"
        );
    }

    #[test]
    fn no_blocker_delete_without_greymon_under() {
        let reg = Registry::new(vec![&CARD, &NON_GREY5, &BLOCKER_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-NG5"])); // non-Greymon Lv.5
        g.players[0].hand = vec!["BT5-016".into()];
        g.players[0].deck = vec!["T-NG5".into()];
        g.players[1].battle.push(inst(10, &["T-BLKFOE"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no Greymon under → no delete"
        );
    }

    #[test]
    fn inherited_attacking_deletes_le3000() {
        let reg = Registry::new(vec![&CARD, &TOP7, &GREY5, &PLAIN_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // BT5-016 sits UNDER the top (T-TOP7) as a digivolution card — that is where its inherited
        // `[When Attacking]` box is live. T-TOP7 is the attacker; the inherited box fires for it.
        let mut a = inst(1, &["BT5-016", "T-TOP7"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[1].battle.push(inst(10, &["T-PFOE"])); // 3000 → eligible (no Blocker, so no block step)
        g.players[1].battle.push(inst(11, &["T-GREY5"])); // 8000 → out of range (no Blocker)
        g.players[1].security = vec!["T-PFOE".into()]; // one vanilla card → clean security battle, no decision
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "only ≤3000 DP eligible");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])), // decline any pick (correct type)
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "3000 foe deleted on attack"
        );
    }
}
