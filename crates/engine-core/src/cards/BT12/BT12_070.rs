//! BT12-070 WarGreymon（ウォーグレイモン） — Digimon / Black,Red / Lv.6 / DP 12000 / play 12
//! digivolve: Black Lv.5: cost 4 · [Special Digivolution Condition] [Digivolve] 3 from Lv.5 w/[MetalGreymon] in name
//! Form: Mega · Attribute: Vaccine · Traits: [Dragonkin]
//! [Effect] ＜Raid＞ (When this Digimon attacks, you may switch the target of attack to 1 of your
//!          opponent's unsuspended Digimon with the highest DP.)
//!          [When Digivolving] Until the end of your opponent's turn, this Digimon gets +3000 DP and
//!          gains ＜Reboot＞.
//!          [All Turns][Once Per Turn] When an attack target is switched, unsuspend this Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2209 a ＜Blocker＞ block counts as a target switch; Q2210 the [All Turns] box fires even when
//!      the switched attack was made by another of your Digimon or an opponent's Digimon (any switch).
//!
//! - ＜Raid＞: printed icon.
//!
//! - special digivolve "[Digivolve] 3 from Lv.5 w/[MetalGreymon] in name": name-CONTAINS line, cost 3.

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: me.clone(),
            delta: 3000,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Reboot,
            duration: dur,
        },
    ]))
}

fn on_target_switched(ctx: &Ctx) -> RunResult {
    // Q2210: fires on ANY attack-target switch (not self-gated); [Once Per Turn] limits it.
    let Event::TargetSwitched { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    match ctx.self_iid.clone() {
        Some(me) => Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT12-070",
    name: "ウォーグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.5 w/[MetalGreymon] in name.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            name: Some("メタルグレイモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
    properties: &[Property::Raid],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an attack target is switched, unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］攻擊對象變更時，此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，将此数码宝贝转换为活跃状态。",
            ),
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
                "[When Digivolving] Until the end of your opponent's turn, this Digimon gets +3000 DP and gains ＜Reboot＞.",
                "【進化時】次の相手のターン終了まで、このデジモンをDP+3000し、≪再起動≫を得る。",
                "【進化時】在下一個對方回合結束前，此數碼寶貝的DP值+3000，並獲得《再起動》。",
                "【进化时】直到下个对方的回合结束为止，此数码宝贝的DP+3000，并获得《重启》效果。",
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
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METAL5: CardDef = CardDef {
        number: "T-MG5",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FRIEND_ATK: CardDef = CardDef {
        number: "T-FA",
        name: "FriendAtk",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: +3000 DP and ＜Reboot＞ until opponent's turn end.
    #[test]
    fn when_digivolving_buffs_and_reboot() {
        let reg = Registry::new(vec![&CARD, &METAL5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-MG5"], false));
        g.players[0].hand = vec!["BT12-070".into()];
        g.players[0].deck = vec!["T-MG5".into()];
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
                // T-MG5 matches both digivolve lines (Black Lv.5 cost 4 / Lv.5 w/[MetalGreymon] cost
                // 3) → the engine asks which cost line; pick line 0.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 12000 + 3000, "+3000 DP");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Reboot),
            "gained ＜Reboot＞"
        );
    }

    // [All Turns][OPT]: when a friendly attacker's target is switched (a block), unsuspend self.
    #[test]
    fn target_switch_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &FRIEND_ATK, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT12-070"], true)); // SUSPENDED so unsuspend is visible
        g.players[0].battle.push(inst(2, &["T-FA"], false)); // attacker to be blocked
        g.players[1].battle.push(inst(10, &["T-BLK"], false));
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut r = e.answer_choice(Answer::Iids(vec![10])); // block → switch
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "WarGreymon unsuspended on the target switch"
        );
    }
}
