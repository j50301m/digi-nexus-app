//! BT6-096 Forbidden Trident（フォービドゥントライデント） — Blue Option, play cost 1.
//! Effect: [Main] 1 of your Digimon gets +2000 DP and "[When Attacking] Return 1 of your opponent's
//!         level 3 Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon"
//!         for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! References: §13, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_096::GRANT_PICK;
use crate::decision::prompt::catalog::bt6_096::RETURN_PICK;

fn main_grant(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &GRANT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::ModifyDp {
            iid: target.clone(),
            delta: 2000,
            duration: Duration::ThisTurn,
        },
        Op::GrantEffect {
            targets: vec![target],
            source: "BT6-096".to_string(),
            effect_idx: 1, // the granted [When Attacking] body below
            expires: Duration::ThisTurn,
        },
    ]))
}

// Granted [When Attacking] body: return 1 of the opponent's Lv.3 Digimon to its owner's hand
// (§4-7-8 also trashes that Digimon's digivolution cards). The controller is the holder's owner.
fn granted_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-096",
    name: "フォービドゥントライデント",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon gets +2000 DP and \"[When Attacking] Return 1 of your opponent's level 3 Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon\" for the turn.",
                "【メイン】このターンの間、自分のデジモン1体のDPを+2000し、「【アタック時】Lv.3の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。」の効果を得る。",
                "【主要】此回合內，我方1隻數碼寶貝的DP值+2000，並獲得「【攻擊時】將對方1隻Lv.3的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。」的效果。",
                "【主要】本回合中，我方1只数码宝贝的DP+2000，并获得“【攻击时】将对方1只Lv.3的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Return 1 of your opponent's level 3 Digimon to its owner's hand. Trash all of the digivolution cards of that Digimon",
                "【アタック時】Lv.3の相手のデジモン1体を手札に戻す。そのデジモンの持つ進化元は破棄する。",
                "【攻擊時】將對方1隻Lv.3的數碼寶貝放回手牌。廢除該數碼寶貝所持有的進化元。",
                "【攻击时】将对方1只Lv.3的数码宝贝放回到其手牌中。丢弃该数码宝贝的所有进化源",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant(ctx),
        }),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_when_attacking(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_LV3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Main]: +2000 DP + grant the [When Attacking] body to your Digimon.
    #[test]
    fn main_buffs_dp_and_grants_when_attacking() {
        let reg = Registry::new(vec![&CARD, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-MINE"], false));
        g.players[0].hand = vec!["BT6-096".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 1), 4000 + 2000, "+2000 DP");
        let mine = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            mine.installed()
                .iter()
                .any(|i| i.source == "BT6-096" && i.effect_idx == 1),
            "granted [When Attacking] installed"
        );
    }

    // The granted [When Attacking]: when the buffed Digimon attacks, return an opp Lv.3 to hand
    // (its under-card trashed §4-7-8).
    #[test]
    fn attacking_returns_opp_lv3_to_hand() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP_LV3, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // Your attacker carries the granted body.
        let mut mine = stack_of(1, &["T-MINE"], false);
        mine.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT6-096".to_string(),
            effect_idx: 1,
            expires: crate::DurationData::ThisTurn,
        });
        g.players[0].battle.push(mine);
        g.players[1]
            .battle
            .push(stack_of(20, &["T-UND", "T-OPP3"], false)); // a Lv.3 over a Lv.2 under-card
        g.players[1].security = vec!["T-OPP3".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the Lv.3 left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OPP3"),
            "returned to hand"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UND"),
            "its under-card trashed"
        );
    }

    // [Security]: add this card to its owner's hand (not trashed).
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &OPP_LV3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(stack_of(1, &["T-OPP3"], false));
        g.players[0].security = vec!["BT6-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT6-096"),
            "returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT6-096"),
            "not trashed"
        );
    }
}
