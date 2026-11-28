//! BT19-019 Shellmon（シェルモン） — Digimon / Blue / Lv.4 / DP 4000 / play cost 4 / Champion / Data /
//!   [Mollusk]/[LIBERATOR].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Yao Qinglan] from your hand
//!     without paying the cost.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited]
//!   [End of Attack] [Once Per Turn] Gain 1 memory.
//! [Security] (none)
//! Q&A: Q3075 — the (Rule) always treats this card as if it also has the [Aquatic] type trait.
//!
//! - (Rule) [Aquatic] = the A7 rule-trait grant (`rule_traits: &["水棲型"]`), surfaced in
//!   `base_traits` on top of the printed [Mollusk]/[LIBERATOR] types.
//! - `[When Digivolving]` (ST20-08 idiom): gate on "1 or fewer Tamers" (battle-area instances whose
//!   TOP card is a Tamer, counted at effect time), then the shared `play_one_card_from_zones_gated`
//!   (labeled yes/no → mandatory pick → free play) over hand cards named [Yao Qinglan]. [Yao Qinglan]
//!   is a Tamer card (BT19-082); the bracket is a NAME reference (alias-aware exact name).
//! - inherited `[End of Attack][OPT]` (mandatory "Gain 1 memory", no "you may"): +1 memory to the
//!   carrier's controller.

use crate::card_query::catalog::bt19_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_019::PLAY_YAO_GATE;

/// "[Yao Qinglan]" — the named Tamer card (alias-aware exact name).
fn is_yao_qinglan(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// How many Tamers the controller has in play — battle-area instances whose TOP card is a Tamer.
fn tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count()
}

fn when_digivolving_recruit_yao(ctx: &ActivationCtx) -> RunResult {
    if tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "If you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_yao_qinglan, &PLAY_YAO_GATE)
}

fn inherited_end_of_attack(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-019",
    name: "シェルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] Gain 1 memory.",
                "【アタック終了時】[ターンに1回]メモリー+1。",
                "【攻擊結束時】［每回合1次］記憶體+1。",
                "【攻击结束时】[每回合1次]内存值+1。",
            ),
        },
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
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Yao Qinglan] from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、「姚青嵐」1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「姚藍嵐」不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“姚青岚”。",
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
                run: |ctx| when_digivolving_recruit_yao(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 blue digivolve source.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Bluemon3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static YAO: CardDef = CardDef {
        number: "T-YAO",
        name: "姚青嵐",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain Tamer (for the "1 or fewer Tamers" gate count; never a free-play candidate).
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "OtherTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn has_aquatic_rule_trait() {
        let traits: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(traits.contains(&"軟体型"), "keeps printed [Mollusk]");
        assert!(traits.contains(&"水棲型"), "(Rule) [Aquatic]");
    }

    // [When Digivolving] with 1 Tamer in play (the "1 or fewer" boundary): opting in plays
    // [Yao Qinglan] from hand for FREE (only the digivolve cost 2 is paid).
    #[test]
    fn digivolving_with_one_tamer_plays_yao_free() {
        let reg = Registry::new(vec![&CARD, &SRC3, &YAO, &OTHER_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(5, &["T-OTM"])); // exactly 1 Tamer → gate passes
        g.players[0].hand = vec!["BT19-019".into(), "T-YAO".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-YAO")),
            "[Yao Qinglan] played to the battle area"
        );
        assert_eq!(
            c.memory, 3,
            "only the digivolve cost 2 was paid — the Tamer was free"
        );
    }

    // With 2 Tamers already in play, the box does not fire at all.
    #[test]
    fn two_tamers_skip_the_box() {
        let reg = Registry::new(vec![&CARD, &SRC3, &YAO, &OTHER_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].battle.push(inst(5, &["T-OTM"]));
        g.players[0].battle.push(inst(6, &["T-YAO"])); // 2 Tamers → gate fails
        g.players[0].hand = vec!["BT19-019".into(), "T-YAO".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no decision — the box skipped"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YAO"),
            "Yao not played"
        );
    }

    // Inherited [End of Attack][OPT]: when the carrier attacks, gain 1 memory.
    #[test]
    fn inherited_end_of_attack_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        // Shellmon buried under a top Digimon → its inherited [End of Attack] is live.
        g.players[0].battle.push(inst(1, &["BT19-019", "T-TOP"]));
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(
            e.committed().memory,
            1,
            "inherited [End of Attack] gained 1 memory"
        );
    }
}
