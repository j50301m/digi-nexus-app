//! ST21-05 Angemon（エンジェモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Angel/ADVENTURE], Vaccine.
//! Digivolve: (a) [Special Digivolution Condition] Lv.3 w/[ADVENTURE] trait: Cost 2 (effect text)
//!            (b) Yellow Lv.3: Cost 2 (the printed cost-area line. An earlier pass
//!                dropped it, believing the crawler had garbled the cost to 0; nothing was
//!                garbled — a promo printing was overwriting this card's base row).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[ADVENTURE] trait: Cost 2
//!         [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the
//!         [ADVENTURE] trait from your hand without paying the cost.
//! Inherited: [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the
//!            turn.
//! Security: (none)
//!
//! - effect `[When Digivolving]` (ST20-08 template): gate on "1 or fewer Tamers" (battle-area
//!   instances whose TOP card is a Tamer, read at effect time), then the shared
//!   [`play_one_card_from_zones_gated`] (labeled yes/no → mandatory pick → free play) over
//!   hand Tamers with the [ADVENTURE] trait.
//! - inherited `[When Attacking][Once Per Turn]` (ST20-05's inherited box, verbatim): a
//!   mandatory 1-target -2000 DP for the turn (empty board ⇒ skip).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_05::DEBUFF_TARGET;
use crate::decision::prompt::catalog::st21_05::PLAY_TAMER_GATE;

/// "1 Tamer card with the [ADVENTURE] trait" — the free-play hand filter.
fn adventure_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && adventure(&d, &crate::card_query::catalog::st21_05::TRAIT_EXACT_1)
}

fn when_digivolving_recruit_tamer(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — battle-area instances whose TOP card is a Tamer,
    // counted at effect time (§15-8-3-7 the post-digivolve board state).
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    // Shared gated free-play: labeled yes/no, then a mandatory card pick; no candidate → skip.
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], adventure_tamer, &PLAY_TAMER_GATE)
}

