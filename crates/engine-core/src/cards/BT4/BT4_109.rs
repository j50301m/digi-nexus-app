//! BT4-109 Final Zubagon Punch（ファイナルズバゴーンパンチ） — Black Option, play cost 2.
//! Effect: [Main] 1 of your Digimon gets +3000 DP until the end of your opponent's next turn. Then,
//!         if that Digimon has 16000 DP or more, that Digimon gains ＜Blocker＞, ＜Reboot＞, and
//!         ＜Security Attack +1＞ until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! References: Q1274, Q1275, Q1276, §2-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_109::BUFF_PICK;

pub static CARD: CardDef = CardDef {
    number: "BT4-109",
    name: "ファイナルズバゴーンパンチ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(2),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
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
                "[Main] 1 of your Digimon gets +3000 DP until the end of your opponent's next turn. Then, if that Digimon has 16000 DP or more, that Digimon gains ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead), ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase), and ＜Security Attack +1＞ (This Digimon checks 1 additional security card) until the end of your opponent's next turn.",
                "【メイン】次の相手のターン終了時まで、自分のデジモン1体のDPを+3000する。その後、そのデジモンがDP16000以上のとき、次の相手のターン終了時まで、≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）と≪再起動≫（相手のアクティブフェイズに、このデジモンをアクティブにする）と≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【主要】在下一個對方回合結束前，我方1隻數碼寶貝的DP值+3000。之後，該數碼寶貝的DP值在16000以上時，在下一個對方回合結束前，獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）和《再起動》（在對方的活動階段，此數碼寶貝置為活動狀態）和《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【主要】直到下个对方的回合结束时为止，我方1只数码宝贝的DP+3000。此后，当该数码宝贝的DP为16000或更高时，直到下个对方的回合结束时为止，获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）和《重启》（在对方的激活阶段中，将此数码宝贝转换为活跃状态）和《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let Some(target) =
                    ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                let dur = Duration::UntilEndOfOpponentsNextTurn;
                Ok(Outcome::then_sequence(
                    vec![Op::ModifyDp {
                        iid: target.clone(),
                        delta: 3000,
                        duration: dur.clone(),
                    }],
                    move |ctx, _| {
                        if ctx.dp(&target) < 16000 {
                            return Ok(Outcome::Nothing);
                        }
                        Ok(Outcome::Sequence(
                            [Kw::Blocker, Kw::Reboot, Kw::SecurityAttack(1)]
                                .into_iter()
                                .map(|keyword| Op::GrantKeyword {
                                    targets: vec![target.clone()],
                                    keyword,
                                    duration: dur.clone(),
                                })
                                .collect(),
                        ))
                    },
                ))
            },
        }),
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

    static BSRC: CardDef = CardDef {
        number: "T-BSRC",
        name: "Black Source",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000), // +3000 = 16000 → reaches the gate
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000), // +3000 = 15000 → does NOT reach the gate
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // Reaches 16000 (13000 + 3000) → gains ＜Blocker＞ / ＜Reboot＞ / ＜Security Attack +1＞.
    #[test]
    fn grants_keywords_when_reaching_16000() {
        let reg = Registry::new(vec![&CARD, &BSRC, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-109".into()];
        g.players[0].battle.push(inst(1, "T-BSRC")); // black source
        g.players[0].battle.push(inst(2, "T-BIG"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 2), 16000);
        assert!(crate::has_keyword(c, &reg, 2, Property::Blocker));
        assert!(crate::has_keyword(c, &reg, 2, Property::Reboot));
        assert!(crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)));
    }

    // effect[1] [Security]: adds this card to its owner's hand off a security check.
    #[test]
    fn security_returns_this_card_to_hand() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-ATK"));
        g.players[0].security = vec!["BT4-109".into()];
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
            c.players[0].hand.iter().any(|x| x == "BT4-109"),
            "the card was added to its owner's hand"
        );
        assert!(!c.players[0].security.iter().any(|x| x == "BT4-109"));
    }

    // Stays at 15000 (12000 + 3000) → gets the DP but NOT the keywords.
    #[test]
    fn no_keywords_below_16000() {
        let reg = Registry::new(vec![&CARD, &BSRC, &MID]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-109".into()];
        g.players[0].battle.push(inst(1, "T-BSRC"));
        g.players[0].battle.push(inst(2, "T-MID"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 2), 15000);
        assert!(!crate::has_keyword(c, &reg, 2, Property::Blocker));
        assert!(!crate::has_keyword(c, &reg, 2, Property::Reboot));
    }
    #[test]
    fn dp_floor_does_not_count_as_an_extra_three_thousand() {
        static FLOOR: CardDef = CardDef {
            number: "T-FLOOR",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::MinDp(13000)]),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FLOOR]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.players[0].battle.push(inst(1, "T-FLOOR"));
        g.players[0].hand = vec!["BT4-109".into()];
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 1), 13000);
        for keyword in [
            Property::Blocker,
            Property::Reboot,
            Property::SecurityAttack(1),
        ] {
            assert!(!crate::has_keyword(e.committed(), &reg, 1, keyword));
        }
    }
}
