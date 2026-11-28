//! BT19-083 Rika Nonaka（牧野留姫） — Tamer / Yellow / play cost 3.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Renamon], [Kyubimon],
//!     [Taomon] or [Sakuyamon] in its name and 1 Option card with [Plug-In] in its name among them to the
//!     hand. Return the rest to the bottom of the deck.
//!   [Your Turn] When you use Option cards with a use cost of 2 or more, by suspending this Tamer, gain 1
//!     memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3145 — the two adds are independent (1 named Digimon + 1 [Plug-In] Option). Q5474 — the
//!   "when you use an Option" trigger activates AFTER the used Option's [Main] resolves. Q5475 — it fires
//!   ONLY on an actual USE (a [Security]/non-use activation does NOT trigger). Q5476-Q5478 — "use cost of
//!   2 or more" reads the Option's ORIGINAL/printed use cost; a reduced/free use still triggers.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::card_query::catalog::bt19_083 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_083::GROUP_RENAMON_LINE_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt19_083::GROUP_PLUG_IN_OPTION;

use crate::decision::prompt::catalog::bt19_083::ADD_NAMED_PROMPT;
use crate::decision::prompt::catalog::bt19_083::ADD_PLUGIN_PROMPT;
use crate::decision::prompt::catalog::bt19_083::SUSPEND_GATE;

/// A Digimon card with [Renamon]/[Kyubimon]/[Taomon]/[Sakuyamon] in its name (the named-add candidate).
fn renamon_line_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card()
        && (r.matches_name(&query::NAME_CONTAINS_RENAMON)
            || r.matches_name(&query::NAME_CONTAINS_KYUBIMON)
            || r.matches_name(&query::NAME_CONTAINS_3)
            || r.matches_name(&query::NAME_CONTAINS_SAKUYAMON))
}

/// An Option card with [Plug-In] in its name (the Option-add candidate).
fn plugin_option(r: &RevealedCard) -> bool {
    r.is_option_card() && r.matches_option_name(&query::PRINTED_1)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the named-Digimon add and the [Plug-In] Option add are roles over
            // the same reveal — "two DISTINCT offsets" is the window's unconditional cross-role
            // exclusion.
            let named_offsets = revealed_offsets_where(&revealed, renamon_line_digimon);
            let plugin_offsets = revealed_offsets_where(&revealed, plugin_option);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_NAMED_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RENAMON_LINE_DIGIMON.clone()),
                            eligible: named_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_PLUGIN_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_PLUG_IN_OPTION.clone()),
                            eligible: plugin_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

const WHEN_OPTION_USED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::OptionUsed { player, facts, .. } = &ctx.event else {
            return false;
        };
        if *player != ctx.controller {
            return false; // "when YOU use"
        }
        // Q5476-Q5478: read the used card's ORIGINAL/printed use cost, not the reduced pay amount.
        if !facts.use_cost().at_least(2) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer (optional; fail-closed when suspended/restricted).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::OptionUsed { .. } = &ctx.event else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-083",
    name: "牧野留姫",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Renamon], [Kyubimon], [Taomon] or [Sakuyamon] in its name and 1 Option card with [Plug-In] in its name among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「レナモン」/「キュウビモン」/「タオモン」/「サクヤモン」を含むデジモンカード1枚と名称に「プラグイン」を含むオプションカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「妖狐獸」/「九尾狐獸」/「祭師獸」/「沙古牙獸」的數碼寶貝卡和1張名稱包含「外掛程式」的行動卡加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“狐狸兽”/“九尾兽”/“道士兽”/“咲耶兽”的数码宝贝卡牌和1张名称中包含“插件”的选项卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you use Option cards with a use cost of 2 or more, by suspending this Tamer, gain 1 memory.",
                "【自分のターン】自分が使用コスト2以上のオプションカードを使用したとき、このテイマーをレストさせることで、メモリー+1。",
                "【我方回合】我方使用消耗值2以上的行動卡時，使此馴獸師休息，記憶體+1。",
                "【我方的回合】当我方使用费用为2或更高的选项卡牌时，可将此驯兽师转换为休息状态，并使内存值+1。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenOptionUsed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_OPTION_USED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RENAMON: CardDef = CardDef {
        number: "T-REN",
        name: "レナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLUGIN: CardDef = CardDef {
        number: "T-PLUG",
        name: "プラグイン S",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A cost-2 Option ([Main] draws 1) — the OptionUsed trigger source.
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A cost-1 Option — below the ≥2 threshold.
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Smallopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [On Play]: reveal 3 (Renamon + Plug-In + filler), add the Digimon AND the Option to hand.
    #[test]
    fn on_play_adds_named_digimon_and_plugin_option() {
        let reg = Registry::new(vec![&CARD, &RENAMON, &PLUGIN, &FILLER]);
        let mut g = game();
        g.players[0].hand = vec!["BT19-083".into()];
        // tail = top: revealed 3 = REN(o0), PLUG(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-PLUG".into(), "T-REN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-REN"),
            "the named Digimon was added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLUG"),
            "the [Plug-In] Option was added"
        );
        assert!(
            !c.players[0]
                .deck
                .iter()
                .any(|x| x == "T-REN" || x == "T-PLUG"),
            "both adds left the deck"
        );
    }

    // [Your Turn] OptionUsed: using a cost-2 Option → suspend Rika to gain 1 memory.
    #[test]
    fn option_used_cost2_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPT2, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-083")); // Rika on the field
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // 5 start − 2 (option use cost) + 1 (Rika) = 4.
        assert_eq!(c.memory, 4, "+1 memory from Rika's OptionUsed reactor");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Rika suspended as the cost"
        );
    }

    // OptionUsed does NOT fire for a cost-1 Option.
    #[test]
    fn option_used_no_fire_below_cost2() {
        let reg = Registry::new(vec![&CARD, &OPT1, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-083"));
        g.players[0].hand = vec!["T-OPT1".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut saw_yesno = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_yesno = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(!saw_yesno, "no suspend gate for a cost-1 Option");
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Rika not suspended"
        );
    }

    #[test]
    fn security_plays_rika_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT19-083".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-083")),
            "Rika played from security for free"
        );
    }
}
