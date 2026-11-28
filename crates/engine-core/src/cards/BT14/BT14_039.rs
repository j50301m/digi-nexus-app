//! BT14-039 Monzaemon（もんざえモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / digivolve Yellow 4 from Lv.4
//!   / Ultimate / Vaccine
//! Traits: Puppet
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Numemon] in name: Cost 3
//!   ＜Armor Purge＞
//!   [On Play] By placing 1 Digimon card with [Numemon] in its name from your trash as this Digimon's
//!     bottom digivolution card, gain 2 memory.
//! [Inherited]
//!   [Your Turn] While this Digimon has [Monzaemon] or [Numemon] in its name, it gains ＜Security A. +1＞.
//! [Security] (none)

use crate::card_query::catalog::bt14_039 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_039::SOURCE_PICK;

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: |d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_NUMEMON.matches(&d)
        },
        count: CostCardCount::UpTo(1),
        auto_all: false,
        prompt: &SOURCE_PICK,
        below_top: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 2,
            }]))
        }
    }),
});

/// inherited `[Your Turn]` ＜Security A. +1＞ while the carrier's name has [Monzaemon]/[Numemon].
fn inherited_seca_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_CONTAINS_NUMEMON)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT14-039",
    name: "もんざえモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[Numemon] in name: Cost 3.
        DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            name: Some("ヌメモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] By placing 1 Digimon card with [Numemon] in its name from your trash as this Digimon's bottom digivolution card, gain 2 memory.",
            "【登場時】自分のトラッシュから、名称に「ヌメモン」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、メモリー+2。",
            "【登場時】從我方廢卡區中，將1張名稱包含「鼻涕獸」的數碼寶貝卡放置在此數碼寶貝的進化元最下面，記憶體+2。",
            "【登场时】可从我方的废弃区中，将1张名称中包含“鼻涕兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方，并使内存值+2。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_seca_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NUME: CardDef = CardDef {
        number: "T-NUME",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MEGA_TOP: CardDef = CardDef {
        number: "T-MTOP",
        name: "ワルもんざえモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn prints_armor_purge_and_special_line() {
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.name == Some("ヌメモン") && d.cost == 3),
            "the [Numemon] cost-3 special line"
        );
    }

    // [On Play]: place a [Numemon] from trash under self → gain 2 memory.
    #[test]
    fn on_play_places_numemon_and_gains_2() {
        let reg = Registry::new(vec![&CARD, &NUME]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT14-039".into()];
        g.players[0].trash = vec!["T-NUME".into()];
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
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let self_inst = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT14-039"))
            .expect("Monzaemon on field");
        assert!(
            self_inst.stack().iter().any(|x| x == "T-NUME"),
            "the [Numemon] was placed under Monzaemon"
        );
        // play cost 7 paid then +2 from the effect: 10 − 7 + 2 = 5.
        assert_eq!(
            crate::memory_from(c, 0),
            10 - 7 + 2,
            "gained 2 memory from the placement"
        );
    }

    // inherited [Your Turn] ＜Security A. +1＞ while the top name has [Monzaemon]/[Numemon].
    #[test]
    fn inherited_seca_while_name_matches() {
        let reg = Registry::new(vec![&CARD, &MEGA_TOP, &SRC4]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        // buried under WaruMonzaemon (name contains "Monzaemon") → grant.
        g.players[0].battle.push(inst(1, &["BT14-039", "T-MTOP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "＜Security A. +1＞ while top name has Monzaemon"
        );
        // buried under a non-matching top → no grant.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.players[0].battle.push(inst(1, &["BT14-039", "T-SRC4"])); // "Numemon" → still matches!
        crate::persistent_test_support::assert_keyword_outcome(
            &g2,
            &reg,
            1,
            Property::SecurityAttack(1),
            true,
        );
        assert!(
            crate::has_keyword(&g2, &reg, 1, Property::SecurityAttack(1)),
            "Numemon also matches"
        );
    }
}
