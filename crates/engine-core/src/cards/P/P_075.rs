//! P-075 Okuwamon（オオクワモン） — green Digimon, Lv.5, DP 7000, play cost 7.
//! Ultimate / Virus / 昆虫型.
//! Digivolve: green Lv.4, cost 3.
//! Effect: [Your Turn] When this Digimon would digivolve into a card with [Insectoid] in its traits, all of your opponent's Digimon gain "[All Turns] When this Digimon becomes suspended, lose 1 memory." until the end of your opponent's turn.
//! 【自分のターン】このデジモンが特徴に「昆虫型」を持つカードに進化するとき、次の相手のターン終了まで、相手のデジモン全てに「【お互いのターン】このデジモンがレストしたとき、メモリー-1。」の効果を与える。
//! Inherited: [Your Turn] While this Digimon has [Insectoid] in its traits, it gains ＜Piercing＞. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)
//! 【自分のターン】このデジモンが特徴に「昆虫型」を持つ間、このデジモンは≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。
//! Security: none

use crate::cards::prelude::*;

fn grant_on_evolution(ctx: &Ctx) -> RunResult {
    let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.as_ref() != Some(iid)
        || !ctx
            .registry
            .get(into)
            .is_some_and(|d| crate::card_query::catalog::p_075::INSECTOID.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    let targets = ctx.all_digimons(Filter::opponent_digimon());
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets,
        source: "P-075".into(),
        effect_idx: 1,
        expires: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}
fn granted_loss(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.as_ref() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| &member.iid == me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "P-075",
    name: "オオクワモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Ultimate,
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[TypeTrait::INSECTOID],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon would digivolve into a card with [Insectoid] in its traits, all of your opponent's Digimon gain \"[All Turns] When this Digimon becomes suspended, lose 1 memory.\" until the end of your opponent's turn.",
                "【自分のターン】このデジモンが特徴に「昆虫型」を持つカードに進化するとき、次の相手のターン終了まで、相手のデジモン全てに「【お互いのターン】このデジモンがレストしたとき、メモリー-1。」の効果を与える。",
                "【我方回合】此數碼寶貝進化成擁有「昆蟲型」特徵的卡片時，在下一個對方回合結束前，造成對方全數數碼寶貝「【雙方回合】此數碼寶貝休息時，記憶體-1」的效果。",
                "【我方的回合】当此数码宝贝将要进化成拥有“昆虫型”特征的卡牌时，直到下个对方的回合结束为止，给与对方的所有数码宝贝“【双方的回合】当此数码宝贝转换为休息状态时，内存值-1。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon becomes suspended, lose 1 memory.",
                "【お互いのターン】このデジモンがレストしたとき、メモリー-1。",
                "【雙方回合】此數碼寶貝休息時，記憶體-1",
                "【双方的回合】当此数码宝贝转换为休息状态时，内存值-1。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] While this Digimon has [Insectoid] in its traits, it gains ＜Piercing＞. (When this Digimon attacks and deletes an opponent's Digimon and survives the battle, it performs any security checks it normally would.)",
                "【自分のターン】このデジモンが特徴に「昆虫型」を持つ間、このデジモンは≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。",
                "【我方回合】此數碼寶貝擁有「昆蟲型」特徵時，此數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段只消滅對方數碼寶貝時，此數碼寶貝將進行確認安全區）。",
                "【我方的回合】此数码宝贝拥有“昆虫型”特征的期间，此数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中仅有对方的数码宝贝被消灭时，此数码宝贝将判定安防卡牌）效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_on_evolution(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_loss(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |ctx| {
                ctx.self_iid.as_ref().is_some_and(|iid| {
                    ctx.game.live_top(ctx.registry, iid).is_some_and(|d| {
                        crate::card_query::catalog::p_075::PIERCING_INSECTOID.matches(&d)
                    })
                })
            },
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_p_079::{act, board, finish, idle_restore, inst, registry};
    #[test]
    fn two_sources_grant_loss_to_all_recipients_and_expire_after_opponent_turn() {
        let r = registry();
        let mut g = board();
        g.players[0]
            .battle
            .extend([inst(1, &[CARD.number]), inst(2, &[CARD.number])]);
        g.players[0].hand = vec!["P-025".into(), "P-025".into()];
        g.players[1]
            .battle
            .extend([inst(10, &["ST1-05"]), inst(11, &["ST1-05"])]);
        let mut e = Engine::new(g, &r);
        for target in [1, 2] {
            let result = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target,
                },
            );
            finish(&mut e, &r, result);
        }
        assert_eq!(e.committed().memory, 4);
        idle_restore(&e, &r);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(e.committed().memory, -1);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 11,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(e.committed().turn, 0);
        assert_eq!(e.committed().memory, 1);
        idle_restore(&e, &r);
        let result = act(&mut e, &r, Action::Pass);
        finish(&mut e, &r, result);
        let result = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, result);
        assert_eq!(e.committed().memory, -3);
        idle_restore(&e, &r);
    }
    #[test]
    fn another_digimon_evolving_or_non_insectoid_target_does_not_grant() {
        let r = registry();
        for other in [false, true] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number]));
            if other {
                g.players[0].battle.push(inst(2, &["ST4-09"]));
            }
            g.players[0].hand = vec![if other {
                "P-025".into()
            } else {
                "BT1-080".into()
            }];
            g.players[1].battle.push(inst(10, &["ST1-05"]));
            let mut e = Engine::new(g, &r);
            let result = act(
                &mut e,
                &r,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: if other { 2 } else { 1 },
                },
            );
            finish(&mut e, &r, result);
            let result = act(&mut e, &r, Action::Pass);
            finish(&mut e, &r, result);
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 10,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, result);
            assert_eq!(e.committed().memory, -3);
            idle_restore(&e, &r);
        }
    }
    #[test]
    fn inherited_piercing_requires_insectoid_host_and_your_turn() {
        let r = registry();
        for (top, pierce) in [("P-025", true), ("BT1-080", false)] {
            let mut g = board();
            g.players[0].battle.push(inst(1, &[CARD.number, top]));
            let mut enemy = inst(10, &["ST1-05"]);
            enemy.suspended = true;
            g.players[1].battle.push(enemy);
            let mut e = Engine::new(g, &r);
            assert_eq!(
                crate::has_keyword(e.committed(), &r, 1, Property::Piercing),
                pierce
            );
            let mut other = e.committed().clone();
            other.turn = 1;
            assert!(!crate::has_keyword(&other, &r, 1, Property::Piercing));
            let result = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(10),
                },
            );
            finish(&mut e, &r, result);
            assert!(e.committed().players[1].battle.is_empty());
            assert_eq!(
                e.committed().players[1].security.len(),
                if pierce { 4 } else { 5 }
            );
            idle_restore(&e, &r);
        }
    }
}
