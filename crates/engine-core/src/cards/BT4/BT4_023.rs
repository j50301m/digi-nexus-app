//! BT4-023 Strabimon（ストラビモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Hybrid, [Beastkin], Variable,
//! rarity C.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Hybrid] in its
//!         form and/or 1 blue Tamer card among them to your hand. Place the remaining cards at the
//!         bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1179, Q1180, §15-15-3.

use crate::card_query::catalog::bt4_023 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt4_023::GROUP_HYBRID_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt4_023::GROUP_BLUE_TAMER;

use crate::decision::prompt::catalog::bt4_023::ADD_BLUE_TAMER;
use crate::decision::prompt::catalog::bt4_023::ADD_HYBRID;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the [Hybrid] add and the blue-Tamer add are roles over the same
            // reveal — the cross-role exclusion is unconditional (belt-and-braces here; see the header on
            // why the two roles can never want the same physical card).
            let hybrid_offsets = revealed_offsets_where(&revealed, |r| {
                r.is_digimon_card() && r.matches_trait(&query::TRAIT_EXACT_1)
            });
            let tamer_offsets = revealed_offsets_where(&revealed, |r| {
                r.card_type() == CardType::Tamer && r.has_color(Color::Blue)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_HYBRID.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_HYBRID_DIGIMON.clone()),
                            eligible: hybrid_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_BLUE_TAMER.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_BLUE_TAMER.clone()),
                            eligible: tamer_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-023",
    name: "ストラビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    // Official attribute "Variable" has no engine `Attribute` variant (the §2-6 enum is
    // Vaccine/Virus/Data/Free) → `Unknown`, the project convention for Hybrid Digimon.
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::BEASTKIN],
    attribute: Attribute::Variable,
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Hybrid] in its form and/or 1 blue Tamer card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ハイブリッド体」を持つデジモンカードと青のテイマーカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「混合體」特徵的數碼寶貝卡及藍色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“混合体”特征的数码宝贝卡牌和1张蓝色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Hybrid]-form Digimon (the add target).
    static HYB: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A blue Tamer (the other add target).
    static BTMR: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-Hybrid Digimon — must never be added by the Hybrid pick.
    static ROOKIE: CardDef = CardDef {
        number: "T-RKE",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Rookie,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HYB, &BTMR, &ROOKIE])
    }

    #[test]
    fn adds_one_hybrid_and_one_blue_tamer() {
        // Window top→down = HYB (hybrid), BTMR (blue tamer), ROOKIE (neither) ⇒ both forced.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-023".into()];
        // deck index 0 = bottom; top = last. So top→down: T-HYB, T-BTMR, T-RKE.
        g.players[0].deck = vec!["T-RKE".into(), "T-BTMR".into(), "T-HYB".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the hybrid role takes HYB (option 0), the tamer role BTMR (option 1).
        assert_eq!(
            e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-HYB"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-BTMR"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-RKE")); // to deck bottom
        assert_eq!(c.players[0].deck.len(), 1);
    }

    #[test]
    fn adds_only_what_is_present() {
        // Q1180: only a blue Tamer in the window ⇒ add it; the Hybrid pick offers nothing.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT4-023".into()];
        g.players[0].deck = vec!["T-RKE".into(), "T-RKE".into(), "T-BTMR".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // No Hybrid candidate ⇒ the hybrid role is empty (accepts only the empty set); the tamer
        // role takes BTMR (option 0 — the deck top).
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![], vec![0]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-BTMR"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-HYB"));
    }
}
