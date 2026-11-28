//! BT3-058 BanchoStingmon（バンチョースティングモン） — Green Digimon, Lv.6, DP 9000, play cost 12, Mega, [Insectoid][Boss],
//! Free.
//! Digivolve: Green Lv.5: Cost 3.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives
//!         the battle, it performs any security checks it normally would.)
//!         [When Attacking] If you attack an opponent's Digimon that has 12000 DP or more, this
//!         Digimon gets +7000 DP and ＜Security Attack +2＞ (This Digimon checks 2 additional
//!         security cards) for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-7.

use crate::cards::prelude::*;

fn attack_trigger(ctx: &Ctx) -> bool {
    let Event::Attacking {
        target: AttackTarget::Digimon(t),
        ..
    } = &ctx.event
    else {
        return false;
    };
    ctx.dp(t) >= 12000
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: me.clone(),
            delta: 7000,
            duration: Duration::ThisTurn,
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::SecurityAttack(2),
            duration: Duration::ThisTurn,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-058",
    name: "バンチョースティングモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(6),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::BOSS],
    properties: &[Property::Piercing],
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
            "[When Attacking] If you attack an opponent's Digimon that has 12000 DP or more, this Digimon gets +7000 DP and ＜Security Attack +2＞ (This Digimon checks 2 additional security cards) for the turn.",
            "【アタック時】DP12000以上の相手のデジモンにアタックしたとき、このターンの間、このデジモンのDPを+7000し、≪セキュリティアタック+2≫（このデジモンがチェックするセキュリティの枚数+2）を得る。",
            "【攻擊時】攻擊對方DP值12000以上的數碼寶貝時，在這個回合，此數碼寶貝的DP值+7000，並獲得《安全區攻擊+2》（此數碼寶貝進行確認安全區的張數+2）。",
            "【攻击时】当攻击对方DP12000或更高的数码宝贝时，本回合中，此数码宝贝的DP+7000，并获得《安防攻击+2》（此数码宝贝判定安防卡牌的张数+2）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(attack_trigger)),
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A big opponent (≥12000 DP) and a small one (<12000) to gate the bonus.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn buffs_self_when_attacking_a_12000_digimon() {
        let reg = Registry::new(vec![&CARD, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-058"], false));
        g.players[1].battle.push(inst(10, &["T-BIG"], true)); // suspended ⇒ legal target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // BanchoStingmon (9000 DP) won the battle against the 12000 BIG thanks to +7000.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "BanchoStingmon survived with the +7000 buff"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the 12000 target was deleted by the buffed 16000 attacker"
        );
    }

    #[test]
    fn no_buff_against_a_small_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-058"], false));
        g.players[1].battle.push(inst(10, &["T-SML"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // No buff fired (target < 12000), so the attacker's effective DP stays its base 9000.
        assert_eq!(crate::effective_dp(c, &reg, 1), 9000);
    }

    #[test]
    fn has_piercing() {
        assert_eq!(CARD.properties, &[Property::Piercing]);
    }
}
