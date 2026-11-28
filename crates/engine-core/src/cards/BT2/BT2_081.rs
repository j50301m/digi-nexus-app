//! BT2-081 MetalGarurumon（メタルガルルモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega, [Cyborg], Data.
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: [When Attacking] You may play 1 purple level 3 Digimon card from your trash without
//!         paying its memory cost. Any [On Play] effects on Digimon played with this effect don't
//!         activate.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Attacking]` single optional play-from-trash with `[On Play]` SUPPRESSED. The shared
//! `play_one_card…` helper plays WITH `[On Play]` (it can't suppress), so this is hand-rolled like
//! ST6-16: a labeled yes/no gate FIRST ("you may" order), then the mandatory single pick
//! over the purple-Lv.3 trash candidates → `Op::PlayCardFromZone{ free, trigger_on_play: false }`.
//! The gate is offered only when a candidate exists.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_081::LV3_PICK;
use crate::decision::prompt::catalog::bt2_081::PLAY_GATE;

fn lv3_filter() -> CardFilter {
    CardFilter::any()
        .card_type(CardType::Digimon)
        .color(Color::Purple)
        .min_level(3)
        .max_level(3)
}

fn when_attacking_play(ctx: &ActivationCtx) -> RunResult {
    // §15-7-5 / : offer the gate only when a candidate exists.
    let any_candidate = ctx.game.trash(ctx.controller).iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon
                && d.printed_colors().contains(&Color::Purple)
                && d.printed_level().equal_to(3)
        })
    });
    if !any_candidate {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let picks = ctx.for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_zone_cards_prompt(
                ctx.controller,
                CardZone::Trash,
                lv3_filter(),
                1,
                1,
                &LV3_PICK,
            ),
        )?;
        Ok(Outcome::Sequence(
            picks
                .into_iter()
                .map(|index| Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: ctx.controller,
                    zone: Zone::Trash,
                    index,
                    trigger_on_play: false,
                    then_grant: None,
                    enters_suspended: false,
                })
                .collect(),
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-081",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Data,
    form: Form::Mega,
    colors: &[Color::Purple],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may play 1 purple level 3 Digimon card from your trash without paying its memory cost. Any [On Play] effects on Digimon played with this effect don't activate.",
            "【アタック時】自分のトラッシュから、紫のLv.3のデジモンカード1枚をコストを支払わずに登場できる。この効果で登場したデジモンの【登場時】効果は発揮しない。",
            "【攻擊時】從我方廢卡區中，使1張紫色Lv.3以下的數碼寶貝不需耗費消耗值即可登場。以此效果登場的數碼寶貝不會發揮【登場時】效果。",
            "【攻击时】可以从我方的废弃区中，不支付费用登场1张Lv.3的紫色数码宝贝卡牌。通过此效果登场的数码宝贝不发动【登场时】效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.3 with an [On Play] +5 memory — proves the trigger is suppressed.
    static ON_PLAY_LV3: CardDef = CardDef {
        number: "T-OP3",
        name: "OnPlay3",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 5,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_attacking_plays_lv3_suppressing_on_play() {
        let reg = Registry::new(vec![&CARD, &ON_PLAY_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT2-081"])); // attacker
        g.players[0].trash = vec!["T-OP3".into()];
        g.players[1].security = vec!["T-OP3".into()]; // attack on the player resolves cleanly
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // Gate first.
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .cloned()),
            Some(PLAY_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-OP3".to_string()])
        ); // played
        assert_eq!(c.memory, 0, "the +5 [On Play] was suppressed");
    }

    #[test]
    fn no_candidate_offers_no_gate() {
        let reg = Registry::new(vec![&CARD, &ON_PLAY_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT2-081"]));
        g.players[1].security = vec!["T-OP3".into()];
        let mut e = Engine::new(g, &reg);
        // Empty trash ⇒ no gate; the attack resolves with no decision.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
    }
}
