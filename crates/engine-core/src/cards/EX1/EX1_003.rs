//! EX1-003 Birdramon（バードラモン） — digimon / red / Lv.4 / DP 5000 / play 5 / Champion / Vaccine / [Giant Bird].
//! Digivolve: colors red; cost 2; level 3.
//! Effect: (none)
//! Inherited: 【アタック時】プレイヤーにアタックしたとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_003::DELETE_PICK;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing); // only when attacking a player
    };
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX1-003",
    name: "バードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::GIANT_BIRD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] When this Digimon attacks a player, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【アタック時】プレイヤーにアタックしたとき、DP3000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】攻擊玩家時，消滅對方1隻DP值3000以下的數碼寶貝。",
            "【攻击时】当攻击玩家时，消灭对方1只DP不高于3000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // exactly at the "3000 DP or less" boundary
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BEEFY: CardDef = CardDef {
        number: "T-BEEF",
        name: "Beefymon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000), // above the cap — never targetable
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn deletes_a_small_opponent_when_attacking_player() {
        let reg = Registry::new(vec![&CARD, &HOST, &WEAK, &BEEFY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["EX1-003", "T-HOST"])];
        g.players[1].battle = vec![inst(10, &["T-WEAK"]), inst(11, &["T-BEEF"])];
        g.players[1].security = vec!["T-WEAK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3000 DP opponent Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6000 DP Digimon was never a legal target"
        );
    }

    #[test]
    fn no_delete_when_attacking_a_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &WEAK, &BEEFY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle = vec![inst(1, &["EX1-003", "T-HOST"])];
        // Attack a suspended 6000 DP Digimon; a small BYSTANDER (iid 12, 3000 DP) would be deleted
        // only if the [When Attacking] gate WRONGLY fired on a Digimon-target attack.
        g.players[1].battle = vec![
            {
                let mut i = inst(11, &["T-BEEF"]);
                i.suspended = true;
                i
            },
            inst(12, &["T-WEAK"]), // bystander — a legal delete target if the gate misfired
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(11),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "attacking a Digimon does NOT fire the delete — the 3000 DP bystander survives"
        );
    }
}
