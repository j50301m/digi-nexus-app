//! BT17-022 Lobomon（ヴォルフモン） — Blue/Yellow Digimon / Lv.4 / DP 5000 / play cost 6 / Hybrid / Variable /
//!   [Warrior].
//! Digivolve: Blue/Yellow Lv.3: Cost 3.
//! Special Digivolution Condition: [Digivolve] [Koji Minamoto]: Cost 2 / [KendoGarurumon]: Cost 1
//! Effect: This card may digivolve from the hand onto one of your yellow Tamers as if that card is a
//!           level 3 yellow Digimon.
//!         [When Digivolving] If [KendoGarurumon] is in this Digimon's digivolution cards or you have a
//!           black or purple Digimon or Tamer, this Digimon may digivolve into [AncientGarurumon] in
//!           the hand for a digivolution cost of 3, ignoring its digivolution requirements. If this
//!           effect digivolved, delete this Digimon at the end of this turn.
//! Inherited: [When Attacking] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//!
//! References: Q2754-Q2761, Q2759, Q2760, Q4659, Q6564-Q6567.

use crate::card_query::catalog::bt17_022 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_022::JUMP_GATE;
use crate::decision::prompt::catalog::bt17_022::JUMP_PICK;

/// "[KendoGarurumon] is in this Digimon's digivolution cards" — a NAME check over the under-cards.
fn has_kendogarurumon_under(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry)
            .any(|(_, d)| query::NAME_EXACT_KENDOGARURUMON.matches(&d))
    })
}

/// "you have a black or purple Digimon or Tamer" — a controller's battle-area card (Digimon OR Tamer)
/// whose effective colours include Black or Purple.
fn has_black_or_purple(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    {
        ctx.game.battle(p).any(|inst| {
            let is_card = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer());
            if !is_card {
                return false;
            }
            let cols = ctx.game.effective_colors(ctx.registry, &inst.iid());
            cols.contains(&Color::Black) || cols.contains(&Color::Purple)
        })
    }
}

