//! ST18-09 Deramon（デラモン） — Green Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Avian], Data.
//! Digivolve: Green Lv.4: Cost 3.
//! Effect: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!         [On Deletion] You may play 1 Digimon card with [Avian], [Bird], [Vegetation] or [Plant]
//!         in any of its traits and 3000 DP or less from your hand without paying the cost.
//!         (Rule) Trait: Has [Vegetation] Type.
//! Inherited: (none)
//! Security: (none)
//!
//! - properties: printed ＜Blocker＞.
//! - effect[0] `[On Deletion]`: may play 1 Digimon (those traits, DP ≤ 3000) from HAND for free
//!   (`play_one_card_from_zones`, hand only).
//! - `rule_traits` adds [Vegetation].

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st18_09::PLAY_GATE;

/// 「特徴に「鳥」/「植物型」を含むDP3000以下のデジモンカード」 — both halves are fragment reads.
fn target_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_dp_at_most(3000)
        && (crate::card_query::catalog::st18_09::TRAIT_CONTAINS_1.matches(&d)
            || crate::card_query::catalog::st18_09::TRAIT_CONTAINS_2.matches(&d))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], target_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST18-09",
    name: "デラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    traits: &[crate::TypeTrait::AVIAN],
    rule_traits: &["植物型"],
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
            "[On Deletion] You may play 1 Digimon card with [Avian], [Bird], [Vegetation] or [Plant] in any of its traits and 3000 DP or less from your hand without paying the cost.",
            "【消滅時】自分の手札から、特徴に「鳥」/「植物型」を含むDP3000以下のデジモンカード1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張含有「鳥」/「植物型」特徵DP值3000以下的數碼寶貝卡不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张特征中包含“鸟”/“植物型”且DP不高于3000的数码宝贝卡牌。",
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

    static SMALL_AVIAN: CardDef = CardDef {
        number: "T-SAV",
        name: "Smallavmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // p1 attacks and deletes p0's suspended Deramon (battle loss) → its [On Deletion] plays a small
    // Avian Digimon from hand for free.
    #[test]
    fn on_deletion_plays_small_bird_from_hand() {
        let reg = Registry::new(vec![&CARD, &SMALL_AVIAN, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["ST18-09"], true)];
        g.players[0].hand = vec!["T-SAV".into()];
        g.players[1].battle = vec![inst(2, &["T-ATK"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // Gate: "you may play?" → yes, then pick the bird.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-SAV")),
            "[On Deletion] should have played the small Avian Digimon from hand"
        );
    }
}
