//! BT2-039 Magnadramon（ホーリードラモン） — Yellow Digimon, Lv.6, DP 10000, play cost 11, Mega,
//! [Holy Dragon/Four Great Dragons], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect: [On Play] If you have 3 or fewer security cards, trigger ＜Recovery +2 (Deck)＞.
//!         (Place the top 2 cards of your deck on top of your security stack.)
//!         [When Attacking] You may play 1 yellow level 3 Digimon card from your hand without
//!         paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: gated ≤3 security → ＜Recovery +2 (Deck)＞ = `Op::ToSecurityFromDeck{n:2}`.
//! - effect[1] `[When Attacking]` (N5 play-from-hand): single optional "you may [play] 1…" →
//!   labeled yes/no gate FIRST, then a mandatory labeled pick over the yellow Lv.3 Digimon in hand →
//!   `Op::PlayCardFromZone{free:true}` (the text does NOT suppress [On Play], so `trigger_on_play:
//!   true`). No candidate → no prompt.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_039::PLAY_GATE;
use crate::decision::prompt::catalog::bt2_039::PLAY_PICK;

fn on_play_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: p,
        n: 2,
    }]))
}

fn when_attacking_play_lv3(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Candidates = yellow level-3 Digimon cards in the controller's hand.
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(3)
                    && d.printed_colors().contains(&Color::Yellow)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
        )?;
        let Some(&j) = chosen.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_idx) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-039",
    name: "ホーリードラモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[
        EffectText {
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
                "[On Play] If you have 3 or fewer security cards, trigger ＜Recovery +2 (Deck)＞. (Place the top 2 cards of your deck on top of your security stack.)",
                "【登場時】自分のセキュリティが3枚以下のとき、≪リカバリー+2《デッキ》≫（自分のデッキの上からカードを2枚セキュリティの上に置く）。",
                "【登場時】我方安全區有3張卡片以下時，《復活+2《卡組》》（從我方卡組最上面取2張卡片放在安全區上）。",
                "【登场时】当我方持有的安防卡牌不多于3张时，《恢复+2〈卡组〉》（将我方卡组最上方的2张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may play 1 yellow level 3 Digimon card from your hand without paying its memory cost.",
                "【アタック時】自分の手札から、黄のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】從我方手牌中，使1張Lv.3黃色數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】可以从我方手牌中不支付费用登场1张Lv.3的黄色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_recovery(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_play_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Yellowfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellowthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] with ≤3 security places 2 deck cards onto the security stack.
    #[test]
    fn on_play_recovers_two_with_three_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 11;
        g.players[0].hand = vec!["BT2-039".into()];
        g.players[0].security = vec!["T-FILL".into()]; // 1 ≤ 3
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut e,
                Action::PlayFromHand { player: 0, idx: 0 }
            ),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 3, "1 + 2 recovered");
        assert!(c.players[0].deck.is_empty());
    }

    #[test]
    fn on_play_no_recovery_with_four_security() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 11;
        g.players[0].hand = vec!["BT2-039".into()];
        g.players[0].security = vec!["T-FILL".into(); 4]; // 4 > 3
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].security.len(), 4, "no Recovery");
    }

    // [When Attacking]: Magnadramon attacks the player, accepts the gate, plays the yellow Lv.3
    // from hand for free.
    #[test]
    fn when_attacking_plays_yellow_lv3_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &Y3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-SRC5", "BT2-039"], false)); // Magnadramon on top
        g.players[0].hand = vec!["T-Y3".into()];
        g.players[1].security = vec!["T-FILL".into()]; // a player to attack
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-Y3")),
            "the yellow Lv.3 was played from hand for free"
        );
    }
}
