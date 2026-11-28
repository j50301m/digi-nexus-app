//! BT5-009 Shoutmon（シャウトモン） — Red Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Mini Dragon], Data.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal 5 cards from the top of your deck. Add 1 Digimon card with [Shoutmon] in
//!         its name and 1 Digimon card with ＜Blitz＞ among them to your hand. Place the remaining
//!         cards at the bottom of your deck in any order.
//! Inherited: [Your Turn] While this Digimon has ＜Blitz＞, it gets +2000 DP.
//! Security: (none)
//! Q1288/Q1289/Q1290.

use crate::card_query::catalog::bt5_009 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt5_009::GROUP_SHOUTMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt5_009::GROUP_BLITZ;

use crate::decision::prompt::catalog::bt5_009::REVEAL_PROMPT;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_SHOUTMON.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon
                            && d.matches_name(&query::NAME_CONTAINS_SHOUTMON)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_BLITZ.clone()),
                    eligible: eligible_where(&|d| {
                        d.card_type() == CardType::Digimon && has_blitz_effect(d)
                    }),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-009",
    name: "シャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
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
            "[On Play] Reveal 5 cards from the top of your deck. Add 1 Digimon card with [Shoutmon] in its name and 1 Digimon card with ＜Blitz＞ among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【登場時】自分のデッキの上から5枚オープンする。その中の名称に「シャウトモン」を含むデジモンカードと≪進撃≫を持つデジモンカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開5張卡片。將其中名稱包含「咆哮獸」的數碼寶貝卡和持有《進擊》的數碼寶貝卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【登场时】翻开我方卡组最上方的5张卡牌。将其中1张名称中包含“高吼兽”的数码宝贝卡牌和1张拥有《进击》效果的数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_keyword(iid, Property::Blitz))
            },
            grants: &[NonKeywordModifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUT_LV5: CardDef = CardDef {
        number: "T-SHOUT5",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A top that carries the ＜Blitz＞ icon (for the inherited DP test).
    static BLITZ_TOP: CardDef = CardDef {
        number: "T-BTOP",
        name: "BlitzTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blitz],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// Load-bearing on the group-B predicate: the real BT5-017 ZeigGreymon carries ＜Blitz＞ only
    /// inside its "[When Digivolving] ＜Blitz＞" line (its `properties` list is empty), so a
    /// properties-only read — the bug this pins — leaves group B empty and never adds it.
    #[test]
    fn adds_one_shoutmon_and_one_blitz() {
        let zeig = crate::cards::card("BT5-017").expect("BT5-017 is registered");
        let reg = Registry::new(vec![&CARD, &SHOUT_LV5, zeig, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].hand = vec!["BT5-009".into()];
        // Top 5: OmniShoutmon(0), ZeigGreymon(1), then 3 fillers.
        g.players[0].deck = ["T-SHOUT5", "BT5-017", "T-FILL", "T-FILL", "T-FILL"]
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-SHOUT5"));
        assert!(c.players[0].hand.iter().any(|x| x == "BT5-017"));
    }

    #[test]
    fn search_excludes_conditionally_activated_blitz() {
        let reg = Registry::new(vec![
            &CARD,
            crate::cards::card("BT9-068").expect("Gaiomon"),
            crate::cards::card("BT10-070").expect("Blastmon"),
            crate::cards::card("BT5-017").expect("ZeigGreymon"),
            &FILLER,
        ]);
        let mut game = Game::new();
        game.turn_count = 1;
        game.phase = Phase::Main;
        game.memory = 3;
        game.players[0].hand = vec!["BT5-009".into()];
        game.players[0].deck = ["BT9-068", "BT10-070", "BT5-017", "T-FILL", "T-FILL"]
            .iter()
            .rev()
            .map(|number| (*number).into())
            .collect();
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            act_with_reveal_order(&mut engine, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseGrouped {
            options, groups, ..
        } = engine
            .decision()
            .expect("revealed choice")
            .kind
            .selection_kind()
        else {
            panic!("expected reveal groups");
        };
        let eligible: Vec<_> = groups
            .iter()
            .flat_map(|group| &group.eligible)
            .filter_map(|&index| options.get(index))
            .collect();
        assert_eq!(eligible, vec![&"BT5-017".to_string()]);
    }

    #[test]
    fn inherited_dp_while_carrier_has_blitz() {
        let reg = Registry::new(vec![&CARD, &BLITZ_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // Shoutmon under a Blitz-carrying top → inherited +2000 lands on the top.
        g.players[0].battle.push(inst(1, &["BT5-009", "T-BTOP"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "5000 + 2000 (top has ＜Blitz＞)"
        );
    }

    // Q1289's exact scenario: TWO copies of BT5-019 Shoutmon DX revealed — each copy has
    // [Shoutmon] in its name AND ＜Blitz＞, and the official answer is "you can add both to
    // your hand" (one copy per slot, the max matching). The one-copy under-add must be
    // re-asked; the two-copy answer must land both.
    #[test]
    fn two_shoutmon_dx_copies_force_both_adds() {
        let dx = crate::cards::card("BT5-019").expect("BT5-019 is registered");
        let reg = Registry::new(vec![&CARD, dx, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT5-009".into()];
        // Top 5: Shoutmon DX (offset 0), Shoutmon DX (offset 1), then 3 fillers.
        g.players[0].deck = ["BT5-019", "BT5-019", "T-FILL", "T-FILL", "T-FILL"]
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // One copy alone: both slots "look" served, but Q1289 says both
                        // copies are added — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-copy under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "BT5-019").count(),
            2,
            "both Shoutmon DX copies were added (Q1289)"
        );
    }
}
