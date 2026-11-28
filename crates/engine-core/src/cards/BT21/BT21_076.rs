//! BT21-076 WarGrowlmon（メガログラウモン） — Digimon / Purple·Red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Cyborg].
//! Digivolve: Purple·Red Lv.4: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.4 w/[Growlmon]
//!   in name: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Trash the top 2 cards of your deck. Then, this Digimon gains ＜Raid＞
//!     and ＜Retaliation＞ until your opponent's turn ends.
//!   [When Attacking] [Once Per Turn] This Digimon may digivolve into a Digimon card with [Megidramon]
//!     or [ChaosGallantmon] in its name in the hand. For every 10 total cards in both players' trashes,
//!     reduce this effect's digivolution cost by 1.
//! [Inherited]
//!   [On Deletion] Trash your opponent's top security card.
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::card_query::catalog::bt21_076 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_076::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt21_076::DIGIVOLVE_PICK;

/// Total cards in BOTH players' trashes.
fn total_trashes<'a>(game: impl BoardRead<'a>) -> usize {
    (0..2usize).map(|__seat| game.trash_len(__seat)).sum()
}

/// A Digimon card with [Megidramon] or [ChaosGallantmon] in its name (alias-aware, §A7).
fn megidramon_or_chaosgallantmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_CONTAINS_1.matches(&d) || query::NAME_CONTAINS_2.matches(&d))
}

fn on_play_dv(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        },
        Op::GrantKeyword {
            targets: vec![me.clone()],
            keyword: Kw::Raid,
            duration: dur.clone(),
        },
        Op::GrantKeyword {
            targets: vec![me],
            keyword: Kw::Retaliation,
            duration: dur,
        },
    ]))
}

