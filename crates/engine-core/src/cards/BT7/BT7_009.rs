//! BT7-009 Huckmon（ハックモン） — Red Digimon, Lv.3, DP 3000, play cost 4, Rookie, [Mini Dragon], Data.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] Reveal the top 5 cards of your deck. Add all cards
//!            with [Sistermon] in their names among them to your hand. Place the remaining cards at
//!            the bottom of your deck in any order.
//! Security: (none)

use crate::card_query::catalog::bt7_009 as query;
use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Every revealed card with [Sistermon] in its name (offset 0 = deck top = last `Vec` element).
            let to_hand_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, |d| d.matches_name(&query::NAME_CONTAINS_1));
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-009",
    name: "ハックモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] Reveal the top 5 cards of your deck. Add all cards with [Sistermon] in their names among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【アタック時】［ターンに1回］自分のデッキの上から5枚オープンする。その中の名称に「シスタモン」を含むカード全てを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【攻擊時】［每回合1次］從我方卡組最上面翻開5張卡片。將其中名稱包含「修女獸」的卡片全數加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【攻击时】[每回合1次]翻开我方卡组最上方的5张卡牌。将其中所有名称中包含“修女兽”的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SIS_A: CardDef = CardDef {
        number: "T-SISA",
        name: "シスタモン ブラン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SIS_B: CardDef = CardDef {
        number: "T-SISB",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTHER",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn reveal_five_adds_all_sistermon_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &ATK, &SIS_A, &SIS_B, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        // Attacker over Huckmon; not summon-sick.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-009", "T-ATK"], false));
        // Deck bottom→top (5 revealed): [OTHER, OTHER, SIS_B, OTHER, SIS_A]; 2 Sistermon among them.
        g.players[0].deck = vec![
            "T-OTHER".into(),
            "T-OTHER".into(),
            "T-SISB".into(),
            "T-OTHER".into(),
            "T-SISA".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Bool(true)); // no pick (add all); just clear any incidental prompt
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SISA"),
            "Sistermon Blanc added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SISB"),
            "Sistermon Noir added"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OTHER"),
            "non-Sistermon not added"
        );
        // The 3 non-Sistermon went to the deck bottom.
        assert_eq!(c.players[0].deck.len(), 3);
    }

    // No Sistermon among the revealed 5 ⇒ nothing added, all 5 to the bottom.
    #[test]
    fn reveal_with_no_sistermon_bottoms_all() {
        let reg = Registry::new(vec![&CARD, &ATK, &SIS_A, &SIS_B, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-009", "T-ATK"], false));
        g.players[0].deck = vec!["T-OTHER".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-OTHER"),
            "nothing added"
        );
        assert_eq!(c.players[0].deck.len(), 5, "all 5 bottomed");
    }
}
