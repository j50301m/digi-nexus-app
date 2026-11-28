//! BT3-047 Wormmon（ワームモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Larva], Free.
//! Digivolve: Green Lv.2: Cost 0.
//! Effect: [On Deletion] Reveal the top 3 cards of your deck. Add 1 level 4 or 5 Digimon card
//!         among them to your hand. Place the remaining cards at the bottom of your deck in any
//!         order.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

/// A level-4-or-5 Digimon card (the add-to-hand filter).
fn lv4_or_5_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && (r.is_level(4) || r.is_level(5))
}

fn on_deletion_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, lv4_or_5_digimon)?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-047",
    name: "ワームモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Green],
    attribute: Attribute::Free,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::LARVA],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Reveal the top 3 cards of your deck. Add 1 level 4 or 5 Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【消滅時】自分のデッキの上から3枚オープンする。その中のLv.4かLv.5のデジモンカード1枚を手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開3張卡片。將其中1張Lv.4或Lv.5的數碼寶貝卡加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的3张卡牌。将其中的1张Lv.4或Lv.5的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 5000 attacker that deletes Wormmon in battle.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static D5: CardDef = CardDef {
        number: "T-D5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static D3: CardDef = CardDef {
        number: "T-D3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Wormmon (1000) attacks a suspended 5000 ⇒ it is deleted; its [On Deletion] reveals the top
    // 3, adds the lone Lv.5 Digimon to hand, and bottoms the rest.
    #[test]
    fn on_deletion_adds_a_lv5_digimon() {
        let reg = Registry::new(vec![&CARD, &BIG, &D5, &D3, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT3-047"], false)); // 1000 attacker (will die)
        // deck index 0 = bottom; top = last. Window top→down = D5, D3, OPT.
        g.players[0].deck = vec!["T-OPT".into(), "T-D3".into(), "T-D5".into()];
        g.players[1].battle.push(stack_of(2, &["T-BIG"], true)); // 5000 suspended
        let mut e = Engine::new(g, &reg);
        // One Lv.4/5 Digimon (D5) among the 3 ⇒ a forced single-option add prompt.
        assert_eq!(
            act_with_reveal_order(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(2),
                }
            ),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-D5"),
            "Lv.5 added to hand"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-D3")); // Lv.3 to the bottom
        assert!(!c.players[0].hand.iter().any(|x| x == "T-OPT")); // Option to the bottom
        assert_eq!(c.players[0].deck.len(), 2, "the 2 non-matches bottomed");
    }

    // No Lv.4/5 Digimon among the top 3 ⇒ no add, all 3 go to the bottom, no decision.
    #[test]
    fn on_deletion_no_match_bottoms_all() {
        let reg = Registry::new(vec![&CARD, &BIG, &D3, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT3-047"], false));
        g.players[0].deck = vec!["T-OPT".into(), "T-D3".into(), "T-D3".into()];
        g.players[1].battle.push(stack_of(2, &["T-BIG"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(2),
                }
            ),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing added");
        assert_eq!(c.players[0].deck.len(), 3, "all 3 bottomed");
    }
}
