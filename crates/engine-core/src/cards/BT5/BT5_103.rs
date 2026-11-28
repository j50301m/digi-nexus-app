//! BT5-103 A Blazing Storm of Metal!（熱く激しきメタルの嵐！！） — Black Option, play cost 1.
//! Effect: [Main] Until the end of your opponent's next turn, all of your Digimon with ＜Reboot＞ get
//!           +1000 DP and ＜Blocker＞.
//! Inherited: (none)
//! Security: [Security] Your opponent's Digimon can't attack players for the turn. Then, add this
//!           card to your hand.

use crate::cards::prelude::*;

fn main_aura(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 1000,
        keyword: Some(Kw::Blocker),
        requires_keyword: Some(Kw::Reboot),
        attack_unsuspended_scope: None,
        restriction: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: Duration::UntilEndOfOpponentsNextTurn,
        immunity: None,
    }]))
}

fn security_body(ctx: &Ctx) -> RunResult {
    // 「相手のデジモン全ては」 for the turn: a continuous whole-side processing, so a Digimon that
    // enters afterwards is covered too (§15-11-2-2, Q1142 on the same wording).
    Ok(Outcome::Sequence(vec![
        Op::AddTimedDigimonAura {
            max_level: None,
            suspended: None,
            controller: ctx.controller,
            dp: 0,
            restriction: Some(Restriction::AttackPlayers),
            max_digivolution_cards: None,
            side: AuraSide::Opponent,
            duration: Duration::ThisTurn,
        },
        Op::ReturnThisSecurityCard,
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-103",
    name: "熱く激しきメタルの嵐！！",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(1),
    effect_texts: &[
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
                "[Main] Until the end of your opponent's next turn, all of your Digimon with ＜Reboot＞ get +1000 DP and ＜Blocker＞. (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead.)",
                "【メイン】次の相手のターン終了時まで、≪再起動≫を持つ自分のデジモン全てのDPを+1000し、≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）を得る。",
                "【主要】在下一個對方回合結束前，我方持有《再起動》的數碼寶貝全體DP值+1000，並獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）。",
                "【主要】直到下个对方的回合结束时为止，我方所有拥有《重启》效果的数码宝贝DP+1000，并获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Your opponent's Digimon can't attack players for the turn. Then, add this card to your hand.",
                "【セキュリティ】このターンの間、相手のデジモン全てはプレイヤーにアタックできない。その後、このカードを手札に加える。",
                "【安全區】此回合內，對方全體數碼寶貝無法攻擊玩家。之後，將這張卡片加入手牌。",
                "【安防】本回合中，对方所有的数码宝贝无法攻击玩家。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_aura(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_body(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static REBOOT: CardDef = CardDef {
        number: "T-RBT",
        name: "リブートモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Reboot],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box1 (M8): the ＜Reboot＞ holder gains +1000 DP and ＜Blocker＞; a non-＜Reboot＞ gets neither.
    #[test]
    fn main_gated_aura_lands_on_reboot_only() {
        let reg = Registry::new(vec![&CARD, &REBOOT, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.players[0].battle.push(on_field(2, "T-RBT")); // ＜Reboot＞ → gated aura lands
        g.players[0].battle.push(on_field(3, "T-PL")); // no ＜Reboot＞ → excluded
        g.players[0].hand = vec!["BT5-103".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            5000,
            "＜Reboot＞ holder +1000 DP"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "＜Reboot＞ holder gains ＜Blocker＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            4000,
            "non-＜Reboot＞ excluded (no DP)"
        );
        assert!(
            !crate::has_keyword(c, &reg, 3, Property::Blocker),
            "non-＜Reboot＞ no ＜Blocker＞"
        );
    }

    // box2 [Security]: opponent Digimon can't attack players this turn, then the card returns to hand.
    #[test]
    fn security_restricts_attack_players_and_returns() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacks; p1's security is this Option → on resolve, p0's Digimon can't attack players.
        let mut atk = on_field(1, "T-PL");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["BT5-103".into()];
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
            crate::restriction_active(c, &reg, 1, Restriction::AttackPlayers),
            "p0's Digimon can't attack players this turn"
        );
        // §15-11-2-2: a Digimon entering the battle area afterwards is covered too.
        let mut later = c.clone();
        later.players[0].battle.push(on_field(60, "T-PL"));
        assert!(
            crate::restriction_active(&later, &reg, 60, Restriction::AttackPlayers),
            "a Digimon entering later can't attack players either"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT5-103"),
            "the Option returned to hand"
        );
    }
}
