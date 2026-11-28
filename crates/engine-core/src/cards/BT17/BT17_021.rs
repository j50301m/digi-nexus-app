//! BT17-021 Labramon（ラブラモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Vaccine / [Beast].
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] By placing 1 [Seasarmon] or 1 level 3 blue Digimon card from your hand as this
//!           Digimon's bottom digivolution card, ＜Draw 1＞.
//! Inherited: [When Attacking] [Once Per Turn] If this Digimon has ＜Jamming＞, gain 1 memory.
//! Security: (none)
//!
//! - inherited `[When Attacking][OPT]`: if the carrier has ＜Jamming＞ (effective keyword), gain 1
//!   memory. No pick — a conditional mandatory benefit.
//!
//! References: §15-7-2.

use crate::card_query::catalog::bt17_021 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_021::COST_GATE;

use crate::decision::prompt::catalog::bt17_021::PLACE_PICK;

/// "[Seasarmon] OR a level-3 blue Digimon card" — the placement candidate.
fn seasarmon_or_blue_lv3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d)
            || (d.printed_level().equal_to(3) && d.printed_colors().contains(&Color::Blue)))
}

static ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: seasarmon_or_blue_lv3,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
        }),
    }),
};

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.has_keyword(&me, Property::Jamming) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-021",
    name: "ラブラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST],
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
                "[On Play] By placing 1 [Seasarmon] or 1 level 3 blue Digimon card from your hand as this Digimon's bottom digivolution card, ＜Draw 1＞.",
                "【登場時】自分の手札から、「シーサモン」か青のLv.3のデジモンカード1枚をこのデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【登場時】從我方手牌中，將1張「石獅獸」或藍色Lv.3的數碼寶貝卡放置在此數碼寶貝的進化元下面，並《1抽》。",
                "【登场时】可从我方的手牌中，将1张“风狮兽”或Lv.3的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon has ＜Jamming＞, gain 1 memory.",
                "【アタック時】[ターンに1回]このデジモンが≪ジャミング≫を持つなら、メモリー+1。",
                "【攻擊時】［每回合1次］若此數碼寶貝持有《干擾》，記憶體+1。",
                "【攻击时】[每回合1次]若此数码宝贝拥有《干扰》效果，则内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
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

    // [On Play]: place a blue Lv.3 from hand under Labramon → ＜Draw 1＞.
    #[test]
    fn on_play_places_and_draws() {
        let reg = Registry::new(vec![&CARD, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-021".into(), "T-B3".into()];
        g.players[0].deck = vec!["T-B3".into(), "T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let lab = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT17-021"))
            .expect("Labramon on field");
        assert_eq!(
            lab.stack_bottom().map(String::as_str),
            Some("T-B3"),
            "blue Lv.3 placed at bottom"
        );
        // Hand: started with 2 (Labramon + Blue3), played Labramon, placed Blue3, drew 1 → 1 card.
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 after placing");
    }

    // No payable hand card → no place, no draw.
    #[test]
    fn on_play_no_candidate_no_draw() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-021".into()];
        g.players[0].deck = vec!["BT17-021".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        // Played Labramon (hand emptied), no draw → hand stays empty.
        assert!(
            e.committed().players[0].hand.is_empty(),
            "no draw without a payable card"
        );
    }

    // Inherited [When Attacking]: with ＜Jamming＞ → gain 1 memory.
    #[test]
    fn inherited_jamming_gains_memory() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            properties: &[Property::Jamming],
            ..CardDef::EMPTY
        };
        static FOE: CardDef = CardDef {
            number: "T-FOE",
            name: "Foemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        // Carrier (has ＜Jamming＞) over Labramon (the inherited box source).
        g.players[0].battle.push(inst(1, &["BT17-021", "T-CAR"]));
        // A SUSPENDED opponent Digimon — only a suspended Digimon is a legal attack target.
        let mut foe = inst(20, &["T-FOE"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::memory_from(e.committed(), 0) > before,
            "gained 1 memory from ＜Jamming＞"
        );
    }
    #[test]
    fn on_play_can_decline_private_placement_cost() {
        let reg = Registry::new(vec![&CARD, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].hand = vec!["BT17-021".into(), "T-B3".into()];
        g.players[0].deck = vec!["T-B3".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("cost gate").kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 2);
        assert_eq!(c.players[0].hand, vec!["T-B3".to_string()]);
        assert_eq!(c.players[0].deck.len(), 2);
        assert_eq!(c.players[0].battle[0].stack(), &["BT17-021".to_string()]);
    }
}
