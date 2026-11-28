//! ST19-09 Pandamon（パンダモン） — Yellow Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Puppet], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//!         [On Deletion] You may play 1 level 3 Digimon card with the [Puppet] trait from your hand
//!         without paying the cost.
//!
//! - properties: ＜Blocker＞ (§16-5) printed icon.
//! - effect[0] `[On Deletion]`: optional free play of a Lv.3 [Puppet] Digimon from hand
//!   (`play_one_card_from_zones_gated`, [Hand] only).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st19_09::GATE;

fn lvl3_puppet(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::st19_09::TRAIT_EXACT_1.matches(&d)
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lvl3_puppet, &GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST19-09",
    name: "パンダモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
            "[On Deletion] You may play 1 level 3 Digimon card with the [Puppet] trait from your hand without paying the cost.",
            "【消滅時】自分の手札から、特徴に「パペット型」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
            "【消滅時】從我方手牌中，1張擁有「玩偶型」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
            "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“玩偶型”特征的Lv.3数码宝贝卡牌。",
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

    static PUP3: CardDef = CardDef {
        number: "T-P3",
        name: "Puppet3",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: a §17 DP→0 deletion fires the trigger; opting in plays a Lv.3 [Puppet] for free.
    #[test]
    fn on_deletion_plays_level3_puppet_for_free() {
        let reg = Registry::new(vec![&CARD, &PUP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // free play, so memory shouldn't matter
        g.next_iid = 10;
        let mut panda = inst(1, &["ST19-09"]);
        panda.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-7000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle = vec![panda];
        g.players[0].hand = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|x| x.as_str()) == Some("T-P3")),
            "the Lv.3 [Puppet] was played from hand for free"
        );
    }
}
