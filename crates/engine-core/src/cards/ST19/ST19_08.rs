//! ST19-08 ShoeShoemon（シューシューモン） — Yellow Digimon, Lv.4, DP 5000, play cost 6, Champion, [Puppet][LIBERATOR],
//! Virus.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less
//!         from your hand or trash without paying the cost.
//!         ＜Overclock ([Puppet] Trait)＞ (At the end of your turn, by deleting 1 of your Tokens or
//!         other [Puppet] trait Digimon, this Digimon may attack a player without suspending.)
//! Inherited: [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! Security: (the [Security] line above)
//!
//! - effect[0] `[Security]`: shared `play_liberator_le4_security` (also ST18-08).
//! - properties: ＜Overclock ([Puppet])＞ (W1, §16-34) — the engine `Sim::overclock_step` handles the
//!   end-of-turn deletion-cost attack-a-player-without-suspending.
//! - inherited W4: a `SecuritySide::Opponents` `SecurityMod` — on YOUR turn the opponent's Security
//!   Digimon get -3000 DP.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST19-08",
    name: "シューシューモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Overclock {
        trait_: "パペット型",
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "security-box",
        registrations: &[0],
        section: EffectSection::Security,
        heading: Some(PromptText::new(
            "[Security]",
            "【セキュリティ】",
            "【安全區】",
            "【安防】",
        )),
        text: PromptText::new(
            "[Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less from your hand or trash without paying the cost.＜Overclock ([Puppet] Trait)＞ (At the end of your turn, by deleting 1 of your Tokens or other [Puppet] trait Digimon, this Digimon may attack a player without suspending.)",
            "【セキュリティ】自分の手札/トラッシュから、特徴に「リベレイター」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。≪オーバークロック《特徴「パペット型」》≫（自分のターン終了時、自分のトークンか特徴に「パペット型」を持つ他の自分のデジモン1体を消滅させることで、このデジモンでレストせずにプレイヤーにアタックする）",
            "【安全區】從我方手牌/廢卡區中，1張擁有「界放者」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
            "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“界放者”特征且登场费用不高于4的卡牌。\n≪超频《特征“玩偶型”》≫（当我方的回合结束时，可消灭我方的1张替代卡或我方另1只拥有“玩偶型”特征的数码宝贝，并不将此数码宝贝转换为休息状态而攻击玩家）",
        ),
    }],
    effects: &[Effect::new(
        When::Security,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Security,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                play_liberator_le4_security(
                    ctx,
                    &crate::card_query::catalog::st19_08::TRAIT_EXACT_1,
                )
            },
        },
    )],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PUP: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // W1 ＜Overclock＞: at the end of p0's turn, by deleting the [Puppet] Digimon, ShoeShoemon attacks
    // the player (a security check) WITHOUT suspending. p1 has 1 security → it is checked/trashed.
    #[test]
    fn overclock_attacks_player_without_suspending_at_end_of_turn() {
        let reg = Registry::new(vec![&CARD, &PUP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // Pass pushes memory to p1, ending p0's turn → the ＜Overclock＞ window
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST19-08"], false), inst(2, &["T-PUP"], false)];
        g.players[1].security = vec!["T-PUP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            // Opt into ＜Overclock＞, then pay it by deleting the [Puppet] Digimon (iid 2).
            &[Answer::Bool(true), Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Puppet] Digimon was deleted as the ＜Overclock＞ cost"
        );
        // §16-34 "without suspending": ShoeShoemon attacked the player but stayed unsuspended.
        let shoe = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ShoeShoemon present");
        assert!(
            !shoe.suspended,
            "＜Overclock＞ attacks a player WITHOUT suspending"
        );
        // The player attack ran a security check, trashing p1's 1 security card.
        assert!(
            c.players[1].security.is_empty(),
            "the player attack checked p1's security"
        );
    }

    /// A [LIBERATOR] card with a play cost of 4 or less — the `[Security]` box's target.
    static LIB4: CardDef = CardDef {
        number: "T-LIB4",
        name: "Liberatormon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    /// A [LIBERATOR] card too expensive to qualify (play cost 5).
    static LIB5: CardDef = CardDef {
        number: "T-LIB5",
        name: "Pricelibmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };

    // `[Security]`: p0's player attack checks p1's security, revealing ShoeShoemon; its
    // `[Security]` box plays the ≤4-cost [LIBERATOR] from p1's hand for free.
    #[test]
    fn security_plays_a_cheap_liberator_for_free() {
        let reg = Registry::new(vec![&CARD, &PUP, &LIB4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-PUP"], false)];
        g.players[1].security = vec!["ST19-08".into()];
        g.players[1].hand = vec!["T-LIB4".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-LIB4")),
            "the [LIBERATOR] was played to the defender's field"
        );
        assert!(c.players[1].hand.is_empty(), "it left the hand");
        // Free: memory did not move toward p1 to pay the cost 4.
        assert_eq!(c.memory, 3, "played without paying its cost");
    }

    // No candidate ⇒ the `[Security]` box asks nothing at all (a cost-5 [LIBERATOR] is out of
    // range), and `act_scripted` would fail on an unscripted pause if it did.
    #[test]
    fn security_offers_nothing_when_no_liberator_is_cheap_enough() {
        let reg = Registry::new(vec![&CARD, &PUP, &LIB5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-PUP"], false)];
        g.players[1].security = vec!["ST19-08".into()];
        g.players[1].hand = vec!["T-LIB5".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.players[1].hand, vec!["T-LIB5".to_string()]);
        assert!(c.players[1].battle.is_empty());
    }
}