fn when_attacking(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "For every 10 total cards in both players' trashes, reduce this effect's digivolution cost
    // by 1" — the base price is whichever printed line the player takes.
    let payment = ctx.live_digivolve_payment(|ctx| (total_trashes(ctx.game) / 10) as u32);
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt21_076::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &megidramon_or_chaosgallantmon,
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment,
            requirements: crate::effect_evolution::catalog::bt21_076::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[On Deletion]`: trash the opponent's top security card.
fn inherited_on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-076",
    name: "メガログラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed Purple/Red Lv.4 cost 4 = two single-colour OR lines (§4-24).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Growlmon] in name: Cost 3.
        DigivolveReq {
            level: Some(4),
            name: Some("グラウモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Trash your opponent's top security card.",
                "【消滅時】相手のセキュリティを上から1枚破棄する。",
                "【消滅時】從對方安全區最上面廢除1張卡片。",
                "【消灭时】丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Trash the top 2 cards of your deck. Then, this Digimon gains ＜Raid＞ and ＜Retaliation＞ until your opponent's turn ends.",
                "【登場時】【進化時】自分のデッキの上から2枚破棄する。その後、相手のターン終了まで、このデジモンは≪突進≫と≪道連れ≫を得る。",
                "【登場時】【進化時】從我方卡組最上面廢除2張卡片。之後，在對方回合結束前，此數碼寶貝獲得《突進》和《同行》。",
                "【登场时】【进化时】丢弃我方卡组最上方的2张卡牌。此后，直到对方的回合结束为止，此数码宝贝获得《突进》和《同归于尽》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] This Digimon may digivolve into a Digimon card with [Megidramon] or [ChaosGallantmon] in its name in the hand. For every 10 total cards in both players' trashes, reduce this effect's digivolution cost by 1.",
                "【アタック時】[ターンに1回]このデジモンを手札の名称に「メギドラモン」/「カオスデュークモン」を含むデジモンカードに進化できる。お互いのトラッシュ合計10枚ごとに、この効果で支払う進化コスト-1。",
                "【攻擊時】［每回合1次］此數碼寶貝可以進化成手牌中名稱包含「滅世魔龍獸」/「混沌紅蓮騎士獸」的數碼寶貝卡。雙方的廢卡區合計每有10張卡片，以此效果耗費進化消耗值-1。",
                "【攻击时】[每回合1次]可以将此数码宝贝进化成手牌中的名称中包含“灭世龙兽”/“混沌公爵兽”的数码宝贝卡牌。双方的废弃区中合计每有10张卡牌，通过此效果需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_dv(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_dv(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple-only Lv.4 source (non-"Growlmon" name) to digivolve into WarGrowlmon — matches ONLY the
    // Purple Lv.4 line (single cost → no ChooseMode stall).
    static GROWL: CardDef = CardDef {
        number: "T-GROWL",
        name: "Purple4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Megidramon]-name hand target with a "Lv.5 w/[Growlmon] in name: Cost 4" line — so
    // WarGrowlmon (name contains "Growlmon", Lv.5) satisfies it.
    static MEGI: CardDef = CardDef {
        number: "T-MEGI",
        name: "メギドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            level: Some(5),
            name: Some("グラウモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    /// A [Megidramon] whose only line wants a GREEN Lv.5 — this purple/red Lv.5 never meets it.
    static MEGI_GREEN_LINE: CardDef = CardDef {
        number: "T-MEGIG",
        name: "メギドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    /// Runs to idle, recording whether a yes/no gate was asked and every card list it offered.
    fn run_to_idle(e: &mut Engine<'_>, mut r: StepResult) -> (bool, Vec<Vec<CardId>>) {
        let mut gate = false;
        let mut offered: Vec<Vec<CardId>> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(e) {
                gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    offered.push(options);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        (gate, offered)
    }

    #[test]
    fn digivolve_is_two_single_colour_or_lines_plus_growlmon() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND-colour line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name == Some("グラウモン") && r.cost == 3)
        );
    }

    // [On Play]: trash top 2, gain ＜Raid＞ + ＜Retaliation＞ — driven via an actual PlayFromHand (the
    // digivolve-driven variant below exercises the SEPARATE effect[1] slot with the identical body).
    #[test]
    fn on_play_trashes_two_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-076".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "the top 2 cards of the deck were trashed"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-076"))
            .unwrap();
        assert!(
            crate::has_keyword(c, &reg, me.iid, Property::Raid),
            "gained ＜Raid＞ on play"
        );
        assert!(
            crate::has_keyword(c, &reg, me.iid, Property::Retaliation),
            "gained ＜Retaliation＞ on play"
        );
    }

    // [When Digivolving]: the identical body driven via Action::Digivolve — separate effect slot [1].
    #[test]
    fn when_digivolving_trashes_two_and_grants_keywords() {
        let reg = Registry::new(vec![&CARD, &GROWL, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-GROWL"], false));
        g.players[0].hand = vec!["BT21-076".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        // Digivolve WarGrowlmon onto the Lv.4 source (single line → no mode pick).
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "the top 2 cards of the deck were trashed"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Raid),
            "gained ＜Raid＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "gained ＜Retaliation＞"
        );
    }

    // [When Attacking]: with 20 total trashed cards, digivolve into [Megidramon] at cost 4 − 2 = 2.
    #[test]
    fn when_attacking_digivolves_into_megidramon_discounted() {
        // Synthetic immediate processing makes the count change after the card's own choice.
        static CHANGER: CardDef = CardDef {
            number: "T-LIVE-CHANGER",
            name: "Changer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashTopDeck { player: 0, n: 10 },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for immediate in [false, true] {
            let mut defs: Vec<&'static CardDef> = vec![&CARD, &MEGI, &PLAIN];
            if immediate {
                defs.push(&CHANGER);
            }
            let reg = Registry::new(defs);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT21-076"], false)); // the attacker (Lv.5, "Growlmon" in name)
            g.players[0].hand = vec!["T-MEGI".into()];
            g.players[0].deck = vec!["T-PLAIN".into(); 2];
            g.players[0].trash = vec!["T-PLAIN".into(); 12]; // 12 + 8 = 20 total → discount 2
            g.players[1].trash = vec!["T-PLAIN".into(); 8];
            g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
            if immediate {
                g.players[0]
                    .battle
                    .push(Instance::new(29, vec![CHANGER.number.into()]));
                g.players[0].deck = vec!["T-PLAIN".into(); 12];
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            let c = e.committed();
            let me = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("on field");
            assert_eq!(
                me.stack_top().map(String::as_str),
                Some("T-MEGI"),
                "digivolved into Megidramon"
            );
            assert_eq!(
                c.memory,
                if immediate { 7 } else { 6 },
                "paid the discounted cost (4 − 2 = 2)"
            );
        }
    }

    // The face reduces the cost, it does not waive the requirements — a green Lv.5 line refuses
    // this purple/red Lv.5 source, so the [When Attacking] gate is never asked.
    #[test]
    fn a_source_the_printed_line_rejects_is_never_asked_about() {
        let reg = Registry::new(vec![&CARD, &MEGI_GREEN_LINE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-076"], false));
        g.players[0].hand = vec!["T-MEGIG".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        g.players[0].trash = vec!["T-PLAIN".into(); 12];
        g.players[1].trash = vec!["T-PLAIN".into(); 8];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let (gate, _) = run_to_idle(&mut e, r);
        assert!(!gate, "no line accepts the source → no gate");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(me.stack(), ["BT21-076"], "the stack is untouched");
        assert_eq!(c.players[0].hand, ["T-MEGIG"], "the card stayed in hand");
        assert_eq!(c.memory, 8, "nothing was paid");
    }

    // Beside a [Megidramon] whose line does accept this source, the gate IS asked and only that
    // card is offered.
    #[test]
    fn the_line_that_refuses_the_source_is_not_offered() {
        let reg = Registry::new(vec![&CARD, &MEGI, &MEGI_GREEN_LINE, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-076"], false));
        g.players[0].hand = vec!["T-MEGIG".into(), "T-MEGI".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 2];
        g.players[0].trash = vec!["T-PLAIN".into(); 12];
        g.players[1].trash = vec!["T-PLAIN".into(); 8];
        g.players[1].security = vec![SecCard::down("T-PLAIN".into())];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let (gate, offered) = run_to_idle(&mut e, r);
        assert!(gate, "a usable target exists → the gate is asked");
        assert_eq!(
            offered,
            vec![vec!["T-MEGI".to_string()]],
            "the green-line [Megidramon] is not a candidate"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(me.stack_top().map(String::as_str), Some("T-MEGI"));
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-MEGIG"),
            "the green-line copy stayed in hand"
        );
    }

    // Inherited [On Deletion]: trash the opponent's top security card.
    #[test]
    fn inherited_on_deletion_trashes_opp_security() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GROWL, &DEL, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        // A Digimon with WarGrowlmon buried (its inherited [On Deletion] is live) that gets deleted.
        g.players[0]
            .battle
            .push(inst(2, &["BT21-076", "T-GROWL"], false));
        g.players[0].battle.push(inst(3, &["T-DEL"], false));
        g.players[1].security = vec!["T-PLAIN".into(), "T-PLAIN".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "opponent's top security trashed"
        );
    }
}
