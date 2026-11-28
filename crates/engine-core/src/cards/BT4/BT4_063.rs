//! BT4-063 Commandramon（コマンドラモン） — Black Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Cyborg]/[D-Brigade], Virus.
//! Digivolve: cost 0 from a Lv.2 Black.
//! Effect: [On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Commandramon] among
//!         them without paying its memory cost. Place the remaining cards at the bottom of your deck
//!         in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! `[On Deletion]` reveal-then-maybe-play (`common::reveal_then_play_one`, M-D the owned reveal batch):
//! reveal the top 3, optionally play 1 [Commandramon] (name-exact, §A7 alias-aware) for free (the
//! helper's labeled "you may play" gate), the rest go to the deck bottom (`rest_to_hand: false`).
//! "[Commandramon]" is the bare-bracket name reference → `name_is` (exact), so it can't be satisfied
//! by a differently-named card that merely contains the substring.

use crate::card_query::catalog::bt4_063 as query;
use crate::cards::prelude::*;

/// "1 [Commandramon]" — the bare-bracket name reference (exact, alias-aware), Digimon only.
fn commandramon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_EXACT_1)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    reveal_then_play_one(ctx, 3, RevealRest::DeckBottom, false, commandramon, |_| {
        Ok(Outcome::Sequence(Vec::new()))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT4-063",
    name: "コマンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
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
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::D_BRIGADE],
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
            "[On Deletion] Reveal the top 3 cards of your deck. You may play 1 [Commandramon] among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【消滅時】自分のデッキの上から3枚オープンする。その中の「コマンドラモン」1枚をコストを支払わずに登場できる。残ったカードは好きな順番でデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開3張卡片。其中1張「突擊龍獸」不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中的1张“突击龙兽”。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Commandramon (1000) attacks a suspended 8000 → dies → [On Deletion] reveals 3 (top is another
    // Commandramon) and plays it for free.
    #[test]
    fn on_deletion_plays_commandramon_from_top3() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(stack_of(1, &["BT4-063"], false)); // attacker (will die)
        g.players[1].battle.push(stack_of(10, &["T-BIG"], true)); // 8000 suspended → Commandramon dies
        // Deck top (Vec tail) = a Commandramon, plus two fillers below.
        g.players[0].deck = vec!["T-FIL".into(), "T-FIL".into(), "BT4-063".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        // Labeled "you may play" — the card pick selects the revealed Commandramon (offset 0).
        while r == StepResult::AwaitDecision {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // A fresh Commandramon entered the battle area (the played-from-revealed copy).
        let played = c.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|t| t == "BT4-063"));
        assert!(played, "the revealed Commandramon was played for free");
    }
}
