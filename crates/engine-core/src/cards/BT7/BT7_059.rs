//! BT7-059 DeadlyAxemon（デッドリーアックスモン） — Black Digimon, Lv.4, DP 3000, play cost 4, Champion, [Dark Animal], Virus.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [On Play] Reveal the top 5 cards of your deck. Add up to 2 cards with [Knightmon] in their
//!         names among them to your hand. Place the remaining cards at the bottom of your deck in any
//!         order.
//! Inherited: [Your Turn] While this Digimon has [Knightmon] or [Bagramon] in its name, it gets
//!            +2000 DP.
//! Security: (none)

use crate::card_query::catalog::bt7_059 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_059::GROUP_KNIGHTMON_NAMED;

use crate::decision::prompt::catalog::bt7_059::REVEAL_PROMPT;

/// "[Knightmon] OR [Bagramon] in its name" — the inherited DP gate (alias-aware §A7 view).
fn knightmon_or_bagramon_name(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_KNIGHTMON) || d.matches_name(&query::PRINTED_1)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, |d| {
                d.matches_name(&query::NAME_CONTAINS_KNIGHTMON)
            });
            let offsets = if eligible.is_empty() {
                Vec::new()
            } else {
                // "up to 2" — min 0 (may add fewer / none), max 2; `valid_grouped` caps to the eligible count.
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_KNIGHTMON_NAMED.clone()),
                        eligible,
                        min: 0,
                        max: 2,
                    }],
                    &REVEAL_PROMPT,
                )?
            };
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-059",
    name: "デッドリーアックスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::DARK_ANIMAL],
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
            "[On Play] Reveal the top 5 cards of your deck. Add up to 2 cards with [Knightmon] in their names among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中の名称に「ナイトモン」を含むカード2枚までを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中至多2張名稱包含「騎士獸」的卡片加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中最多2张名称中包含“骑士兽”的卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.this_card()
                    .is_some_and(|d| knightmon_or_bagramon_name(&d))
            },
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static KNIGHTMON: CardDef = CardDef {
        number: "T-KN",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static DARKKNIGHTMON: CardDef = CardDef {
        number: "T-DKN",
        name: "ダークナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 5 → add two [Knightmon]-named cards to hand, the rest to the deck bottom.
    #[test]
    fn adds_up_to_two_knightmon_named() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &DARKKNIGHTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-059".into()];
        // tail = top: offsets 0..5 = KNIGHTMON(o0), DARKKNIGHTMON(o1), F(o2), F(o3), F(o4).
        g.players[0].deck = vec![
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-DKN".into(),
            "T-KN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Indices(vec![0, 1])); // add both Knightmon-named
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-KN"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-DKN"));
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-F").count(),
            3,
            "rest to bottom"
        );
    }

    // "up to 2" — adding ZERO is legal (min 0).
    #[test]
    fn may_add_none() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-059".into()];
        g.players[0].deck = vec![
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-KN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Indices(vec![])); // add none
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-KN"),
            "added nothing"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-KN").count(),
            1,
            "Knightmon to bottom"
        );
    }

    // Inherited [Your Turn]: under a [Knightmon]-named top, +2000 DP (only on your turn).
    #[test]
    fn inherited_dp_under_knightmon_named_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        // KNIGHTMON top over DeadlyAxemon (inherited box live).
        g.players[0].battle.push(stack_of(1, &["BT7-059", "T-KN"]));
        // A non-Knightmon top: no bonus.
        g.players[0].battle.push(stack_of(2, &["BT7-059", "T-F"]));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000 + 2000,
            "Knightmon top → +2000"
        );
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            3000,
            "non-Knightmon top → no bonus"
        );
        // On the opponent's turn the [Your Turn] box is inactive.
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "opp turn → no bonus"
        );
    }
}
