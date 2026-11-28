//! BT19-028 Xiangpengmon（シャンポンモン） — Digimon / Blue / Lv.6 / DP 13000 / play 13 / Mega / Vaccine / [Holy Bird].
//! Digivolve: Blue 5 from Lv.5.
//! [Effect]
//!   ＜Security A. +1＞ ＜Blocker＞
//!   [When Digivolving] 1 of your Digimon unsuspends. Then, by placing 1 of your other Digimon with
//!     [Aqua] or [Sea Animal] in any of its traits as this Digimon's bottom digivolution card, gain 3
//!     memory.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3086, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_028::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_028::PLACE_SOURCE_PICK;
use crate::decision::prompt::catalog::bt19_028::UNSUSPEND_PICK;

/// "[Aqua] or [Sea Animal] in any of its traits" — rule-trait aware.
fn aqua_or_sea_animal(d: &impl CardTraits) -> bool {
    has_aqua_trait(d, &crate::card_query::catalog::bt19_028::TRAIT_CONTAINS_1)
}

fn aquatic_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().exclude(ctx.self_iid.clone()))
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| aqua_or_sea_animal(&d))
        })
        .collect()
}

static DIGIVOLVING: StagedEffectBox = StagedEffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    stages: &EffectStage::Then {
        run: |ctx, _| {
            if ctx.self_iid.clone().is_none() {
                return Ok(vec![]);
            }
            Ok(ctx
                .pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?
                .map(|iid| Op::Unsuspend { iid })
                .into_iter()
                .collect())
        },
        next: &EffectStage::By(CostClause {
            clause: CostClauseId::By(0),
            offer: CostOffer::Optional(&PLACE_GATE),
            payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
                candidates: aquatic_sources,
                prompt: &PLACE_SOURCE_PICK,
            }),
            benefit: &EffectStage::Process(|ctx, _| {
                Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 3,
                }]))
            }),
        }),
    },
};

pub static CARD: CardDef = CardDef {
    number: "BT19-028",
    name: "シャンポンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BIRD],
    rule_traits: &["水棲型"], // (Rule) Trait: always also [Aquatic] (Q3086).
    properties: &[Property::SecurityAttack(1), Property::Blocker],
    effect_texts: &[EffectText {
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
            "[When Digivolving] 1 of your Digimon unsuspends. Then, by placing 1 of your other Digimon with [Aqua] or [Sea Animal] in any of its traits as this Digimon's bottom digivolution card, gain 3 memory.",
            "【進化時】自分のデジモン1体をアクティブにする。その後、特徴に「水棲」を含む他の自分のデジモン1体をこのデジモンの進化元の下に置くことで、メモリー+3。",
            "【進化時】將我方1隻數碼寶貝置為活動狀態。之後，將我方1隻其他含有「水棲」特徵的數碼寶貝放置在此數碼寶貝的進化元最下面，記憶體+3。",
            "【进化时】将我方的1只数码宝贝转换为活跃状态。此后，可将我方另1只特征中包含“水栖”的数码宝贝置于此数码宝贝的进化源最下方，并使内存值+3。",
        ),
    }],
    effects: &[Effect::staged(When::WhenDigivolving, DIGIVOLVING)],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static AQUA: CardDef = CardDef {
        number: "T-AQ",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };

    // [When Digivolving]: unsuspend a suspended own Digimon, then place an [Aqua] other under self for 3 memory.
    #[test]
    fn when_digivolving_unsuspends_and_places_for_memory() {
        let reg = Registry::new(vec![&CARD, &SRC5, &AQUA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        // A blue Lv.5 source for Xiangpengmon (iid 1), plus a suspended [Aqua] other Digimon (iid 2).
        g.players[0].battle.push(inst(1, &["T-S5"], false));
        g.players[0].battle.push(inst(2, &["T-AQ"], true)); // suspended Aqua other
        g.players[0].hand = vec!["BT19-028".into()];
        g.players[0].deck = vec!["T-S5".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Unsuspend pick: the suspended Aqua (iid 2). Place-source pick: also iid 2.
                DecisionKind::ChooseDigimon { ref options, .. } => {
                    let pick = if options.contains(&2) {
                        2
                    } else {
                        *options.first().unwrap_or(&2)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.iid == 2 && !i.suspended),
                        "unsuspend completed before the placement choice"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Aqua (iid 2) is now a digivolution card under Xiangpengmon (iid 1), at the BOTTOM.
        let xpeng = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("シャンポンモン");
        assert_eq!(
            xpeng.stack_bottom().map(String::as_str),
            Some("T-AQ"),
            "Aqua placed as bottom dv-card"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "Aqua left its own field slot"
        );
        // Memory: started 5, digivolve cost 5 paid (→0), then +3 from the place cost → 3.
        assert_eq!(c.memory, 3, "digivolve cost 5 paid, then +3 memory");
    }

    // Without an [Aqua]/[Sea Animal] other Digimon, the place-and-gain-memory clause is skipped (the
    // unsuspend still happens).
    #[test]
    fn no_aqua_source_skips_memory_clause() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S5"], false));
        g.players[0].hand = vec!["BT19-028".into()];
        g.players[0].deck = vec!["T-S5".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])), // unsuspend self
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            6 - 5,
            "only the digivolve cost 5 was paid — no +3 (no Aqua source)"
        );
    }
}
