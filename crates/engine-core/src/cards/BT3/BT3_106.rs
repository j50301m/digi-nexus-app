//! BT3-106 Beast Cyclone（獣狼大回転） — Black Option, play cost 3.
//! Effect: [Main] All of your Digimon with ＜Blocker＞ or ＜Reboot＞ gain ＜Security Attack +1＞
//!         (This Digimon checks 1 additional security card) for the turn.
//! Inherited: (none)
//! Security: [Security] Add this card to your hand.
//!
use crate::cards::prelude::*;

fn beast_cyclone(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: Some(AuraRecipient::AnyKeyword(vec![Kw::Blocker, Kw::Reboot])),
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::SecurityAttack(1)),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-106",
    name: "獣狼大回転",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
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
                "[Security] Add this card to your hand.",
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
                "[Main] All of your Digimon with ＜Blocker＞ or ＜Reboot＞ gain ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
                "【メイン】このターンの間、≪ブロッカー≫か≪再起動≫を持つ自分のデジモン全ては≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
                "【主要】此回合內，我方持有《格擋》或《再起動》的數碼寶貝全體獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
                "【主要】本回合中，我方所有拥有《阻挡者》或《重启》效果的数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| beast_cyclone(ctx),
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

    // Black source + has ＜Blocker＞ — qualifies (also satisfies the §4-22 colour requirement).
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    // Has ＜Reboot＞ — qualifies.
    static REBOOTER: CardDef = CardDef {
        number: "T-RBT",
        name: "Rbtmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Reboot],
        ..CardDef::EMPTY
    };
    // Neither keyword — does NOT qualify.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plnmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: only the ＜Blocker＞ and ＜Reboot＞ Digimon gain ＜Security Attack +1＞; the plain one doesn't.
    #[test]
    fn grants_security_attack_to_blocker_and_reboot_only() {
        let reg = Registry::new(vec![&CARD, &BLOCKER, &REBOOTER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BLK"]));
        g.players[0].battle.push(inst(2, &["T-RBT"]));
        g.players[0].battle.push(inst(3, &["T-PLN"]));
        g.players[0].hand = vec!["BT3-106".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
            "the ＜Blocker＞ gained ＜Security Attack +1＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)),
            "the ＜Reboot＞ gained ＜Security Attack +1＞"
        );
        assert!(
            !c.players[0].battle[2]
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(1))),
            "the plain Digimon did NOT gain ＜Security Attack +1＞"
        );
    }

    // [Security] adds this card to its owner's hand.
    #[test]
    fn security_adds_to_hand() {
        let reg = Registry::new(vec![&CARD, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-BLK"]));
        g.players[1].security = vec!["BT3-106".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(c.players[1].hand.iter().any(|x| x == "BT3-106"));
    }
}
