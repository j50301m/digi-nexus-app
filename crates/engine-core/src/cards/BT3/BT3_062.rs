//! BT3-062 Ludomon（ルドモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Armor][Legend-Arms],
//! Data.
//! Digivolve: Black Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 5 cards of your deck. Add 1 [RagnaLoardmon] Digimon card and 1
//!         Digimon card with [Legend-Arms] in its type among them to your hand. Place the remaining
//!         cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt3_062 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt3_062::GROUP_RAGNA_LOARDMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt3_062::GROUP_LEGEND_ARMS_DIGIMON;

use crate::decision::prompt::catalog::bt3_062::REVEAL_LEGEND_PROMPT;
use crate::decision::prompt::catalog::bt3_062::REVEAL_RAGNA_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [RagnaLoardmon] add (exact name, §2-3-1-2) and the [Legend-Arms]
            // add are roles over the same reveal — "two distinct cards" (RagnaLoardmon is itself a
            // [Legend-Arms]) is the window's unconditional cross-role exclusion.
            let ragna_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Digimon && d.matches_name(&query::NAME_EXACT_1)
            });
            let legend_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Digimon
                    && legend_arms(d, &crate::card_query::catalog::bt3_062::TRAIT_EXACT_1)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_RAGNA_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RAGNA_LOARDMON.clone()),
                            eligible: ragna_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_LEGEND_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LEGEND_ARMS_DIGIMON.clone()),
                            eligible: legend_offsets,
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
    number: "BT3-062",
    name: "ルドモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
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
            "[On Play] Reveal the top 5 cards of your deck. Add 1 [RagnaLoardmon] Digimon card and 1 Digimon card with [Legend-Arms] in its type among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中の「ラグナロードモン」と特徴に「Legend-Arms」を持つデジモンカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中的「諸神領主獸」及擁有「Legend-Arms」特徵的數碼寶貝卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中的1张“诸神之主兽”和1张拥有“Legend-Arms”特征的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RAGNA: CardDef = CardDef {
        number: "T-RAGNA",
        name: "ラグナロードモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::UNIQUE, crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static LA: CardDef = CardDef {
        number: "T-LA",
        name: "ティアルドモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal 5, add the [RagnaLoardmon] and a SEPARATE [Legend-Arms] Digimon, rest to
    // bottom. RagnaLoardmon (itself a Legend-Arms) is excluded from the second pick (distinct cards).
    #[test]
    fn on_play_adds_ragna_and_legend_arms() {
        let reg = Registry::new(vec![&CARD, &RAGNA, &LA, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        // tail = deck top: revealed offsets RAGNA(o0), LA(o1), JUNK(o2..o4).
        g.players[0].deck = vec![
            "T-JNK".into(),
            "T-JNK".into(),
            "T-JNK".into(),
            "T-LA".into(),
            "T-RAGNA".into(),
        ];
        g.players[0].hand = vec!["BT3-062".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        // Revert-proof exclusion assertion, merged form: taking the RagnaLoardmon (option 0) for
        // BOTH roles must be rejected — the window's unconditional cross-role exclusion drops the
        // answer and re-asks (RagnaLoardmon is itself a [Legend-Arms]).
        r = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![0]]));
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "one card cannot fill both the RagnaLoardmon and Legend-Arms roles"
        );
        r = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![1]]));
        assert_eq!(r, StepResult::Idle);
        let p0 = &e.committed().players[0];
        assert!(
            p0.hand.iter().any(|c| c == "T-RAGNA"),
            "RagnaLoardmon added"
        );
        assert!(
            p0.hand.iter().any(|c| c == "T-LA"),
            "Legend-Arms Digimon added"
        );
        // The 3 JUNK cards went to the deck bottom (none added; the deck keeps 3).
        assert_eq!(p0.deck.iter().filter(|c| *c == "T-JNK").count(), 3);
    }

    // Only RagnaLoardmon revealed (no OTHER Legend-Arms): after the exclusion the second group has no
    // eligible offset, so just RagnaLoardmon is added and no second pick prompts (behavioural — the
    // revert-proof exclusion assertion lives in `on_play_adds_ragna_and_legend_arms`).
    #[test]
    fn on_play_adds_only_ragna_when_no_other_legend_arms() {
        let reg = Registry::new(vec![&CARD, &RAGNA, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 10;
        // revealed: RAGNA(o0), JUNK(o1..o4) — RAGNA is the only Legend-Arms card.
        g.players[0].deck = vec![
            "T-JNK".into(),
            "T-JNK".into(),
            "T-JNK".into(),
            "T-JNK".into(),
            "T-RAGNA".into(),
        ];
        g.players[0].hand = vec!["BT3-062".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        // ONE window: the RagnaLoardmon role takes option 0; the Legend-Arms role is drained by
        // that take (RagnaLoardmon is its only candidate) and accepts only the empty set.
        assert_eq!(r, StepResult::AwaitDecision);
        r = resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![]]));
        assert_eq!(r, StepResult::Idle);
        let p0 = &e.committed().players[0];
        assert!(
            p0.hand.iter().any(|c| c == "T-RAGNA"),
            "RagnaLoardmon added"
        );
        assert_eq!(p0.deck.iter().filter(|c| *c == "T-JNK").count(), 4);
    }
}
