//! BT3-070 Etemon（エテモン） — Black Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Puppet], Virus.
//! Digivolve: Black Lv.4: Cost 3.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [On Deletion] Reveal 5 cards from the top of your deck. You may play 1 level 6 Digimon
//!         card with [Etemon] in its name among them without paying its memory cost. Place the
//!         remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! Whole-card ownership: two boxes.
//! - Printed ＜Blocker＞ (§16-5): a `Property::Blocker` icon, no triggered effect.
//! - `[On Deletion]` reveal-then-maybe-play (`common::reveal_then_play_one`, M-D
//!   the owned reveal batch): reveal the top 5, optionally play 1 level-6 [Etemon]-named Digimon
//!   for free (the helper's labeled "you may play" gate), the rest go to the deck bottom
//!   (`rest_to_hand: false`). "[Etemon] in its name" = §2-3-1-3 name-CONTAINS (alias-aware).

use crate::card_query::catalog::bt3_070 as query;
use crate::cards::prelude::*;

/// "1 level 6 Digimon card with [Etemon] in its name" — the play-from-revealed predicate.
fn etemon_lv6(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.is_level(6) && d.matches_name(&query::NAME_CONTAINS_ETEMON)
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    reveal_then_play_one(ctx, 5, RevealRest::DeckBottom, false, etemon_lv6, |_| {
        Ok(Outcome::Sequence(Vec::new()))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT3-070",
    name: "エテモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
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
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Blocker],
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
            "[On Deletion] Reveal 5 cards from the top of your deck. You may play 1 level 6 Digimon card with [Etemon] in its name among them without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
            "【消滅時】自分のデッキの上から5枚オープンする。その中の名称に「エテモン」を含むLv.6のデジモンカード1枚をコストを支払わずに登場できる。残ったカードは好きな順番でデッキの下に戻す。",
            "【消滅時】從我方卡組最上面翻開5張卡片。其中1張名稱包含「悟空獸」的Lv.6數碼寶貝卡不需耗費消耗值即可登場。其餘卡片依任意順序放回卡組下面。",
            "【消灭时】翻开我方卡组最上方的5张卡牌。可以不支付费用登场其中1张名称中包含“猿猴兽”的Lv.6数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    // A level-6 [Etemon]-named Digimon (MetalEtemon) the [On Deletion] may play for free.
    static METAL_ETEMON: CardDef = CardDef {
        number: "T-METEM",
        name: "メタルエテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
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
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT3-070"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [On Deletion]: Etemon is deleted in battle; reveal 5, play the level-6 [Etemon]-named card
    // for free, and the 4 remaining cards go to the deck bottom.
    #[test]
    fn on_deletion_reveals_and_plays_etemon_lv6() {
        let reg = Registry::new(vec![&CARD, &METAL_ETEMON, &FILLER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 20;
        // p0's Etemon (6000) attacks p1's suspended 9000 → loses the battle and is deleted.
        g.players[0].battle = vec![inst(1, &["BT3-070"], false)];
        g.players[1].battle = vec![inst(2, &["T-ATK"], true)];
        // tail = top: the top 5 are T-METEM(o0) then 4 fillers.
        g.players[0].deck = vec![
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-F".into(),
            "T-METEM".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        // Drive: any yes/no = yes (incl. the "you may play" gate), any card pick = the [Etemon] card.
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
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Etemon was deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-METEM")),
            "MetalEtemon was played for free"
        );
        // The 4 remaining revealed fillers went to the deck bottom (none trashed).
        assert_eq!(c.players[0].deck.iter().filter(|x| *x == "T-F").count(), 4);
    }
}
