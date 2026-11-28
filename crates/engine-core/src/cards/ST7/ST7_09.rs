//! ST7-09 Gallantmon（デュークモン） — digimon / red / Lv.6 / DP 11000 / play 11 / Mega / Virus / [Holy Warrior]·[Royal Knight].
//! Digivolve: colors red; cost 3; level 5.
//! Effect: ≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）【アタック時】DP4000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、このターンの間、このデジモンのDPを+3000する。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st7_09::DELETE_4000;

fn gallantmon_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let target = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_4000,
    )?;
    delete_or_else(ctx, target, move |_ctx| {
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 3000,
            duration: Duration::ThisTurn,
        }]))
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST7-09",
    name: "デュークモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Red],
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
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[EffectText {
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
            "[When Attacking] Delete 1 of your opponent's Digimon with 4000 DP or less. If no Digimon was deleted by this effect, this Digimon gets +3000 DP for the turn.",
            "【アタック時】DP4000以下の相手のデジモン1体を消滅させる。この効果で相手のデジモンが消滅しなかったとき、このターンの間、このデジモンのDPを+3000する。",
            "【攻擊時】消滅對方1隻DP值4000以下的數碼寶貝。以此效果沒有消滅對方的數碼寶貝時，在這個回合，此數碼寶貝的DP值+3000。",
            "【攻击时】消灭对方1只DP不高于4000的数码宝贝。当通过此效果没有消灭对方的数码宝贝时，本回合中，此数码宝贝的DP+3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| gallantmon_attack(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn has_dp_buff(inst: &Instance, delta: i32) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::Dp(d) if d == delta))
    }

    #[test]
    fn deletes_a_4000_or_less_and_does_not_buff() {
        let reg = Registry::new(vec![&CARD, &WEAK, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-09"]));
        g.players[1].battle.push(stack_of(10, &["T-WK"])); // 4000 ⇒ eligible (forced)
        g.players[1].security = vec!["T-OPT".into()]; // clean player attack
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Sole ≤4000 opponent (iid 10) is the forced [When Attacking] delete target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // deleted
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(!has_dp_buff(atk, 3000)); // something WAS deleted ⇒ no +3000
    }

    #[test]
    fn buffs_plus_3000_when_no_eligible_target() {
        let reg = Registry::new(vec![&CARD, &BIG, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-09"]));
        g.players[1].battle.push(stack_of(10, &["T-BG"])); // 5000 ⇒ NOT eligible
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10)); // 5000 survives
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(has_dp_buff(atk, 3000)); // nothing deleted ⇒ +3000
    }

    // (Q1814's family): the only ≤4000 target can't be deleted by effects — the pick
    // is still mandatory, the deletion is prevented, and "no Digimon was deleted by this effect"
    // is read from the applied report ⇒ +3000.
    #[test]
    fn buffs_plus_3000_when_the_only_target_is_deletion_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &IMMUNE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["ST7-09"]));
        g.players[1].battle.push(stack_of(10, &["T-IMM"])); // 4000 ⇒ eligible, but immune
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the delete pick is mandatory even though the target is immune"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(
            has_dp_buff(atk, 3000),
            "the target was chosen but not deleted ⇒ +3000"
        );
    }
}