// Inherited [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "ST21-05",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Yellow],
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
        },
    ],
    traits: &[crate::TypeTrait::ANGEL, crate::TypeTrait::ADVENTURE],
    effect_texts: &[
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
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the [ADVENTURE] trait from your hand without paying the cost.",
                "【進化時】自分のテイマーが1体以下なら、自分の手札から、特徴に「アドベンチャー」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張擁有「大冒險」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张拥有“大冒险”特征的驯兽师卡牌。",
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
                run: |ctx| when_digivolving_recruit_tamer(ctx),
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

    // A Lv.3 with the [ADVENTURE] trait — Angemon's digivolve source.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "AdvRookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // Plain Tamers for the "1 or fewer Tamers" gate count (the count is trait-agnostic).
    static TAMER_A: CardDef = CardDef {
        number: "T-TMA",
        name: "TamerA",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static TAMER_B: CardDef = CardDef {
        number: "T-TMB",
        name: "TamerB",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A hand Tamer WITHOUT the [ADVENTURE] trait — must not be offered by the free-play pick.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PLTM",
        name: "PlainTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ST21-12 (the set's [ADVENTURE] Tamer) is authored in parallel within this same
    // batch — referenced by number; the build.rs registry resolves it at compile time.
    fn registry() -> Registry {
        let st21_12 = crate::cards::card("ST21-12").expect("ST21-12 authored in this set");
        Registry::new(vec![
            &CARD,
            &SRC3,
            &TAMER_A,
            &TAMER_B,
            &PLAIN_TAMER,
            &FOE,
            &LOW,
            &FILLER,
            st21_12,
        ])
    }

    // [When Digivolving] with exactly 1 Tamer ("1 or fewer" boundary): opting in plays the
    // [ADVENTURE] Tamer from hand for FREE (only the digivolve cost 2 is paid); the trait-less
    // Tamer in hand is never offered and stays put.
    #[test]
    fn digivolving_with_one_tamer_plays_adventure_tamer_free() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50; // the free-played Tamer gets a fresh iid
        g.players[0].battle.push(stack_of(1, &["T-SRC3"]));
        g.players[0].battle.push(stack_of(5, &["T-TMA"])); // exactly 1 Tamer → gate passes
        g.players[0].hand = vec!["ST21-05".into(), "ST21-12".into(), "T-PLTM".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. }
                if labels.len() == 2 && labels[0].en.contains("[ADVENTURE]")));
        r = e.answer_choice(Answer::Number(0)); // Choose the printed ADVENTURE condition.
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
                // candidate list = [ADVENTURE] Tamers only ⇒ index 0 is ST21-12
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST21-12")),
            "the [ADVENTURE] Tamer was played to the battle area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "ST21-12"),
            "the played Tamer left the hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLTM"),
            "the trait-less Tamer was not a candidate and stayed in hand"
        );
        assert_eq!(
            c.memory, 3,
            "only the digivolve cost 2 was paid — the Tamer was free"
        );
    }

    // With 2 Tamers already in play the box does not fire at all: the digivolve resolves with
    // no decision and the hand Tamer stays.
    #[test]
    fn two_tamers_skip_the_box() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-SRC3"]));
        g.players[0].battle.push(stack_of(5, &["T-TMA"]));
        g.players[0].battle.push(stack_of(6, &["T-TMB"])); // 2 Tamers → gate fails
        g.players[0].hand = vec!["ST21-05".into(), "ST21-12".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.intent,
            PickIntent::DigivolveCost
        );
        assert!(matches!(&e.decision().unwrap().kind,
            DecisionKind::ChooseMode { labels, .. } if labels.len() == 2));
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::Idle,
            "the When Digivolving box skipped"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "ST21-12"),
            "the hand Tamer was not played"
        );
        assert_eq!(c.memory, 3, "only the digivolve cost 2 was paid");
    }

    // Inherited [When Attacking][Once Per Turn]: the host attacks, 1 chosen opponent Digimon
    // gets -2000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_one_opponent_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![stack_of(1, &["ST21-05", "T-FOE"])]; // host top 3000
        g.players[1].battle = vec![stack_of(20, &["T-FOE"])]; // 3000, the debuff target
        g.players[1].security = vec!["T-LOW".into()]; // 1000 — the attacker survives the check
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 20),
            1000,
            "3000 - 2000 from the inherited [When Attacking]"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker survived its security battle (3000 vs 1000)"
        );
    }

    // No opponent Digimon ⇒ the inherited pick auto-skips (no decision beyond the attack flow).
    #[test]
    fn inherited_when_attacking_skips_on_empty_board() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![stack_of(1, &["ST21-05", "T-FOE"])];
        g.players[1].security = vec!["T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            digimon_picks, 0,
            "no target ⇒ the inherited debuff never prompts"
        );
        assert!(
            e.committed().players[1].security.is_empty(),
            "the attack still checked security"
        );
    }

    // [Once Per Turn]: a second attack the same turn (re-armed by unsuspending the host on a
    // cloned committed state — `used_once` lives in `Game`, so it carries over) does NOT fire
    // the inherited debuff again.
    #[test]
    fn inherited_debuff_is_once_per_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![stack_of(1, &["ST21-05", "T-FOE"])];
        g.players[1].battle = vec![stack_of(20, &["T-FOE"]), stack_of(21, &["T-FOE"])];
        g.players[1].security = vec!["T-LOW".into(), "T-LOW".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 1000);
        // Re-arm the attacker on the committed state and attack again the SAME turn.
        let mut g2 = e.committed().clone();
        for inst in &mut g2.players[0].battle {
            inst.suspended = false;
        }
        let mut e2 = Engine::new(g2, &reg);
        let mut r = e2.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut digimon_picks = 0;
        while r == StepResult::AwaitDecision {
            let kind = e2
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    e2.answer_choice(Answer::Iids(vec![21]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e2.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e2.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(digimon_picks, 0, "[Once Per Turn] — no second debuff pick");
        assert_eq!(
            crate::effective_dp(e2.committed(), &reg, 21),
            3000,
            "the second target was never debuffed"
        );
    }
}
