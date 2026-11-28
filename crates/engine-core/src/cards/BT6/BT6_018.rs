//! BT6-018 Agumon - Bond of Bravery（アグモン-勇気の絆-） — digimon / red / Lv.7 / DP 14000 / play 14 / Mega / Unknown / [Unknown].
//! Digivolve: colors red; cost 3; level 6.
//! Effect: 【アタック時】自分のテイマーがいるとき、DP13000以下の相手のデジモン1体を消滅させる。【自分のターン】［ターンに1回］相手のデジモンが消滅したとき、相手のセキュリティを上から1枚破棄する。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_018::DELETE_PROMPT;

fn when_attacking_delete(ctx: &Ctx) -> RunResult {
    // "If you have a Tamer in play".
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| d.is_tamer()) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(13000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

fn on_opponent_deleted_trash_security(ctx: &Ctx) -> RunResult {
    if !opponent_digimon_deleted_on_your_turn(ctx) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-018",
    name: "アグモン-勇気の絆-",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::Red],
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(6),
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
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have a Tamer in play, delete 1 of your opponent's Digimon with 13000 DP or less.",
                "【アタック時】自分のテイマーがいるとき、DP13000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】場上存在我方馴獸師時，消滅對方1隻DP值13000以下的數碼寶貝。",
                "【攻击时】当我方的场上存在驯兽师时，消灭对方1只DP不高于13000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an opponent's Digimon is deleted, trash the top card of their security stack.",
                "【自分のターン】［ターンに1回］相手のデジモンが消滅したとき、相手のセキュリティを上から1枚破棄する。",
                "【我方回合】［每回合1次］對方的數碼寶貝消滅時，從對方安全區最上面廢除1張卡片。",
                "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_delete(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_deleted_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // ≤ 13000 ⇒ deletable
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn delete_then_trash_security_both_fire() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BIG, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker = Bond of Bravery; a Tamer in play; the opponent has a ≤13000 Digimon + security.
        g.players[0].battle.push(stack_of(1, &["BT6-018"], false));
        g.players[0].battle.push(stack_of(2, &["T-TMR"], false));
        g.players[1].battle.push(stack_of(10, &["T-BIG"], true)); // suspended ≤13000 target
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        // Attack the suspended Digimon (legal); the [When Attacking] raises a labeled ChooseDigimon
        // over the ≤13000 targets (a single candidate still PROMPTS —). Picking it deletes
        // iid 10, which then triggers the [Your Turn] box to trash the opponent's top security.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("a decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤13000 target deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "1 opponent security card trashed"
        );
    }

    #[test]
    fn no_delete_without_a_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BIG, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-018"], false)); // no Tamer
        g.players[1].battle.push(stack_of(10, &["T-BIG"], false)); // not attacked, survives
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].security.push("T-SEC".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        // No Tamer ⇒ the [When Attacking] delete never fired, so the ≤13000 Digimon survives, and
        // (no opponent-Digimon deletion) the security-trash box never fired either. The player
        // attack itself checks 1 security (Bond has no printed ＜Sec A.+1＞), so 3 → 2.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no effect delete without a Tamer"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "only the attack's 1 security check"
        );
    }
}
