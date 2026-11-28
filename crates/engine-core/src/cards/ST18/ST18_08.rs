//! ST18-08 Galemon（ゲイルモン） — Green Digimon, Lv.4, DP 6000, play cost 6, Champion, [Bird Dragon][LIBERATOR],
//! Data.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: [Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less
//!         from your hand or trash without paying the cost.
//!         ＜Vortex＞ (At the end of your turn, this Digimon may attack an opponent's Digimon. With
//!         this effect, it can attack the turn it was played.)
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (the [Security] line above)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST18-08",
    name: "ゲイルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::BIRD_DRAGON, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Vortex],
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
            "[Security] You may play 1 card with the [LIBERATOR] trait and a play cost of 4 or less from your hand or trash without paying the cost.＜Vortex＞ (At the end of your turn, this Digimon may attack an opponent's Digimon. With this effect, it can attack the turn it was played.)",
            "【セキュリティ】自分の手札/トラッシュから、特徴に「リベレイター」を持つ登場コスト4以下のカード1枚をコストを支払わずに登場できる。≪ヴォルテクス≫（自分のターン終了時、このデジモンで相手のデジモンにアタックできる。この効果では、登場したターンでもアタックできる）",
            "【安全區】從我方手牌/廢卡區中，1張擁有「界放者」特徵登場消耗值4以下的卡片不需耗費消耗值即可登場。",
            "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“界放者”特征且登场费用不高于4的卡牌。\n《旋风》（当我方的回合结束时，可以用此数码宝贝攻击对方的数码宝贝。使用此效果的话，在登场的回合中也能进行攻击）",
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
                    &crate::card_query::catalog::st18_08::TRAIT_EXACT_1,
                )
            },
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool, played: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_suspended(suspended)
            .with_played_this_turn(played)
    }

    // A [LIBERATOR] Digimon with play cost 4 — the only legal target of the [Security] box.
    static LIB: CardDef = CardDef {
        number: "T-LIB",
        name: "Libmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A [LIBERATOR] card whose play cost is 5 — above the "4 or less" bar.
    static LIB_EXPENSIVE: CardDef = CardDef {
        number: "T-LIB5",
        name: "Libbigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };

    // [Security]: the revealed Galemon lets its owner play a [LIBERATOR] card of cost ≤ 4 from
    // hand for free — the gate is answered yes, then the card is picked.
    #[test]
    fn security_plays_a_cheap_liberator_from_hand_for_free() {
        let reg = Registry::new(vec![&CARD, &SMALL, &LIB]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks, so p0's security is checked
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[1].battle = vec![inst(1, &["T-SML"], false, false)];
        g.players[0].hand = vec!["T-LIB".into()];
        g.players[0].security = vec!["ST18-08".into()];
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-LIB".to_string()]),
            "the [LIBERATOR] card entered p0's field"
        );
        assert!(c.players[0].hand.is_empty(), "it left the hand");
        assert_eq!(c.memory, -3, "played without paying its cost");
    }

    // Declining the gate plays nothing — the hand is untouched.
    #[test]
    fn security_gate_declined_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &SMALL, &LIB]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[1].battle = vec![inst(1, &["T-SML"], false, false)];
        g.players[0].hand = vec!["T-LIB".into()];
        g.players[0].security = vec!["ST18-08".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-LIB".to_string()],
            "nothing played"
        );
        assert!(c.players[0].battle.is_empty());
    }

    // A cost-5 [LIBERATOR] is not a candidate, so the box never even offers its gate — scripting
    // an answer for it would fail as an unspent answer.
    #[test]
    fn security_offers_nothing_when_every_liberator_costs_five() {
        let reg = Registry::new(vec![&CARD, &SMALL, &LIB_EXPENSIVE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 30;
        g.players[1].battle = vec![inst(1, &["T-SML"], false, false)];
        g.players[0].hand = vec!["T-LIB5".into()];
        g.players[0].security = vec!["ST18-08".into()];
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
        assert_eq!(c.players[0].hand, vec!["T-LIB5".to_string()]);
        assert!(c.players[0].battle.is_empty());
    }

    // ＜Vortex＞: at the end of p0's turn, the freshly-played (summoning-sick) Galemon may attack
    // p1's suspended Digimon — bypassing both summoning sickness and the §16-16 turn-end gate.
    #[test]
    fn vortex_attacks_a_suspended_opponent_digimon_at_end_of_turn() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // Pass will push memory to p1's side, ending p0's turn
        g.next_iid = 10;
        // Galemon played THIS turn (summoning sick) — Vortex still lets it attack.
        g.players[0].battle = vec![inst(1, &["ST18-08"], false, true)];
        // p1's suspended 3000 Digimon — a legal §11-2-7-1 Vortex target; Galemon (6000) deletes it.
        g.players[1].battle = vec![inst(2, &["T-SML"], true, false)];
        let mut e = Engine::new(g, &reg);
        // Pass ends p0's turn → the ＜Vortex＞ window offers Galemon's attack.
        let mut r = e.act(Action::Pass);
        let mut offered = false;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    offered = true;
                    // The ＜Vortex＞ end-of-turn attack pick carries a descriptive prompt
                    // (was a bare "choose one"). Reverting to `choose_optional` drops the label.
                    assert!(
                        d.prompt.label.is_some(),
                        "the ＜Vortex＞ attack pick carries a descriptive PromptText"
                    );
                    e.answer_choice(Answer::Iids(vec![2])) // Vortex-attack the suspended Digimon
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            offered,
            "the ＜Vortex＞ attack should have been offered at end of turn"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the suspended 3000 Digimon should be deleted by the 6000 ＜Vortex＞ attacker"
        );
    }

    // No suspended opponent Digimon (only an unsuspended one) → ＜Vortex＞ offers nothing
    // (§16-33 names only "an opponent's Digimon", so normal §11-2-7-1 suspended-only targeting holds).
    #[test]
    fn vortex_offers_nothing_against_only_unsuspended_digimon() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST18-08"], false, false)];
        g.players[1].battle = vec![inst(2, &["T-SML"], false, false)]; // UNsuspended
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            // No Vortex offer should target the unsuspended Digimon.
            if let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind {
                assert!(
                    !options.contains(&2),
                    "an unsuspended Digimon is not a Vortex target"
                );
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 2),
            "the Digimon survives untouched"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