fn when_digivolving_jump(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_kendogarurumon_under(ctx, me.clone()) && !has_black_or_purple(ctx) {
        return Ok(Outcome::Nothing);
    }
    let cands = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_022::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_2.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&JUMP_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &JUMP_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let hand_index = cands[pos];
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromHand {
                controller: ctx.controller,
                target: me.clone(),
                hand_index,
                payment: Payment::Specified(3),
                requirements: crate::effect_evolution::catalog::bt17_022::IGNORE_ALL.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            move |_ctx, applied| {
                Ok(if applied.took_effect(0) {
                    Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                        duration: EndOfTurnDuration::ThisTurn,
                        iid: me,
                    }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    // "If you have 7 or fewer cards in your hand, ＜Draw 1＞." Mandatory (not "you may").
    let p = ctx.controller;
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len > 7 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 1 }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-022",
    name: "ヴォルフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    // Printed attribute "Variable" (Frontier Hybrid) has no engine enum → `Unknown` (spirit-card convention).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed "Blue/Yellow Lv.3: Cost 3" — a multicolour digivolution requirement means the source
        // matches AT LEAST ONE listed colour (§8-1-2-1, BT8-009 idiom), so it is TWO single-colour
        // lines (NOT one `&[Blue, Yellow]` AND-line, the Chaosmon both-colour special case). This is
        // also what lets the spirit "treat-the-yellow-Tamer-as-a-Lv.3-yellow-Digimon" line match.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Koji Minamoto]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("源輝二"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [KendoGarurumon]: Cost 1.
        DigivolveReq {
            cost: 1,
            name_exact: Some("ガルムモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WARRIOR],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Yellow),

        cost: SpiritCost::PrintedLine,

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【アタック時】自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】若我方持有的手牌不多于7张，则《抽1张卡》。",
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
                "[When Digivolving] If [KendoGarurumon] is in this Digimon's digivolution cards or you have a black or purple Digimon or Tamer, this Digimon may digivolve into [AncientGarurumon] in the hand for a digivolution cost of 3, ignoring its digivolution requirements. If this effect digivolved, delete this Digimon at the end of this turn.",
                "【進化時】このデジモンの進化元に「ガルムモン」があるか、黒/紫の自分のデジモン/テイマーがいるなら、このデジモンを手札の「エンシェントガルルモン」に進化条件を無視して進化コスト3で進化できる。この効果で進化したなら、このターン終了時、このデジモンを消滅させる。",
                "【進化時】若此數碼寶貝的進化元中有「銀狼獸」，或場上存在我方黑色/紫色數碼寶貝/馴獸師，此數碼寶貝可無視進化條件耗費進化消耗值3進化成手牌中的「古代加魯魯獸」。若以此效果進化，此回合結束時，消滅此數碼寶貝。",
                "【进化时】若此数码宝贝的进化源中存在“加鲁姆兽”，或我方场上存在黑色/紫色的数码宝贝/驯兽师，则可以无视进化条件支付3费用将此数码宝贝进化成手牌中的“古代加鲁鲁兽”。若通过此效果进化，则当本回合结束时，消灭此数码宝贝。",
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
                run: |ctx| when_digivolving_jump(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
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
    use crate::sim::Reader;

    static YELLOW_TAMER: CardDef = CardDef {
        number: "T-YTMR",
        name: "Yellowtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.3 blue·yellow source so Lobomon's printed line digivolves normally (to drive [When Digi]).
    static BY3: CardDef = CardDef {
        number: "T-BY3",
        name: "BlueYellow3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A purple Digimon to satisfy the "black or purple Digimon or Tamer" gate.
    static PURPLE_D: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ANCIENT: CardDef = CardDef {
        number: "T-ANC",
        name: "エンシェントガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        // A deliberately UN-matchable printed line so the jump genuinely ignores requirements.
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Spirit-Evolution onto a YELLOW Tamer is legal; onto a RED Tamer is not.
    #[test]
    fn spirit_evolves_onto_yellow_tamer_only() {
        let reg = Registry::new(vec![&CARD, &YELLOW_TAMER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-YTMR"]));
        g.players[0].battle.push(inst(2, &["T-RTMR"]));
        g.players[0].hand = vec!["BT17-022".into()];
        let reader = Reader::new(&g, &reg);
        assert!(reader.can_digivolve(0, 0, 1), "onto a yellow Tamer = legal");
        assert!(!reader.can_digivolve(0, 0, 2), "onto a red Tamer = illegal");
    }

    // [When Digivolving]: with a purple Digimon in play and an AncientGarurumon in hand, the JUMP fires
    // (ignoring reqs at cost 3) and schedules the self-delete at end of turn.
    #[test]
    fn when_digivolving_jumps_and_schedules_delete() {
        let reg = Registry::new(vec![&CARD, &BY3, &PURPLE_D, &ANCIENT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BY3"])); // the digivolve source → becomes Lobomon
        g.players[0].battle.push(inst(2, &["T-PUR"])); // a purple Digimon (satisfies the gate)
        g.players[0].hand = vec!["BT17-022".into(), "T-ANC".into()];
        g.players[0].deck = vec!["T-BY3".into(); 3]; // §8-1-3 draws (x2 digivolves)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-ANC"),
            "jumped into AncientGarurumon"
        );
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == 1),
            "scheduled for end-of-turn deletion"
        );
    }

    // [When Digivolving]: no [KendoGarurumon] under AND no black/purple card → the gate fails.
    #[test]
    fn no_gate_no_jump() {
        let reg = Registry::new(vec![&CARD, &BY3, &ANCIENT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BY3"]));
        g.players[0].hand = vec!["BT17-022".into(), "T-ANC".into()];
        g.players[0].deck = vec!["T-BY3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut yesno = 0;
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                yesno += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(yesno, 0, "gate fails → no jump gate offered");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT17-022"),
            "stayed Lobomon"
        );
        assert!(
            !c.pending_eot_deletes.iter().any(|d| d.iid == 1),
            "no self-delete scheduled"
        );
    }

    // Inherited [When Attacking]: with ≤7 cards in hand, draw 1; with >7, no draw.
    #[test]
    fn inherited_draws_when_seven_or_fewer() {
        static HOST: CardDef = CardDef {
            number: "T-H",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &BY3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-022", "T-H"])); // Lobomon buried (inherited carrier)
        g.players[0].hand = vec!["T-BY3".into(); 3]; // 3 ≤ 7 → draw
        g.players[0].deck = vec!["T-BY3".into(); 3];
        g.players[1].security = vec![SecCard::down("T-BY3".into())];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), hand_before + 1, "≤7 hand → drew 1");
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Yellow],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT17-022".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT17-022"),
            "the Hybrid stacked onto the Tamer"
        );
    }

    // Negative: the spirit line names ONE Tamer colour. A Tamer of the OTHER colour this card's
    // printed lines mention must not host it — without this, deleting `SpiritEvolution::color`
    // leaves every test in this file green (the printed line's own colour check is not the same
    // gate, and on a dual-colour card it lets the wrong Tamer through).
    #[test]
    fn spirit_evolution_refuses_the_wrong_tamer_colour() {
        static WRONG_TAMER: CardDef = CardDef {
            number: "T-WTAM",
            name: "Wrong Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static WRONG_FILL: CardDef = CardDef {
            number: "T-WFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn wrong_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &WRONG_TAMER, &WRONG_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(wrong_inst(1, "T-WTAM"));
        g.players[0].hand = vec!["BT17-022".into()];
        g.players[0].deck = vec!["T-WFILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "the wrong-colour Tamer offers no line");
        let c = e.committed();
        assert_eq!(c.memory, 10, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT17-022"),
            "the hand card stayed put"
        );
    }
}
