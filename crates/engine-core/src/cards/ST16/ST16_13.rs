//! ST16-13 SkullMammothmon（スカルマンモン） — Purple Digimon, Lv.6, DP 12000, play cost 11, Mega, [Undead], Vaccine.
//! Digivolve: Lv.5 Purple: Cost 4.
//! Effect: [When Digivolving] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your
//!           hand.
//!         [All Turns][Once Per Turn] When one of your effects trashes a card in your hand, you may
//!           play 1 level 4 or lower purple Digimon card from your trash without paying the cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]` = shared `draw_one_then_trash_one` (走 `Op::Draw` +
//!   `Op::TrashFromHand`). Its own hand→trash routes through the A1 choke, so this card's
//!   `[When Digivolving]` can FEED effect[1] (a self-producing reactor — fine, §15-8-3 pending).
//! - effect[1] `[All Turns][Once Per Turn]` `When::HandTrashedByEffect` (A1 reactor): when one of
//!   the controller's effects trashes ≥1 hand card, optionally play 1 ≤Lv.4 purple Digimon card
//!   from the trash for free (`play_one_card_from_zones(&[Zone::Trash], …)`). Per §4-27 / §15-5-2 a
//!   batch trash fires this ONCE; `[Once Per Turn]` further caps it to one use per turn.

use crate::cards::prelude::*;

fn cheap_purple_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Purple)
        && d.printed_level().matches(|l| l <= 4)
}

use crate::decision::prompt::catalog::st16_13::PLAY_GATE;

fn on_hand_trashed(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], cheap_purple_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST16-13",
    name: "スカルマンモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 1＞. (Draw 1 card from your deck.) Then, trash 1 card in your hand.",
                "【進化時】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分の手札を1枚破棄する。",
                "【進化時】《1抽》（從我方的卡組中抽取1張卡片）。之後，廢除我方手牌1張。",
                "【进化时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your effects trashes a card in your hand, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost.",
                "【お互いのターン】[ターンに1回]自分の効果で自分の手札が破棄されたとき、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］因我方效果廢除我方手牌時，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方手牌因我方的效果被丢弃时，可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one_then_trash_one(ctx),
            },
        ),
        Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_hand_trashed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A ≤Lv.4 purple Digimon sitting in the trash — the recur target.
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.5 purple Digimon in the trash — NOT a legal recur target (too high a level).
    static TOOBIG: CardDef = CardDef {
        number: "T-TOOBIG",
        name: "Toobigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]'s draw-then-trash FEEDS the [All Turns] reactor: the trash routes through
    // the A1 choke, so after trashing a hand card SkullMammothmon may recur a ≤4 purple from trash.
    #[test]
    fn digivolve_draw_trash_feeds_recur_once() {
        let reg = Registry::new(vec![&CARD, &BASE5, &CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"])); // digivolve source
        g.players[0].hand = vec!["ST16-13".into(), "F-PITCH".into()];
        g.players[0].deck = vec!["F-DRAW".into()]; // the ＜Draw 1＞ + §8-1-3 draw share the deck
        g.players[0].trash = vec!["T-CHEAP".into()]; // the recur candidate
        g.next_iid = 50;
        let mut e = Engine::new(g, &reg);
        // Digivolve SkullMammothmon (hand_idx 0) onto the Lv.5 (iid 1).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        // [When Digivolving] trash pick (index 0 of remaining-hand + drawn).
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // A1 reactor gate: "play 1 ≤4 purple from trash for free?" → yes.

        // Pick the Cheapmon (index 0 of matching list).
        let r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Cheapmon was played from trash for free (now on the field, gone from trash).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-CHEAP".to_string()]),
            "recurred"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-CHEAP"),
            "left the trash"
        );
    }

    // The reactor offers nothing when no ≤4 purple Digimon is in the trash (a Lv.5 is too big).
    #[test]
    fn no_legal_recur_target_no_play() {
        let reg = Registry::new(vec![&CARD, &BASE5, &TOOBIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BASE5"]));
        g.players[0].hand = vec!["ST16-13".into(), "F-PITCH".into()];
        g.players[0].deck = vec!["F-DRAW".into()];
        g.players[0].trash = vec!["T-TOOBIG".into()]; // Lv.5 — never a legal target
        g.next_iid = 50;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        // Only the [When Digivolving] trash pick — the reactor finds no candidate, so no second pick.
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TOOBIG"),
            "Lv.5 stayed in trash"
        );
    }
}
