//! BT19-009 Growlmon（グラウモン） — Red Digimon / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Dark Dragon].
//! Digivolve: Red Lv.3: Cost 2.
//! Effect: [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Takato Matsuki] from your
//!         hand without paying the cost.
//! Inherited: [All Turns] While you have 0 or less memory, add 2000 to this Digimon's DP deletion
//!            effects' maximums.
//! Q&A:
//!   Q3064: "while you have 0 or less memory" = your memory at 0..=10 on the opponent's side, read
//!          when a DP-based deletion effect activates.
//!   Q3065: "add X to the maximum" raises the numeric cap a DP-based deletion effect can reach.
//!   Q3066: only DP-based deletion effects with a SHOWN numeric cap are augmentable.

use crate::card_query::catalog::bt19_009 as query;

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_009::PLAY_TAKATO_GATE;

/// "[Takato Matsuki]" — a bracket-name reference (§2-3-1 exact, alias-aware via `name_is`).
fn takato(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: if you have 1 or fewer Tamers, you may free-play 1 [Takato Matsuki] from hand.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — count the controller's battle-area Tamer tops (face-down ≠ Tamer).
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
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], takato, &PLAY_TAKATO_GATE)
}

fn inherited_cap_bonus_condition(pctx: &PersistentCtx) -> bool {
    crate::memory_from(pctx.game, pctx.controller) <= 0
}

pub static CARD: CardDef = CardDef {
    number: "BT19-009",
    name: "グラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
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
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Takato Matsuki] from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「松田啓人」1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「松田啟人」不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“松田启人”。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_cap_bonus_condition,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 2000,
                scope: DpDeletionCapScope::ThisDigimon,
            }],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOURCE: CardDef = CardDef {
        number: "T-SRC",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAKATO_T: CardDef = CardDef {
        number: "T-TAK",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OTH",
        name: "李健良",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn digivolve_game(extra_tamers: &[crate::Iid]) -> (Game, Registry) {
        let reg = Registry::new(vec![&CARD, &SOURCE, &TAKATO_T, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT19-009".into(), "T-TAK".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        for &t in extra_tamers {
            g.players[0].battle.push(inst(t, &["T-OTH"]));
        }
        (g, reg)
    }

    // [When Digivolving] with 0 Tamers: opt in → play [Takato Matsuki] from hand for free.
    #[test]
    fn digivolve_plays_takato_when_few_tamers() {
        let (g, reg) = digivolve_game(&[]);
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAK")),
            "[Takato Matsuki] played from hand for free"
        );
        assert_eq!(
            c.memory,
            6 - 2,
            "only Growlmon's digivolve cost 2 was paid (Takato was free)"
        );
    }

    // [When Digivolving] with 2 Tamers already in play: the condition fails → no offer.
    #[test]
    fn digivolve_no_play_when_two_tamers() {
        let (g, reg) = digivolve_game(&[10, 11]); // two [Henry Wong] Tamers
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                picks += 1;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(picks, 0, "2 Tamers → the ≤1 condition fails, no offer");
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-TAK"),
            "Takato stayed in hand"
        );
    }

    // Inherited PROVIDER (BT9 M1): buried while the controller has ≤0 memory → +2000 cap bonus.
    #[test]
    fn inherited_cap_bonus_gated_on_memory() {
        let reg = Registry::new(vec![&CARD, &SOURCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.memory = -1; // ≤0 on the controller's side
        g.players[0].battle.push(inst(1, &["BT19-009", "T-SRC"])); // Growlmon buried
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.iter().any(|m| matches!(
                m,
                Modifier::DpDeletionCapBonus {
                    amount: 2000,
                    scope: DpDeletionCapScope::ThisDigimon
                }
            )),
            "≤0 memory → +2000 cap bonus"
        );
        g.memory = 3;
        let mods2 = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods2
                .iter()
                .any(|m| matches!(m, Modifier::DpDeletionCapBonus { .. })),
            ">0 memory → no cap bonus"
        );
    }
    #[test]
    fn inherited_bonus_changes_which_digimon_is_deleted() {
        crate::persistent_test_support::assert_deletion_cap(&CARD, 2000);
    }
}
