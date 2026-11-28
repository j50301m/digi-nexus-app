//! BT3-063 Sukamon（スカモン） — Black Digimon, Lv.4, DP 1000, play cost 3, Champion, [Abnormal], Virus.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Chuumon] among them
//!         without paying its memory cost. Place the remaining cards at the bottom of your deck in
//!         any order.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]`: reveal top 3, optionally play 1 [Chuumon] among them for free, then place the
//! rest at the deck bottom — the M-D `common::reveal_then_play_one` helper (the owned reveal batch,
//! `rest_to_hand: false` ⇒ bottom). The helper already gates the optional "you may play" with a
//! labeled yes/no over the matching candidates; no extra prompt needed.

use crate::card_query::catalog::bt3_063 as query;
use crate::cards::prelude::*;

fn chuumon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    // "Reveal the top 3 … you may play 1 [Chuumon] free … rest to the bottom of the deck."
    reveal_then_play_one(ctx, 3, RevealRest::DeckBottom, false, chuumon, |_| {
        Ok(Outcome::Sequence(Vec::new()))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT3-063",
    name: "スカモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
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
    traits: &[crate::TypeTrait::ABNORMAL],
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
            "[On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Chuumon] among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【消滅時】自分のデッキの上から3枚オープンする。その中の「チューモン」1枚をコストを支払わずに登場できる。残ったカードは好きな順番でデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開3張卡片。其中1張「老鼠獸」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中的1张“吱吱兽”。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CHUUMON: CardDef = CardDef {
        number: "T-CHUU",
        name: "チューモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: drive a real deletion via a -1000 DP drop (§17), then the reveal-and-play
    // window plays the revealed Chuumon for free.
    #[test]
    fn on_deletion_plays_revealed_chuumon_free() {
        let reg = Registry::new(vec![&CARD, &CHUUMON, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // Deck top→down: CHUUMON, JUNK, JUNK (offset 0 = deck tail).
        g.players[0].deck = vec!["T-JNK".into(), "T-JNK".into(), "T-CHUU".into()];
        let mut m = inst(1, &["BT3-063"]);
        m.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-1000),
            crate::DurationData::ThisTurn, // drop to 0 → §17 deletion
        ));
        g.players[0].battle.push(m);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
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
                // The optional "you may play 1 [Chuumon]" pick — choose the candidate (index 0).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let p0 = &e.committed().players[0];
        assert!(
            p0.battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CHUU")),
            "the revealed Chuumon was played to the field"
        );
        // The two JUNK cards went to the deck bottom; Sukamon itself is in the trash.
        assert_eq!(p0.deck.iter().filter(|c| *c == "T-JNK").count(), 2);
        assert!(p0.trash.iter().any(|c| c == "BT3-063"));
    }

    // No [Chuumon] revealed ⇒ the play is skipped; the 3 cards just route to the deck bottom.
    #[test]
    fn on_deletion_skips_play_without_chuumon() {
        let reg = Registry::new(vec![&CARD, &CHUUMON, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].deck = vec!["T-JNK".into(), "T-JNK".into(), "T-JNK".into()];
        let mut m = inst(1, &["BT3-063"]);
        m.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-1000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(m);
        let mut e = Engine::new(g, &reg);
        // No candidate ⇒ no yes/no gate; the deletion settles directly.
        assert_eq!(
            act_with_reveal_order(&mut e, Action::AdvancePhase),
            StepResult::Idle
        );
        let p0 = &e.committed().players[0];
        assert_eq!(
            p0.deck.len(),
            3,
            "all 3 routed to the deck bottom, none played"
        );
        assert!(p0.trash.iter().any(|c| c == "BT3-063"));
    }
}
